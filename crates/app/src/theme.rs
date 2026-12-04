//! Design system: colour tokens per style, typography from system fonts,
//! CJK/Arabic fallbacks and the custom background picture.
//!
//! Direction: near-black, calm surfaces with one warm accent; hierarchy from
//! type weight and spacing rather than borders.

use crate::i18n::{CjkFont, Script};
use eframe::egui::{self, Color32, CornerRadius, FontFamily, FontId, Stroke, TextStyle, Visuals};
use std::sync::Arc;

pub const STYLES: [&str; 4] = ["Carbon", "Midnight", "Olive", "Arctic"];

#[derive(Clone, Copy)]
pub struct Tokens {
    pub dark: bool,
    /// Window background.
    pub bg: Color32,
    /// Panels and cards.
    pub surface: Color32,
    /// Raised elements inside cards (inputs, chips).
    pub raised: Color32,
    /// Hover state of raised elements.
    pub hover: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub faint: Color32,
    pub accent: Color32,
    /// Text on top of the accent colour.
    pub on_accent: Color32,
    pub good: Color32,
    pub warn: Color32,
    pub bad: Color32,
}

pub fn tokens(style: usize) -> Tokens {
    let base = Tokens {
        dark: true,
        bg: Color32::from_rgb(10, 11, 13),
        surface: Color32::from_rgb(17, 19, 23),
        raised: Color32::from_rgb(25, 28, 33),
        hover: Color32::from_rgb(33, 37, 44),
        border: Color32::from_rgb(38, 43, 51),
        text: Color32::from_rgb(234, 236, 240),
        muted: Color32::from_rgb(140, 149, 163),
        faint: Color32::from_rgb(88, 96, 108),
        accent: Color32::from_rgb(245, 165, 36),
        on_accent: Color32::from_rgb(20, 14, 4),
        good: Color32::from_rgb(74, 201, 126),
        warn: Color32::from_rgb(240, 180, 60),
        bad: Color32::from_rgb(240, 96, 88),
    };
    match style {
        1 => Tokens {
            bg: Color32::from_rgb(8, 11, 18),
            surface: Color32::from_rgb(13, 18, 28),
            raised: Color32::from_rgb(20, 27, 40),
            hover: Color32::from_rgb(28, 37, 54),
            border: Color32::from_rgb(34, 45, 64),
            accent: Color32::from_rgb(78, 168, 255),
            on_accent: Color32::from_rgb(4, 14, 28),
            ..base
        },
        2 => Tokens {
            bg: Color32::from_rgb(12, 13, 10),
            surface: Color32::from_rgb(19, 21, 16),
            raised: Color32::from_rgb(28, 31, 23),
            hover: Color32::from_rgb(37, 41, 30),
            border: Color32::from_rgb(45, 50, 37),
            text: Color32::from_rgb(232, 232, 220),
            accent: Color32::from_rgb(181, 201, 90),
            on_accent: Color32::from_rgb(16, 20, 6),
            ..base
        },
        3 => Tokens {
            dark: false,
            bg: Color32::from_rgb(241, 243, 246),
            surface: Color32::WHITE,
            raised: Color32::from_rgb(242, 244, 247),
            hover: Color32::from_rgb(232, 235, 240),
            border: Color32::from_rgb(222, 226, 232),
            text: Color32::from_rgb(20, 23, 28),
            muted: Color32::from_rgb(92, 100, 112),
            faint: Color32::from_rgb(150, 157, 168),
            accent: Color32::from_rgb(37, 99, 235),
            on_accent: Color32::WHITE,
            good: Color32::from_rgb(22, 150, 80),
            warn: Color32::from_rgb(190, 120, 10),
            bad: Color32::from_rgb(210, 50, 45),
        },
        _ => base,
    }
}

pub const SEMIBOLD: &str = "semibold";

pub fn semibold() -> FontFamily {
    FontFamily::Name(SEMIBOLD.into())
}

pub fn font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn font_sb(size: f32) -> FontId {
    FontId::new(size, semibold())
}

/// (regular, semibold) UI fonts from the system: Segoe UI on Windows, Inter elsewhere.
fn ui_font_files() -> (Option<Vec<u8>>, Option<Vec<u8>>) {
    let read = |paths: &[std::path::PathBuf]| paths.iter().find_map(|p| std::fs::read(p).ok());
    #[cfg(windows)]
    {
        let dir = std::env::var_os("WINDIR").map(std::path::PathBuf::from).unwrap_or_else(|| "C:\\Windows".into()).join("Fonts");
        (read(&[dir.join("segoeui.ttf")]), read(&[dir.join("seguisb.ttf"), dir.join("segoeuib.ttf")]))
    }
    #[cfg(not(windows))]
    {
        let inter = std::path::PathBuf::from("/usr/share/fonts/opentype/inter");
        let dejavu = std::path::PathBuf::from("/usr/share/fonts/truetype/dejavu");
        (
            read(&[inter.join("Inter-Regular.otf"), dejavu.join("DejaVuSans.ttf")]),
            read(&[inter.join("Inter-SemiBold.otf"), dejavu.join("DejaVuSans-Bold.ttf")]),
        )
    }
}

/// Install UI fonts. The `semibold` family always exists (falls back to the regular face).
pub fn install_fonts(ctx: &egui::Context) {
    let mut defs = egui::FontDefinitions::default();
    let (regular, semi) = ui_font_files();
    let mut prop = defs.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    if let Some(r) = regular {
        defs.font_data.insert("ui".into(), Arc::new(egui::FontData::from_owned(r)));
        prop.insert(0, "ui".into());
    }
    let mut sb = prop.clone();
    if let Some(s) = semi {
        defs.font_data.insert("ui-semibold".into(), Arc::new(egui::FontData::from_owned(s)));
        sb.insert(0, "ui-semibold".into());
    }
    defs.families.insert(FontFamily::Proportional, prop);
    defs.families.insert(semibold(), sb);
    ctx.set_fonts(defs);
}

pub fn apply_style(ctx: &egui::Context, style: usize) {
    let t = tokens(style);
    let mut v = if t.dark { Visuals::dark() } else { Visuals::light() };
    v.panel_fill = t.bg;
    v.window_fill = t.surface;
    v.window_stroke = Stroke::new(1.0, t.border);
    v.extreme_bg_color = t.raised;
    v.faint_bg_color = t.surface;
    v.override_text_color = Some(t.text);
    v.hyperlink_color = t.accent;
    v.selection.bg_fill = t.accent.gamma_multiply(0.35);
    v.selection.stroke = Stroke::new(1.0, t.accent);
    v.window_corner_radius = CornerRadius::same(12);
    v.menu_corner_radius = CornerRadius::same(10);
    let w = &mut v.widgets;
    w.noninteractive.bg_stroke = Stroke::new(1.0, t.border);
    w.noninteractive.fg_stroke = Stroke::new(1.0, t.muted);
    for (st, fill) in [(&mut w.inactive, t.raised), (&mut w.hovered, t.hover), (&mut w.active, t.hover), (&mut w.open, t.raised)] {
        st.bg_fill = fill;
        st.weak_bg_fill = fill;
        st.bg_stroke = Stroke::NONE;
        st.corner_radius = CornerRadius::same(8);
        st.fg_stroke = Stroke::new(1.0, t.text);
        st.expansion = 0.0;
    }
    w.hovered.bg_stroke = Stroke::new(1.0, t.border);
    w.active.bg_stroke = Stroke::new(1.0, t.accent);
    ctx.set_visuals(v);
    ctx.global_style_mut(|s| {
        s.text_styles = [
            (TextStyle::Small, font(12.0)),
            (TextStyle::Body, font(14.0)),
            (TextStyle::Button, font(14.0)),
            (TextStyle::Heading, font_sb(20.0)),
            (TextStyle::Monospace, FontId::new(13.0, FontFamily::Monospace)),
        ]
        .into();
        s.spacing.item_spacing = egui::vec2(8.0, 8.0);
        s.spacing.button_padding = egui::vec2(12.0, 6.0);
        s.spacing.interact_size = egui::vec2(36.0, 30.0);
        s.spacing.combo_height = 320.0;
        s.spacing.slider_width = 200.0;
        s.spacing.window_margin = egui::Margin::same(16);
    });
}

/// Font files shipped with Windows; loaded at runtime so the exe stays small.
fn system_font(script: Script) -> Option<Vec<u8>> {
    let dir = std::env::var_os("WINDIR").map(std::path::PathBuf::from).unwrap_or_else(|| "C:\\Windows".into()).join("Fonts");
    let candidates: &[&str] = match script {
        Script::Latin => return None,
        Script::Cjk(CjkFont::Chinese) => &["msyh.ttc", "simsun.ttc"],
        Script::Cjk(CjkFont::Japanese) => &["YuGothM.ttc", "msgothic.ttc", "meiryo.ttc"],
        Script::Cjk(CjkFont::Korean) => &["malgun.ttf", "gulim.ttc"],
        Script::Arabic => &["segoeui.ttf", "arial.ttf", "tahoma.ttf"],
    };
    candidates.iter().find_map(|f| std::fs::read(dir.join(f)).ok())
}

/// Add a fallback font for the UI language if it needs glyphs the UI font lacks.
/// Returns false when no system font was found (text will show as boxes).
pub fn ensure_font(ctx: &egui::Context, script: Script, loaded: &mut Vec<Script>) -> bool {
    if script == Script::Latin || loaded.contains(&script) {
        return true;
    }
    let Some(bytes) = system_font(script) else { return false };
    let name = format!("system-{script:?}");
    use egui::epaint::text::{FontInsert, FontPriority, InsertFontFamily};
    let families = [FontFamily::Proportional, semibold(), FontFamily::Monospace]
        .into_iter()
        .map(|family| InsertFontFamily { family, priority: FontPriority::Lowest })
        .collect();
    ctx.add_font(FontInsert::new(&name, egui::FontData::from_owned(bytes), families));
    loaded.push(script);
    true
}

pub struct Background {
    pub texture: egui::TextureHandle,
    pub size: egui::Vec2,
}

/// Decode a PNG/JPEG picture into a texture (large pictures are scaled down to 2560 px).
pub fn load_background(ctx: &egui::Context, path: &std::path::Path) -> Result<Background, String> {
    let meta = std::fs::metadata(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if meta.len() > 64 << 20 {
        return Err("picture is larger than 64 MB".into());
    }
    let img = image::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let img = if img.width() > 2560 || img.height() > 2560 { img.thumbnail(2560, 2560) } else { img };
    let rgba = img.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    let color = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
    let texture = ctx.load_texture("background", color, egui::TextureOptions::LINEAR);
    Ok(Background { texture, size: egui::vec2(size[0] as f32, size[1] as f32) })
}

/// Paint the picture covering `rect` (cropped, aspect kept) under a dark veil.
pub fn paint_background(painter: &egui::Painter, rect: egui::Rect, bg: &Background, dim: f32) {
    let scale = (rect.width() / bg.size.x).max(rect.height() / bg.size.y);
    let shown = bg.size * scale;
    let uv_w = (rect.width() / shown.x).min(1.0);
    let uv_h = (rect.height() / shown.y).min(1.0);
    let uv = egui::Rect::from_min_max(egui::pos2((1.0 - uv_w) / 2.0, (1.0 - uv_h) / 2.0), egui::pos2((1.0 + uv_w) / 2.0, (1.0 + uv_h) / 2.0));
    painter.image(bg.texture.id(), rect, uv, Color32::WHITE);
    painter.rect_filled(rect, CornerRadius::ZERO, Color32::from_black_alpha((dim.clamp(0.0, 0.95) * 255.0) as u8));
}
