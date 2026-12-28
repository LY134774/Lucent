//! Pictures of the real interface, drawn by the real renderer in a hidden window: nothing shows on screen and no
//! setting is touched. `LUCENT_SHOTS=<folder> cargo test -p lucent-app shots -- --ignored --nocapture`.

use lucent_render::{Frost, GlassDraw, GlassRenderer, Gpu, Hover, Look, Rgba, frost_preset};
use serde_json::json;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, WS_EX_NOREDIRECTIONBITMAP, WS_POPUP};
use windows::core::w;

use super::*;
use crate::dock::{Dock, PAD};
use crate::ui::icons::{Layers, Pictures};
use crate::ui::paint::Painter;
use crate::ui::theme::Theme;
use crate::widgets::{CxParts, Span};

const SCALE: f32 = 2.0;

struct Stage {
    hwnd: HWND,
    renderer: Option<GlassRenderer>,
}

impl Stage {
    fn new(w: f32, h: f32) -> Stage {
        let (w, h) = ((w * SCALE) as u32, (h * SCALE) as u32);
        let hwnd = unsafe { CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP, w!("STATIC"), w!(""), WS_POPUP, 0, 0, w as i32, h as i32, None, None, None, None) }.unwrap();
        let instance = lucent_render::instance();
        let surface = lucent_render::surface_of(&instance, hwnd.0 as isize).unwrap();
        let gpu = Gpu::new(&instance, &surface, None).unwrap();
        Stage { hwnd, renderer: Some(GlassRenderer::new(&gpu, surface, w, h, "en").unwrap()) }
    }

    fn r(&mut self) -> &mut GlassRenderer {
        self.renderer.as_mut().unwrap()
    }

    /// Over a mid-grey desktop.
    fn save(&mut self, name: &str, glass: &GlassDraw, quads: &[Quad], texts: &[lucent_render::TextDraw]) {
        let (w, h, px) = self.r().snapshot(glass, &[], quads, texts, (quads.len(), texts.len())).unwrap();
        let rgb: Vec<u8> = px.chunks_exact(4).flat_map(|p| [0, 1, 2].map(|i| (f32::from(p[i]) + 96.0 * (1.0 - f32::from(p[3]) / 255.0)).min(255.0) as u8)).collect();
        let to = std::path::Path::new(&std::env::var("LUCENT_SHOTS").expect("LUCENT_SHOTS")).join(format!("{name}.png"));
        image::RgbImage::from_raw(w, h, rgb).unwrap().save(to).unwrap();
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        self.renderer = None;
        let _ = unsafe { DestroyWindow(self.hwnd) };
    }
}

fn load(keys: Vec<String>, layers: &mut Layers, r: &mut GlassRenderer) {
    for key in keys {
        let mips = if let Some((side, src)) = key.strip_prefix(crate::ui::wallpaper::THUMB).and_then(|k| k.split_once('|')) {
            // Each picture is read once for every page (a debug build takes a second per 4K file).
            static SEEN: std::sync::Mutex<Option<HashMap<String, Option<[Vec<Vec<u8>>; 2]>>>> = std::sync::Mutex::new(None);
            let mut seen = SEEN.lock().unwrap();
            seen.get_or_insert_default().entry(src.into()).or_insert_with(|| crate::ui::wallpaper::thumb(src)).as_ref().map(|h| h[usize::from(side == "1")].clone())
        } else {
            let (style, of) = crate::ui::iconpack::split(&key).map_or((None, key.as_str()), |(s, of)| (Some(s), of));
            crate::read_icon(style, of)
        };
        if let Some(m) = mips {
            let layer = layers.assign(&key);
            r.set_icon(layer, &m);
        }
    }
}

fn look(t: &Theme, frost: Frost, radius: f32, pad: f32, shift: f32) -> Look {
    Look {
        frost: Frost { pure: 1.0, ..frost },
        radius,
        pad,
        dpr: SCALE,
        lum: 0.0,
        body: [t.surface[0], t.surface[1], t.surface[2]],
        body_end: t.surface_end.map(|c: Rgba| [c[0], c[1], c[2]]),
        body_shift: shift,
        bulge: 0.0,
        edge_dir: 1.0,
        ambient: [[1.0; 3]; 3],
        ambient_mix: 0.0,
        tint_fill: 0.0,
        opacity: 1.0,
        hollow: false,
        blob: [0.0; 4],
        blob_ext: 0.0,
        reach: 0.0,
        join: None,
    }
}

#[test]
#[ignore = "needs a GPU and LUCENT_SHOTS"]
fn shots_of_settings() {
    let mut data = Data::default();
    for (name, tab, lang, scroll) in [("wallpaper", Tab::Wallpaper, Lang::Fr, 0.0), ("wallpaper-2", Tab::Wallpaper, Lang::En, 460.0), ("look", Tab::Appearance, Lang::Fr, 0.0), ("look-2", Tab::Appearance, Lang::Fr, 520.0), ("look-3", Tab::Appearance, Lang::En, 1040.0), ("look-ar", Tab::Appearance, Lang::Ar, 0.0), ("dictation", Tab::AiChat, Lang::Fr, 9000.0), ("dictation-api", Tab::AiChat, Lang::De, 9000.0)] {
        let mut s = Settings::default();
        (s.theme, s.icon_pack) = ("custom/#5B1A2E/#D98A4B".into(), "bar".into());
        s.dictation.enabled = name.starts_with("dictation");
        s.dictation.source = if name.ends_with("api") { "api" } else { "local" }.into();
        let dark = theme::theme("obsidian", &s.accent);
        let size = theme::size("medium");
        let mut stage = Stage::new(W + 2.0 * PAD, H + 2.0 * PAD);
        stage.r().upload(32, 16, &[30, 30, 30, 255].repeat(32 * 16));
        let (mut icons, pictures) = (Layers::default(), Pictures::default());
        let mut st = State::new(tab, Vec::new(), 0);
        let mut input = crate::widgets::ui::Input::default();
        let mut p = Painter::new(SCALE, (W + 2.0 * PAD, H + 2.0 * PAD));
        for n in 0..12 {
            icons.set_pack(crate::ui::iconpack::prefix(&s.icon_pack, &dark));
            p = Painter::new(SCALE, (W + 2.0 * PAD, H + 2.0 * PAD));
            let (mut acts, mut pending) = (Vec::new(), Pending::default());
            let keys = {
                let parts = CxParts { settings: &s, theme: &dark, size: &size, lang, now: chrono::Local::now(), card_radius: RADIUS - 8.0, icons: &icons, pictures: &pictures };
                let cx = parts.cx(&data, "panel");
                let mut ui = Ui::new(&mut p, stage.r().text(), &mut input, &mut acts, &cx, 1.0);
                if n == 1 {
                    let id = ui.id(PANE);
                    ui.input.scroll.insert(id, scroll);
                }
                let mut edited = s.clone();
                st.paint(&mut ui, [PAD, PAD, W, H], &mut edited, &data, &mut pending, lang);
                std::mem::take(&mut ui.icons)
            };
            input.end_frame();
            if n == 0 && tab == Tab::Wallpaper {
                data.apply("wallpapers", crate::widgets::act::wallpapers());
            }
            let keys = keys.iter().filter_map(|k| icons.ask(k)).collect();
            load(keys, &mut icons, stage.r());
        }
        let glass = GlassDraw {
            look: look(&dark, frost_preset("obsidian", 0.2), RADIUS, PAD, 0.0),
            hover: Hover::default(),
            viewport: [0.0, 0.0, (W + 2.0 * PAD) * SCALE, (H + 2.0 * PAD) * SCALE],
            inner: [0.0, 0.0, 32.0, 16.0],
        };
        stage.save(&format!("settings-{name}"), &glass, &p.quads, &p.texts);
    }
}

/// The music tile under the cursor, one picture per width, and its full-screen button found by clicking along it.
#[test]
#[ignore = "needs a GPU and LUCENT_SHOTS"]
fn shots_of_the_stage_button() {
    for (name, span) in [("one", Span::One), ("two", Span::Two), ("three", Span::Three)] {
        let mut s = Settings::default();
        (s.theme, s.size, s.apps_max) = ("black".into(), "medium".into(), 0);
        let mut d = Dock::new(s, Lang::Fr);
        let h = d.window_height();
        d.set_window(900.0, h);
        d.set_layout([("media", span), ("clock", Span::Two)].map(|(id, span)| Item { instance: id.into(), widget: id.into(), span }).to_vec());
        d.widgets.data.apply("media:state", json!({ "available": true, "title": "Avec moi", "artist": "RnBoi, Nono La Grinta", "status": "Playing", "sourceApp": "Spotify.exe", "positionMs": 40_000, "durationMs": 182_000, "canNext": true, "canPrevious": true }));
        let mut stage = Stage::new(900.0, h);
        stage.r().upload(32, 16, &[60, 60, 60, 255].repeat(32 * 16));
        let mut frame = d.frame(1.0 / 60.0, stage.r().text(), SCALE);
        for _ in 0..60 {
            load(std::mem::take(&mut frame.load_icons), &mut d.icons, stage.r());
            frame = d.frame(1.0 / 30.0, stage.r().text(), SCALE);
        }
        let p = frame.pill;
        let y = p[1] + p[3] / 2.0;
        d.pointer_move((p[0] + 60.0, y));
        for _ in 0..30 {
            frame = d.frame(1.0 / 60.0, stage.r().text(), SCALE);
        }
        let glass = GlassDraw {
            look: look(&d.theme, frost_preset(&d.theme.id, 0.2), d.radius(), PAD, 0.0),
            hover: Hover::default(),
            viewport: [(p[0] - PAD) * SCALE, (p[1] - PAD) * SCALE, (p[2] + 2.0 * PAD) * SCALE, (p[3] + 2.0 * PAD) * SCALE],
            inner: [0.0, 0.0, 32.0, 16.0],
        };
        stage.save(&format!("stage-button-{name}"), &glass, &frame.quads, &frame.texts);
        let mut opened = Vec::new();
        for x in (p[0] as i32..(p[0] + p[2]) as i32).step_by(4) {
            let at = (x as f32, y);
            d.pointer_move(at);
            d.frame(1.0 / 60.0, stage.r().text(), SCALE);
            d.pointer_down(crate::dock::Button::Left, at, None);
            d.pointer_up(crate::dock::Button::Left, at, stage.r().text(), SCALE);
            for _ in 0..2 {
                if d.frame(1.0 / 60.0, stage.r().text(), SCALE).acts.iter().any(|a| matches!(a, crate::widgets::Act::Stage)) {
                    opened.push(x);
                }
            }
            d.dismiss();
        }
        eprintln!("{name}: pill {p:?}, opens at {opened:?}");
    }
}
