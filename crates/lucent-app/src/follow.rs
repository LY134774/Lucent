//! « Take the color from »: the bar's colours taken from the wallpaper, Windows' accent
//! (`Settings::bar_follow`), as the id of a bar colour theme. Read on the poller's thread, never the UI's.

use std::sync::Mutex;

use lucent_core::win32::color_mode;

use lucent_render::Rgba;

use crate::ui::theme::{custom_id, from_oklab, hex, oklab};

/// A colour as a bar can wear it: its hue, dark and quiet enough for white text (`level` 0 = the darker end, 1 = the lighter).
fn quiet(c: Rgba, level: f32) -> Rgba {
    let [_, a, b] = oklab(c);
    let chroma = a.hypot(b);
    let keep = if chroma > 1e-4 { (chroma * 0.75).min(0.085 + 0.02 * level) / chroma } else { 0.0 };
    from_oklab([0.27 + 0.17 * level, a * keep, b * keep], 1.0)
}

/// Theme id for a source's colours, the first one first: a second colour of another hue makes the gradient's other end.
pub fn theme_of(colors: &[Rgba]) -> Option<String> {
    let first = *colors.first()?;
    let hue = |c: Rgba| { let [_, a, b] = oklab(c); (b.atan2(a), a.hypot(b)) };
    let other = colors[1..].iter().copied().find(|c| {
        let ((h0, _), (h1, c1)) = (hue(first), hue(*c));
        let apart = (h1 - h0 + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        // Close hues make a calm gradient; opposite ones meet in mud.
        c1 > 0.04 && apart.abs() < 1.6
    });
    Some(custom_id(quiet(first, 0.0), Some(quiet(other.unwrap_or(first), 1.0))))
}

/// The last wallpaper read: its path, when it was written and the theme it gave (a 4K picture takes ~0.1 s to decode).
type Seen = (String, Option<std::time::SystemTime>, Option<String>);
static SEEN: Mutex<Option<Seen>> = Mutex::new(None);

fn from_wallpaper() -> Option<String> {
    let path = screens().ok()?.into_iter().map(|s| s.picture).find(|p| !p.is_empty())?;
    let written = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
    let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((p, w, theme)) = &*seen {
        if (p, w) == (&path, &written) {
            return theme.clone();
        }
    }
    let colors = std::fs::read(&path).ok().and_then(|b| image::load_from_memory(&b).ok()).and_then(|i| crate::ui::icons::cover_palette(&i));
    let theme = colors.and_then(|c| theme_of(&c.map(|[r, g, b]| [r, g, b, 1.0])));
    *seen = Some((path, written, theme.clone()));
    theme
}

/// The bar colour theme for `source` now (None: nothing to follow, the bar stays as it is).
pub fn read(source: &str) -> Option<String> {
    match source {
        "lights" => theme_of(&lucent_core::win32::lights::colors().iter().map(|c| { let [r, g, b] = c.map(|v| v as f32 / 255.0); [r, g, b, 1.0] }).collect::<Vec<_>>()),
        "wallpaper" => from_wallpaper(),
        "accent" => theme_of(&[hex(&color_mode::accent()?)?]),
        _ => None,
    }
}

/// A bar colour as lights can show it: full strength, a little purer (a dark teal bar would leave the lights off).
pub fn led(c: Rgba) -> [u8; 3] {
    let max = c[0].max(c[1]).max(c[2]);
    let min = c[0].min(c[1]).min(c[2]);
    if max < 0.02 {
        return [90; 3];
    }
    // A colour gets purer, a grey stays a plain white light.
    let pure = if (max - min) / max > 0.12 { 0.75 } else { 0.0 };
    [c[0], c[1], c[2]].map(|v| (((v - min * pure) / (max - min * pure)).clamp(0.0, 1.0) * 255.0).round() as u8)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::theme::{custom_colors, theme};

    #[test]
    fn a_neon_light_gives_a_quiet_dark_bar_of_the_same_hue() {
        let id = theme_of(&[hex("#0700FF").unwrap()]).unwrap();
        let (a, b) = custom_colors(&id).unwrap();
        for c in [a, b.unwrap()] {
            assert!(c[2] > c[0] && c[2] > c[1] && c[2] < 0.6, "blue, not neon: {c:?}");
        }
        assert!(theme(&id, "#0A84FF").text[0] > 0.9, "white text");
        // A grey source gives greys, black included.
        for grey in ["#808080", "#000000"] {
            let (a, _) = custom_colors(&theme_of(&[hex(grey).unwrap()]).unwrap()).unwrap();
            assert!((a[0] - a[2]).abs() < 0.02, "{a:?}");
        }
        assert_eq!(theme_of(&[]), None);
    }

    #[test]
    fn the_second_end_takes_a_near_hue_and_leaves_an_opposite_one() {
        let end = |second: &str| custom_colors(&theme_of(&[hex("#1060FF").unwrap(), hex(second).unwrap()]).unwrap()).unwrap().1.unwrap();
        let green = end("#10C8A0");
        assert!(green[1] > green[0] && green[1] >= green[2] * 0.95, "{green:?}");
        let orange = end("#FF8010");
        assert!(orange[2] > orange[0], "stays blue: {orange:?}");
    }
}

use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize};
use windows::Win32::UI::Shell::{DesktopWallpaper, IDesktopWallpaper};
use windows::core::{HSTRING, PWSTR};

/// One screen: Windows' id for it, its size in px and its picture (empty: a plain colour).
#[derive(Debug, Clone, PartialEq)]
struct Screen {
    pub id: String,
    pub size: (u32, u32),
    pub picture: String,
}

fn taken(p: PWSTR) -> String {
    unsafe {
        let s = p.to_string().unwrap_or_default();
        CoTaskMemFree(Some(p.0 as *const core::ffi::c_void));
        s
    }
}

fn with<T>(f: impl FnOnce(&IDesktopWallpaper) -> windows::core::Result<T>) -> Result<T, String> {
    unsafe {
        let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let r = CoCreateInstance::<_, IDesktopWallpaper>(&DesktopWallpaper, None, CLSCTX_ALL).and_then(|w| f(&w));
        if com.is_ok() {
            CoUninitialize();
        }
        r.map_err(|e| e.message().to_string())
    }
}

/// The screens in the order Lucent numbers its bars: the primary one first, then from left to right.
fn screens() -> Result<Vec<Screen>, String> {
    with(|w| unsafe {
        let mut out = Vec::new();
        for i in 0..w.GetMonitorDevicePathCount()? {
            let id = taken(w.GetMonitorDevicePathAt(i)?);
            // A screen Windows remembers but that is unplugged has no rectangle.
            let Ok(r) = w.GetMonitorRECT(&HSTRING::from(id.as_str())) else { continue };
            let picture = w.GetWallpaper(&HSTRING::from(id.as_str())).map(taken).unwrap_or_default();
            out.push(((r.left != 0 || r.top != 0, r.left), Screen { id, size: ((r.right - r.left).unsigned_abs(), (r.bottom - r.top).unsigned_abs()), picture }));
        }
        out.sort_by_key(|(at, _)| *at);
        Ok(out.into_iter().map(|(_, s)| s).collect())
    })
}
