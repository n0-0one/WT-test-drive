//! App styles, system fonts for CJK/Arabic UI, and the custom background picture.

use crate::i18n::{CjkFont, Script};
use eframe::egui::{self, Color32, CornerRadius, Stroke, Visuals};

pub const STYLES: [&str; 4] = ["Graphite", "Daylight", "Olive Drab", "Deep Sea"];

struct Palette {
    dark: bool,
    bg: Color32,
    panel: Color32,
    card: Color32,
    accent: Color32,
    text: Color32,
}

fn palette(style: usize) -> Palette {
    match style {
        1 => Palette {
            dark: false,
            bg: Color32::from_rgb(236, 238, 241),
            panel: Color32::from_rgb(246, 247, 249),
            card: Color32::WHITE,
            accent: Color32::from_rgb(214, 96, 16),
            text: Color32::from_rgb(28, 30, 34),
        },
        2 => Palette {
            dark: true,
            bg: Color32::from_rgb(28, 31, 24),
            panel: Color32::from_rgb(36, 40, 31),
            card: Color32::from_rgb(46, 51, 39),
            accent: Color32::from_rgb(196, 178, 92),
            text: Color32::from_rgb(226, 224, 208),
        },
        3 => Palette {
            dark: true,
            bg: Color32::from_rgb(14, 22, 34),
            panel: Color32::from_rgb(19, 30, 46),
            card: Color32::from_rgb(26, 40, 60),
            accent: Color32::from_rgb(64, 170, 230),
            text: Color32::from_rgb(214, 226, 240),
        },
        _ => Palette {
            dark: true,
            bg: Color32::from_rgb(22, 23, 26),
            panel: Color32::from_rgb(29, 31, 35),
            card: Color32::from_rgb(38, 40, 46),
            accent: Color32::from_rgb(240, 130, 40),
            text: Color32::from_rgb(222, 224, 228),
        },
    }
}

pub fn accent(style: usize) -> Color32 {
    palette(style).accent
}

pub fn card_fill(style: usize) -> Color32 {
    palette(style).card
}

pub fn apply_style(ctx: &egui::Context, style: usize) {
    let p = palette(style);
    let mut v = if p.dark { Visuals::dark() } else { Visuals::light() };
    v.panel_fill = p.panel;
    v.window_fill = p.panel;
    v.extreme_bg_color = p.bg;
    v.faint_bg_color = p.card;
    v.override_text_color = Some(p.text);
    v.hyperlink_color = p.accent;
    v.selection.bg_fill = p.accent.linear_multiply(0.55);
    v.selection.stroke = Stroke::new(1.0, p.text);
    v.window_corner_radius = CornerRadius::same(8);
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = CornerRadius::same(6);
    }
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, p.accent);
    v.widgets.active.bg_fill = p.accent.linear_multiply(0.8);
    ctx.set_visuals(v);
    ctx.global_style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(10.0, 5.0);
        s.spacing.interact_size.y = 24.0;
    });
}

/// Font files shipped with Windows; loaded at runtime so the exe stays small.
fn system_font(script: Script) -> Option<(Vec<u8>, u32)> {
    let dir = std::env::var_os("WINDIR").map(std::path::PathBuf::from).unwrap_or_else(|| "C:\\Windows".into()).join("Fonts");
    let candidates: &[(&str, u32)] = match script {
        Script::Latin => return None,
        Script::Cjk(CjkFont::Chinese) => &[("msyh.ttc", 0), ("simsun.ttc", 0)],
        Script::Cjk(CjkFont::Japanese) => &[("YuGothM.ttc", 0), ("msgothic.ttc", 0), ("meiryo.ttc", 0)],
        Script::Cjk(CjkFont::Korean) => &[("malgun.ttf", 0), ("gulim.ttc", 0)],
        Script::Arabic => &[("segoeui.ttf", 0), ("arial.ttf", 0), ("tahoma.ttf", 0)],
    };
    candidates.iter().find_map(|(f, idx)| std::fs::read(dir.join(f)).ok().map(|b| (b, *idx)))
}

/// Add a fallback font for the UI language if it needs glyphs egui does not bundle.
/// Returns false when no system font was found (text will show as boxes).
pub fn ensure_font(ctx: &egui::Context, script: Script, loaded: &mut Vec<Script>) -> bool {
    if script == Script::Latin || loaded.contains(&script) {
        return true;
    }
    let Some((bytes, index)) = system_font(script) else { return false };
    let mut data = egui::FontData::from_owned(bytes);
    data.index = index;
    let name = format!("system-{script:?}");
    let families = vec![
        egui::epaint::text::InsertFontFamily { family: egui::FontFamily::Proportional, priority: egui::epaint::text::FontPriority::Lowest },
        egui::epaint::text::InsertFontFamily { family: egui::FontFamily::Monospace, priority: egui::epaint::text::FontPriority::Lowest },
    ];
    ctx.add_font(egui::epaint::text::FontInsert::new(&name, data, families));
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

/// Paint the picture covering `rect` (cropped, aspect kept) with a dark overlay.
pub fn paint_background(ui: &egui::Ui, rect: egui::Rect, bg: &Background, dim: f32) {
    let scale = (rect.width() / bg.size.x).max(rect.height() / bg.size.y);
    let shown = bg.size * scale;
    let uv_w = (rect.width() / shown.x).min(1.0);
    let uv_h = (rect.height() / shown.y).min(1.0);
    let uv = egui::Rect::from_min_max(egui::pos2((1.0 - uv_w) / 2.0, (1.0 - uv_h) / 2.0), egui::pos2((1.0 + uv_w) / 2.0, (1.0 + uv_h) / 2.0));
    let painter = ui.painter();
    painter.image(bg.texture.id(), rect, uv, Color32::WHITE);
    let a = (dim.clamp(0.0, 0.95) * 255.0) as u8;
    painter.rect_filled(rect, CornerRadius::ZERO, Color32::from_black_alpha(a));
}
