//! Non-destructive Windows taskbar replacement.
//!
//! Safety invariants:
//! * The original AppBar state is captured once, before any modification, and mirrored to
//!   `%APPDATA%\lucent\taskbar_state.json` so a hard-killed session can be repaired on next launch.
//! * `restore()` is idempotent, non-blocking on lock contention and safe to call from panic hooks,
//!   console handlers and session-end messages.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering};
use std::sync::mpsc;
use std::time::Duration;

use parking_lot::Mutex;
use windows::core::BOOL;

use serde::{Deserialize, Serialize};
use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateRectRgn, DeleteObject, GDI_REGION_TYPE, GetWindowRgnBox, NULLREGION, SetWindowRgn,
};
use windows::Win32::UI::Shell::{
    ABM_GETSTATE, ABM_SETSTATE, ABS_ALWAYSONTOP, ABS_AUTOHIDE, APPBARDATA, SHAppBarMessage,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GW_OWNER, GetWindow, PostMessageW, WM_CLOSE, FindWindowExW, GetPropW, GetShellWindow, IsWindowVisible, RemovePropW, SW_HIDE, SW_SHOWNA,
    SetPropW, ShowWindow,
};
use windows::core::w;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskbarMode {
    /// Leave the Windows taskbar untouched.
    Native,
    /// Force ABS_AUTOHIDE so the native taskbar collapses off-screen.
    AutoHide,
    /// Reclaim the work area and prevent Windows from drawing the tray if it wakes up.
    CompletelyHidden,
}

impl TaskbarMode {
    pub fn parse(value: &str) -> TaskbarMode {
        match value {
            "native" => TaskbarMode::Native,
            "completely_hidden" => TaskbarMode::CompletelyHidden,
            _ => TaskbarMode::AutoHide,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
enum TaskbarDisplay {
    Native,
    AutoHide,
    CompletelyHidden,
    VisibleFromAutoHide,
    VisibleFromHidden,
}

impl From<TaskbarMode> for TaskbarDisplay {
    fn from(mode: TaskbarMode) -> Self {
        match mode {
            TaskbarMode::Native => Self::Native,
            TaskbarMode::AutoHide => Self::AutoHide,
            TaskbarMode::CompletelyHidden => Self::CompletelyHidden,
        }
    }
}

impl TaskbarDisplay {
    fn current() -> Self {
        match CURRENT_MODE.load(Ordering::SeqCst) {
            code if code == Self::AutoHide as u8 => Self::AutoHide,
            code if code == Self::CompletelyHidden as u8 => Self::CompletelyHidden,
            code if code == Self::VisibleFromAutoHide as u8 => Self::VisibleFromAutoHide,
            code if code == Self::VisibleFromHidden as u8 => Self::VisibleFromHidden,
            _ => Self::Native,
        }
    }

    fn replaces_native_taskbar(self) -> bool {
        matches!(self, Self::AutoHide | Self::CompletelyHidden)
    }

    fn after_shortcut(self) -> Self {
        match self {
            Self::Native => Self::Native,
            Self::AutoHide => Self::VisibleFromAutoHide,
            Self::CompletelyHidden => Self::VisibleFromHidden,
            Self::VisibleFromAutoHide => Self::AutoHide,
            Self::VisibleFromHidden => Self::CompletelyHidden,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct PersistedState {
    original_state: u32,
}

const UNCAPTURED: u32 = u32::MAX;
static ORIGINAL_STATE: AtomicU32 = AtomicU32::new(UNCAPTURED);
static MODIFIED: AtomicBool = AtomicBool::new(false);
static CURRENT_MODE: AtomicU8 = AtomicU8::new(TaskbarDisplay::Native as u8);
static QUITTING: AtomicBool = AtomicBool::new(false);
// Serialize Explorer mutations. An exit hook never waits for an interrupted mutation.
static DISPLAY_LOCK: Mutex<()> = Mutex::new(());

fn state_file() -> Option<PathBuf> {
    crate::storage::db::runtime_dir().map(|dir| dir.join("taskbar_state.json"))
}

fn persist_original(state: u32) -> bool {
    if read_persisted() == Some(state) {
        return true;
    }
    let Some(path) = state_file() else {
        return false;
    };
    if path
        .parent()
        .is_some_and(|dir| std::fs::create_dir_all(dir).is_err())
    {
        return false;
    }
    let Ok(json) = serde_json::to_string(&PersistedState {
        original_state: state,
    }) else {
        return false;
    };
    std::fs::write(path, json).is_ok()
}

fn clear_persisted() {
    if let Some(path) = state_file() {
        let _ = std::fs::remove_file(path);
    }
}

fn read_persisted() -> Option<u32> {
    let path = state_file()?;
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str::<PersistedState>(&text)
        .ok()
        .map(|p| p.original_state)
}

/// Only Explorer's own tray windows. Other tray hosts may also use these class names.
fn explorer_taskbars(class: windows::core::PCWSTR) -> impl Iterator<Item = HWND> {
    let shell = unsafe { GetShellWindow() };
    let shell_pid = super::apps_enum::window_pid(shell);
    let mut after = None;
    std::iter::from_fn(move || {
        if shell_pid == 0 {
            return None;
        }
        let hwnd = unsafe { FindWindowExW(None, after, class, None) }.ok()?;
        after = Some(hwnd);
        Some(hwnd)
    })
    .take(64)
    .filter(move |&hwnd| !hwnd.is_invalid() && super::apps_enum::window_pid(hwnd) == shell_pid)
}

pub fn primary() -> Option<HWND> {
    explorer_taskbars(w!("Shell_TrayWnd")).next()
}

/// Primary Shell_TrayWnd followed by every Shell_SecondaryTrayWnd.
pub fn find_taskbars() -> Vec<HWND> {
    primary()
        .into_iter()
        .chain(explorer_taskbars(w!("Shell_SecondaryTrayWnd")))
        .collect()
}

fn appbar_data() -> APPBARDATA {
    let primary = primary().unwrap_or_default();
    APPBARDATA {
        cbSize: std::mem::size_of::<APPBARDATA>() as u32,
        hWnd: primary,
        uCallbackMessage: 0,
        uEdge: 0,
        rc: RECT::default(),
        lParam: LPARAM(0),
    }
}

pub fn get_state() -> u32 {
    let mut abd = appbar_data();
    unsafe { SHAppBarMessage(ABM_GETSTATE, &mut abd) as u32 }
}

fn set_state(state: u32) {
    let mut abd = appbar_data();
    if abd.hWnd.is_invalid() {
        return;
    }
    abd.lParam = LPARAM(state as isize);
    unsafe {
        SHAppBarMessage(ABM_SETSTATE, &mut abd);
    }
}

// Explorer can stall an IFolderView request while its work area is changing. Only one
// snapshot may be in flight, and the taskbar remains usable even if Explorer stalls.
fn try_snapshot(
    snapshot: impl FnOnce() -> Option<std::sync::Arc<super::desktop_icons::Layout>> + Send + 'static,
    timeout: Duration,
) -> Option<std::sync::Arc<super::desktop_icons::Layout>> {
    static BUSY: AtomicBool = AtomicBool::new(false);
    if BUSY.swap(true, Ordering::SeqCst) {
        return None;
    }
    let (sender, result) = mpsc::sync_channel(1);
    if std::thread::Builder::new()
        .name("lucent-taskbar-snapshot".into())
        .spawn(move || {
            let icons = snapshot();
            BUSY.store(false, Ordering::SeqCst);
            let _ = sender.send(icons);
        })
        .is_err()
    {
        BUSY.store(false, Ordering::SeqCst);
        return None;
    }
    result.recv_timeout(timeout).ok().flatten()
}

fn taskbar_region(hwnd: HWND) -> GDI_REGION_TYPE {
    let mut rect = RECT::default();
    unsafe { GetWindowRgnBox(hwnd, &mut rect) }
}

// The marker belongs to this HWND, so a restarted Explorer starts without it. The guardian
// can remove our region after a crash without having to share an in-process GDI handle.
const TASKBAR_CLIP_PROPERTY: windows::core::PCWSTR = w!("com.ayoubyone.lucent.taskbarClip");

fn clip_taskbar(hwnd: HWND) {
    unsafe {
        // Zero means there is no region to preserve. Leave custom regions alone.
        if taskbar_region(hwnd).0 != 0 {
            return;
        }
        let region = CreateRectRgn(0, 0, 0, 0);
        if region.is_invalid() {
            return;
        }
        let marked = SetPropW(hwnd, TASKBAR_CLIP_PROPERTY, Some(HANDLE(1_usize as *mut _))).is_ok();
        if !marked || SetWindowRgn(hwnd, Some(region), true) == 0 {
            let _ = DeleteObject(region.into());
            if marked {
                let _ = RemovePropW(hwnd, TASKBAR_CLIP_PROPERTY);
            }
        }
    }
}

fn restore_taskbar_clip(hwnd: HWND) -> bool {
    unsafe {
        if GetPropW(hwnd, TASKBAR_CLIP_PROPERTY).is_invalid() {
            return true;
        }
        if taskbar_region(hwnd) == NULLREGION && SetWindowRgn(hwnd, None, true) == 0 {
            return false;
        }
        RemovePropW(hwnd, TASKBAR_CLIP_PROPERTY).is_ok()
    }
}

fn show_all() -> bool {
    let mut unclipped = true;
    for hwnd in find_taskbars() {
        unclipped &= restore_taskbar_clip(hwnd);
        unsafe {
            let _ = ShowWindow(hwnd, SW_SHOWNA);
        }
    }
    unclipped
}

fn hide_all() {
    for hwnd in find_taskbars() {
        if quitting() {
            return;
        }
        clip_taskbar(hwnd);
        unsafe {
            if IsWindowVisible(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
        }
    }
}

fn auto_hide_matches(state: u32) -> bool {
    get_state() & ABS_AUTOHIDE == state & ABS_AUTOHIDE
}

fn snapshot_for_change(state: u32) -> Option<std::sync::Arc<super::desktop_icons::Layout>> {
    if auto_hide_matches(state) {
        return None;
    }
    try_snapshot(super::desktop_icons::keep, Duration::from_millis(400))
}

fn settle(icons: Option<std::sync::Arc<super::desktop_icons::Layout>>, wait: bool) {
    let Some(icons) = icons else { return };
    let (done, settled) = mpsc::sync_channel(1);
    let worker = std::thread::Builder::new()
        .name("lucent-icons-settle".into())
        .spawn(move || {
            icons.settle(if wait { &[150, 450] } else { &[250, 800, 2000] });
            let _ = done.send(());
        });
    if wait && worker.is_ok() {
        let _ = settled.recv_timeout(Duration::from_millis(900));
    }
}

fn restore_original(original: u32) -> bool {
    let Some(primary_before) = primary() else {
        return false;
    };
    let unclipped = show_all();
    // Avoid a needless work-area change, which can move the desktop icons.
    if !auto_hide_matches(original) {
        set_state(original);
    }
    unclipped && primary() == Some(primary_before) && auto_hide_matches(original)
}

/// The guardian repairs when the main process died without finishing restoration.
pub fn repair_from_persisted() -> bool {
    let Some(original) = read_persisted() else {
        return false;
    };
    let icons = if primary().is_some() {
        snapshot_for_change(original)
    } else {
        None
    };
    let restored = restore_original(original);
    if restored {
        clear_persisted();
    }
    settle(icons, true);
    restored
}

/// Recover a previous session before applying any mode. The original is otherwise
/// captured when an apply can see Explorer, including when the shell starts late.
pub fn init() {
    if let Some(previous) = read_persisted() {
        let icons = {
            let _lock = DISPLAY_LOCK.lock();
            ORIGINAL_STATE.store(previous, Ordering::SeqCst);
            MODIFIED.store(true, Ordering::SeqCst);
            restore_locked(true)
        };
        settle(icons, false);
    }
}

fn capture_original_once() -> Option<u32> {
    let original = ORIGINAL_STATE.load(Ordering::SeqCst);
    if original != UNCAPTURED {
        return Some(original);
    }
    let hwnd = primary()?;
    let state = get_state() & (ABS_AUTOHIDE | ABS_ALWAYSONTOP);
    if primary() != Some(hwnd) {
        return None;
    }
    ORIGINAL_STATE.store(state, Ordering::SeqCst);
    Some(state)
}

/// A settings change takes precedence over a temporary display mode.
pub fn apply(mode: TaskbarMode) {
    change_display(|_| mode.into());
}

/// True if the shortcut can flip between the configured and visible states.
pub fn shortcut_available() -> bool {
    !quitting() && TaskbarDisplay::current() != TaskbarDisplay::Native
}

/// Lucent stands in for the taskbar while auto-hide or completely hidden is effective.
pub fn replaced() -> bool {
    !quitting()
        && MODIFIED.load(Ordering::SeqCst)
        && TaskbarDisplay::current().replaces_native_taskbar()
}

pub fn toggle_native_visibility() {
    change_display(TaskbarDisplay::after_shortcut);
}

/// Reapply the effective mode, including a temporary reveal, when Explorer restarts.
pub fn reapply() {
    if shortcut_available() {
        change_display(|current| current);
    }
}

fn change_display(next: impl FnOnce(TaskbarDisplay) -> TaskbarDisplay) {
    let icons = {
        let _lock = DISPLAY_LOCK.lock();
        if quitting() {
            return;
        }
        let mode = next(TaskbarDisplay::current());
        if mode == TaskbarDisplay::Native {
            super::appbar::release_all();
            restore_locked(true)
        } else {
            apply_display(mode)
        }
    };
    if quitting() {
        // A fast exit hook may have found the lock held. Its recovery file is still intact.
        restore_immediately_for_exit();
    } else {
        settle(icons, false);
    }
}

fn apply_display(mode: TaskbarDisplay) -> Option<std::sync::Arc<super::desktop_icons::Layout>> {
    // Keep the requested display mode so TaskbarCreated can retry once Explorer arrives.
    CURRENT_MODE.store(mode as u8, Ordering::SeqCst);
    let original = capture_original_once()?;
    let state = (original & ABS_ALWAYSONTOP)
        | if mode.replaces_native_taskbar() {
            ABS_AUTOHIDE
        } else {
            0
        };
    let icons = snapshot_for_change(state);
    if quitting() || primary().is_none() || !persist_original(original) {
        return None;
    }
    MODIFIED.store(true, Ordering::SeqCst);
    if mode != TaskbarDisplay::CompletelyHidden {
        show_all();
    }
    if !quitting() && !auto_hide_matches(state) {
        set_state(state);
    }
    if mode == TaskbarDisplay::CompletelyHidden {
        hide_all();
    }
    icons
}

/// In completely hidden mode, Explorer can re-show a tray when Start opens.
pub fn enforce_hidden() {
    if quitting() || TaskbarDisplay::current() != TaskbarDisplay::CompletelyHidden {
        return;
    }
    {
        let Some(_lock) = DISPLAY_LOCK.try_lock() else {
            return;
        };
        if MODIFIED.load(Ordering::SeqCst)
            && TaskbarDisplay::current() == TaskbarDisplay::CompletelyHidden
        {
            hide_all();
        }
    }
    if quitting() {
        restore_immediately_for_exit();
    }
}

/// Explorer turned auto-hide off by itself while the mode Lucent holds wants it on. It does that as it re-docks its
/// taskbars after the screens changed (DisplayPort screens drop out for a few seconds when they wake up): back on its
/// screen, the main taskbar finds a secondary one still registered as that edge's auto-hide bar from where it stood in
/// between, gives auto-hide up and says so in a box (« Une barre d'outils est déjà masquée sur ce côté de l'écran »,
/// measured 2026-12-15). The hidden taskbar then keeps its space reserved.
pub fn auto_hide_dropped() -> bool {
    replaced() && get_state() & ABS_AUTOHIDE == 0
}

/// Closes that box, as its only button (OK) would: a dialog of Explorer's owned by one of its taskbars. Only meant for
/// right after Explorer gave auto-hide up (`auto_hide_dropped`). True when one was closed.
pub fn close_auto_hide_box() -> bool {
    struct Ctx {
        trays: Vec<isize>,
        closed: bool,
    }
    unsafe extern "system" fn cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let ctx = unsafe { &mut *(lparam.0 as *mut Ctx) };
        let owner = unsafe { GetWindow(hwnd, GW_OWNER) }.map_or(0, |o| o.0 as isize);
        if owner != 0 && ctx.trays.contains(&owner) && unsafe { IsWindowVisible(hwnd) }.as_bool() && super::dock::class_name(hwnd) == "#32770" {
            ctx.closed |= unsafe { PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) }.is_ok();
        }
        BOOL(1)
    }
    let mut ctx = Ctx { trays: find_taskbars().iter().map(|h| h.0 as isize).collect(), closed: false };
    if ctx.trays.is_empty() {
        return false;
    }
    unsafe {
        let _ = EnumWindows(Some(cb), LPARAM(&mut ctx as *mut Ctx as isize));
    }
    ctx.closed
}

/// Restore for good, with a bounded opportunity to preserve icon positions on a normal quit.
pub fn restore_for_exit() {
    QUITTING.store(true, Ordering::SeqCst);
    let reserved = super::appbar::reserving().then(|| try_snapshot(super::desktop_icons::keep, Duration::from_millis(400))).flatten();
    super::appbar::release_all();
    let icons = DISPLAY_LOCK
        .try_lock()
        .and_then(|_lock| restore_locked(true)).or(reserved);
    settle(icons, true);
}

/// Session-end and crash hooks must not wait for a desktop-view snapshot or a lock.
pub fn restore_immediately_for_exit() {
    QUITTING.store(true, Ordering::SeqCst);
    restore();
}

/// Lucent is exiting: nothing may hide the taskbar or reserve screen space again.
pub fn quitting() -> bool {
    QUITTING.load(Ordering::SeqCst)
}

/// The exit was called off (an update whose installer never started): apply works again.
pub fn cancel_quit() {
    QUITTING.store(false, Ordering::SeqCst);
}

/// Fast, idempotent restoration. If an Explorer mutation is interrupted, the
/// mutator retries at its end and the guardian can retry from disk after process exit.
pub fn restore() {
    super::appbar::release_all();
    if let Some(_lock) = DISPLAY_LOCK.try_lock() {
        restore_locked(false);
    }
}

fn restore_locked(preserve_icons: bool) -> Option<std::sync::Arc<super::desktop_icons::Layout>> {
    CURRENT_MODE.store(TaskbarDisplay::Native as u8, Ordering::SeqCst);
    if !MODIFIED.load(Ordering::SeqCst) {
        return None;
    }
    let original = ORIGINAL_STATE.load(Ordering::SeqCst);
    let icons = if preserve_icons && primary().is_some() {
        snapshot_for_change(original)
    } else {
        None
    };
    if restore_original(original) {
        MODIFIED.store(false, Ordering::SeqCst);
        clear_persisted();
    }
    icons
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::win32::desktop_icons::{Layout, snapshot};

    #[test]
    fn shortcut_restores_the_mode_it_temporarily_replaced() {
        use TaskbarDisplay::*;
        for (preferred, shown) in [
            (AutoHide, VisibleFromAutoHide),
            (CompletelyHidden, VisibleFromHidden),
        ] {
            assert_eq!(preferred.after_shortcut(), shown);
            assert_eq!(shown.after_shortcut(), preferred);
            assert!(preferred.replaces_native_taskbar());
            assert!(
                !shown.replaces_native_taskbar(),
                "the tray host must yield to the native taskbar"
            );
        }
        assert_eq!(Native.after_shortcut(), Native);
        assert!(!Native.replaces_native_taskbar());
    }

    #[test]
    fn a_stalled_snapshot_does_not_hold_up_a_taskbar_change() {
        let (release, blocked) = mpsc::channel();
        let result = try_snapshot(
            move || {
                let _ = blocked.recv();
                None
            },
            Duration::from_millis(20),
        );
        let _ = release.send(());
        assert!(result.is_none());
    }

    #[test]
    fn hidden_taskbar_region_can_be_restored_without_removing_an_existing_clip() {
        use windows::Win32::Graphics::Gdi::{
            CreateRectRgn, NULLREGION, SIMPLEREGION, SetWindowRgn,
        };
        use windows::Win32::UI::WindowsAndMessaging::{
            CreateWindowExW, DestroyWindow, WINDOW_EX_STYLE, WS_OVERLAPPEDWINDOW,
        };

        let hwnd = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                w!("STATIC"),
                w!("Taskbar region test"),
                WS_OVERLAPPEDWINDOW,
                0,
                0,
                300,
                200,
                None,
                None,
                None,
                None,
            )
            .expect("create a test window")
        };
        let original = taskbar_region(hwnd);
        clip_taskbar(hwnd);
        let clipped = taskbar_region(hwnd);
        clip_taskbar(hwnd);
        restore_taskbar_clip(hwnd);
        let restored = taskbar_region(hwnd);

        let custom = unsafe { CreateRectRgn(0, 0, 40, 50) };
        assert_ne!(unsafe { SetWindowRgn(hwnd, Some(custom), false) }, 0);
        clip_taskbar(hwnd);
        restore_taskbar_clip(hwnd);
        let preserved = taskbar_region(hwnd);
        unsafe { DestroyWindow(hwnd).expect("destroy test window") };

        assert_eq!(clipped, NULLREGION);
        assert_eq!(restored, original);
        assert_eq!(preserved, SIMPLEREGION);
    }

    /// Each icon as its (column, row) cell: with « Align to grid » Explorer re-spaces the rows to the new height
    /// (149 -> 155 px seen here), so pixels change while the arrangement does not.
    fn cells(l: &Layout) -> Vec<(usize, usize)> {
        let p = l.positions();
        let rank = |v: Vec<i32>| {
            let mut u = v.clone();
            u.sort();
            u.dedup();
            v.iter()
                .map(|x| u.binary_search(x).unwrap())
                .collect::<Vec<_>>()
        };
        let (xs, ys) = (
            rank(p.iter().map(|q| q.0).collect()),
            rank(p.iter().map(|q| q.1).collect()),
        );
        xs.into_iter().zip(ys).collect()
    }

    /// Live: flips auto-hide off and back on this PC (the taskbar shows for a moment): every desktop icon keeps its
    /// cell after each flip, and a displaced icon is put back. State and icons are restored at the end.
    #[test]
    #[ignore]
    fn live_desktop_icons_survive_an_auto_hide_flip() {
        let original = get_state();
        let before = snapshot().expect("desktop icons readable");
        let change_state = |state| {
            let icons = snapshot_for_change(state);
            set_state(state);
            settle(icons, true);
        };
        let wait = || std::thread::sleep(std::time::Duration::from_millis(1500));
        change_state(original ^ ABS_AUTOHIDE);
        wait();
        let flipped = snapshot().map(|l| cells(&l)).unwrap_or_default();
        change_state(original);
        wait();
        let back = snapshot().expect("readable");
        set_state(original);
        before.reapply();
        let restored = snapshot().expect("readable");
        assert_eq!(
            flipped,
            cells(&before),
            "icons changed cells after the first flip"
        );
        assert_eq!(
            cells(&back),
            cells(&before),
            "icons changed cells after flipping back"
        );
        assert_eq!(
            restored.positions(),
            before.positions(),
            "reapply puts every icon back exactly"
        );
        println!(
            "{} icons kept their cells through both flips",
            before.positions().len()
        );
    }
}
