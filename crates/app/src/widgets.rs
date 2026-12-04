//! Custom widgets for the design system: painted icons, nav items, chips,
//! toggles, segmented controls, buttons, cards and toasts.

use crate::theme::{font, font_sb, Tokens};
use eframe::egui::{self, pos2, vec2, Align2, Color32, CornerRadius, Rect, Response, Sense, Stroke, StrokeKind, Ui};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    Ground,
    Naval,
    Air,
    Heli,
    Duel,
    Sam,
    Gear,
    Search,
    Undo,
    Share,
    Bookmark,
    Folder,
}

/// Line icons drawn in a unit square mapped onto `r`.
pub fn paint_icon(p: &egui::Painter, r: Rect, icon: Icon, c: Color32) {
    let s = Stroke::new((r.width() / 14.0).clamp(1.2, 2.2), c);
    let at = |x: f32, y: f32| pos2(r.left() + x * r.width(), r.top() + y * r.height());
    let line = |pts: &[(f32, f32)]| {
        p.add(egui::Shape::line(pts.iter().map(|&(x, y)| at(x, y)).collect(), s));
    };
    let closed = |pts: &[(f32, f32)]| {
        p.add(egui::Shape::closed_line(pts.iter().map(|&(x, y)| at(x, y)).collect(), s));
    };
    let w = r.width();
    match icon {
        Icon::Ground => {
            p.rect_stroke(Rect::from_min_max(at(0.1, 0.56), at(0.9, 0.82)), CornerRadius::same((w * 0.12) as u8), s, StrokeKind::Middle);
            closed(&[(0.28, 0.56), (0.34, 0.36), (0.64, 0.36), (0.7, 0.56)]);
            line(&[(0.62, 0.45), (0.95, 0.4)]);
        }
        Icon::Naval => {
            closed(&[(0.06, 0.6), (0.94, 0.6), (0.8, 0.8), (0.2, 0.8)]);
            closed(&[(0.34, 0.6), (0.38, 0.42), (0.62, 0.42), (0.66, 0.6)]);
            line(&[(0.5, 0.42), (0.5, 0.2)]);
            line(&[(0.62, 0.5), (0.86, 0.46)]);
        }
        Icon::Air => {
            line(&[(0.5, 0.1), (0.5, 0.9)]);
            closed(&[(0.1, 0.56), (0.5, 0.36), (0.9, 0.56), (0.5, 0.5)]);
            line(&[(0.34, 0.86), (0.5, 0.78), (0.66, 0.86)]);
        }
        Icon::Heli => {
            p.circle_stroke(at(0.42, 0.58), w * 0.15, s);
            line(&[(0.57, 0.56), (0.92, 0.48)]);
            line(&[(0.92, 0.4), (0.92, 0.56)]);
            line(&[(0.08, 0.28), (0.78, 0.28)]);
            line(&[(0.42, 0.28), (0.42, 0.43)]);
            line(&[(0.24, 0.84), (0.62, 0.84)]);
        }
        Icon::Duel => {
            line(&[(0.18, 0.18), (0.82, 0.82)]);
            line(&[(0.82, 0.18), (0.18, 0.82)]);
            line(&[(0.62, 0.72), (0.72, 0.62)]);
            line(&[(0.28, 0.62), (0.38, 0.72)]);
        }
        Icon::Sam => {
            p.circle_stroke(at(0.5, 0.5), w * 0.34, s);
            p.circle_stroke(at(0.5, 0.5), w * 0.14, s);
            for (a, b) in [((0.5, 0.04), (0.5, 0.22)), ((0.5, 0.78), (0.5, 0.96)), ((0.04, 0.5), (0.22, 0.5)), ((0.78, 0.5), (0.96, 0.5))] {
                line(&[a, b]);
            }
        }
        Icon::Gear => {
            p.circle_stroke(at(0.5, 0.5), w * 0.16, s);
            p.circle_stroke(at(0.5, 0.5), w * 0.3, s);
            for i in 0..8 {
                let ang = i as f32 * std::f32::consts::TAU / 8.0;
                let (sn, cs) = ang.sin_cos();
                line(&[(0.5 + cs * 0.3, 0.5 + sn * 0.3), (0.5 + cs * 0.44, 0.5 + sn * 0.44)]);
            }
        }
        Icon::Search => {
            p.circle_stroke(at(0.42, 0.42), w * 0.26, s);
            line(&[(0.62, 0.62), (0.88, 0.88)]);
        }
        Icon::Undo => {
            let pts: Vec<(f32, f32)> = (0..=10)
                .map(|i| {
                    let a = std::f32::consts::PI * (1.0 - i as f32 / 10.0) - 0.3;
                    (0.52 + 0.32 * a.cos(), 0.56 - 0.32 * a.sin())
                })
                .collect();
            line(&pts);
            let (x, y) = pts[0];
            line(&[(x - 0.02, y - 0.2), (x, y), (x + 0.2, y - 0.04)]);
        }
        Icon::Share => {
            for (x, y) in [(0.24, 0.5), (0.76, 0.22), (0.76, 0.78)] {
                p.circle_stroke(at(x, y), w * 0.1, s);
            }
            line(&[(0.33, 0.45), (0.67, 0.27)]);
            line(&[(0.33, 0.55), (0.67, 0.73)]);
        }
        Icon::Bookmark => closed(&[(0.26, 0.12), (0.74, 0.12), (0.74, 0.88), (0.5, 0.68), (0.26, 0.88)]),
        Icon::Folder => closed(&[(0.08, 0.24), (0.4, 0.24), (0.48, 0.34), (0.92, 0.34), (0.92, 0.8), (0.08, 0.8)]),
    }
}

pub fn icon(ui: &mut Ui, icon_: Icon, size: f32, c: Color32) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    paint_icon(ui.painter(), r, icon_, c);
    resp
}

/// Left navigation entry.
pub fn nav_item(ui: &mut Ui, t: &Tokens, icon_: Icon, label: &str, selected: bool) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::click());
    let p = ui.painter();
    let hovered = resp.hovered();
    if selected {
        p.rect_filled(r, CornerRadius::same(10), t.accent.gamma_multiply(0.14));
        p.rect_filled(Rect::from_min_size(pos2(r.left(), r.top() + 10.0), vec2(3.0, r.height() - 20.0)), CornerRadius::same(2), t.accent);
    } else if hovered {
        p.rect_filled(r, CornerRadius::same(10), t.hover);
    }
    let c = if selected { t.accent } else if hovered { t.text } else { t.muted };
    paint_icon(p, Rect::from_center_size(pos2(r.left() + 26.0, r.center().y), vec2(20.0, 20.0)), icon_, c);
    p.text(pos2(r.left() + 48.0, r.center().y), Align2::LEFT_CENTER, label, if selected { font_sb(14.5) } else { font(14.5) }, if selected { t.text } else { c });
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Pill-shaped filter chip.
pub fn chip(ui: &mut Ui, t: &Tokens, text: &str, selected: bool) -> Response {
    let galley = ui.painter().layout_no_wrap(text.to_string(), font(13.0), t.text);
    let size = vec2(galley.size().x + 22.0, 28.0);
    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
    let (fill, fg) = if selected {
        (t.accent, t.on_accent)
    } else if resp.hovered() {
        (t.hover, t.text)
    } else {
        (t.raised, t.muted)
    };
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same(14), fill);
    p.text(r.center(), Align2::CENTER_CENTER, text, if selected { font_sb(13.0) } else { font(13.0) }, fg);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Small non-interactive label pill.
pub fn badge(ui: &mut Ui, text: &str, fg: Color32, bg: Color32) -> Response {
    let galley = ui.painter().layout_no_wrap(text.to_string(), font_sb(12.0), fg);
    let (r, resp) = ui.allocate_exact_size(vec2(galley.size().x + 14.0, 22.0), Sense::hover());
    ui.painter().rect_filled(r, CornerRadius::same(6), bg);
    ui.painter().galley(pos2(r.left() + 7.0, r.center().y - galley.size().y / 2.0), galley, fg);
    resp
}

/// iOS-style switch with a label on the right. Returns the switch response (changed() when flipped).
pub fn toggle(ui: &mut Ui, t: &Tokens, on: &mut bool, label: &str) -> Response {
    let galley = ui.painter().layout(label.to_string(), font(14.0), t.text, (ui.available_width() - 52.0).max(80.0));
    let h = galley.size().y.max(22.0);
    let (r, mut resp) = ui.allocate_exact_size(vec2(44.0 + 10.0 + galley.size().x, h), Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let k = ui.ctx().animate_bool_responsive(resp.id, *on);
    let track = Rect::from_min_size(pos2(r.left(), r.center().y - 11.0), vec2(40.0, 22.0));
    let p = ui.painter();
    let off_col = if resp.hovered() { t.hover } else { t.border };
    p.rect_filled(track, CornerRadius::same(11), lerp_color(off_col, t.accent, k));
    let knob_x = egui::lerp(track.left() + 11.0..=track.right() - 11.0, k);
    p.circle_filled(pos2(knob_x, track.center().y), 8.0, if *on { t.on_accent } else { t.text });
    p.galley(pos2(track.right() + 10.0, r.center().y - galley.size().y / 2.0), galley, t.text);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn lerp_color(a: Color32, b: Color32, k: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * k).round() as u8;
    Color32::from_rgba_unmultiplied(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()), l(a.a(), b.a()))
}

/// Segmented control; returns true when the value changed.
pub fn segmented<T: PartialEq + Copy>(ui: &mut Ui, t: &Tokens, value: &mut T, options: &[(T, String)]) -> bool {
    let pad = 4.0;
    let widths: Vec<f32> = options.iter().map(|(_, l)| ui.painter().layout_no_wrap(l.clone(), font_sb(13.0), t.text).size().x + 26.0).collect();
    let total = widths.iter().sum::<f32>() + pad * 2.0;
    let (r, _) = ui.allocate_exact_size(vec2(total, 34.0), Sense::hover());
    ui.painter().rect_filled(r, CornerRadius::same(10), t.raised);
    let mut x = r.left() + pad;
    let mut changed = false;
    for ((v, label), w) in options.iter().zip(widths) {
        let cell = Rect::from_min_size(pos2(x, r.top() + pad), vec2(w, r.height() - pad * 2.0));
        let resp = ui.interact(cell, ui.scope_id().with(("seg", label)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        let sel = *value == *v;
        if resp.clicked() && !sel {
            *value = *v;
            changed = true;
        }
        let p = ui.painter();
        if sel {
            p.rect_filled(cell, CornerRadius::same(7), t.accent);
        } else if resp.hovered() {
            p.rect_filled(cell, CornerRadius::same(7), t.hover);
        }
        p.text(cell.center(), Align2::CENTER_CENTER, label, font_sb(13.0), if sel { t.on_accent } else { t.muted });
        x += w;
    }
    changed
}

pub fn primary_button(ui: &mut Ui, t: &Tokens, text: &str, enabled: bool, size: egui::Vec2) -> Response {
    let (r, resp) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    let fill = if !enabled {
        t.raised
    } else if resp.is_pointer_button_down_on() {
        t.accent.gamma_multiply(0.85)
    } else if resp.hovered() {
        lerp_color(t.accent, Color32::WHITE, 0.12)
    } else {
        t.accent
    };
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same(10), fill);
    p.text(r.center(), Align2::CENTER_CENTER, text, font_sb(15.0), if enabled { t.on_accent } else { t.faint });
    if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

/// Secondary button: raised fill, optional icon.
pub fn ghost_button(ui: &mut Ui, t: &Tokens, icon_: Option<Icon>, text: &str) -> Response {
    let galley = ui.painter().layout_no_wrap(text.to_string(), font(14.0), t.text);
    let icon_w = if icon_.is_some() { 24.0 } else { 0.0 };
    let (r, resp) = ui.allocate_exact_size(vec2(galley.size().x + icon_w + 24.0, 38.0), Sense::click());
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same(10), if resp.hovered() { t.hover } else { t.raised });
    let mut x = r.left() + 12.0;
    if let Some(i) = icon_ {
        paint_icon(p, Rect::from_center_size(pos2(x + 8.0, r.center().y), vec2(16.0, 16.0)), i, t.text);
        x += icon_w;
    }
    p.galley(pos2(x, r.center().y - galley.size().y / 2.0), galley, t.text);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Round icon-only button.
pub fn icon_button(ui: &mut Ui, t: &Tokens, icon_: Icon, hint: &str) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(r, CornerRadius::same(9), t.hover);
    }
    paint_icon(ui.painter(), r.shrink(8.0), icon_, if resp.hovered() { t.text } else { t.muted });
    resp.on_hover_text(hint).on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Card container with a title.
pub fn section<R>(ui: &mut Ui, t: &Tokens, title: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(t.surface)
        .corner_radius(CornerRadius::same(14))
        .inner_margin(egui::Margin::same(18))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(egui::RichText::new(title).font(font_sb(15.0)).color(t.text));
            ui.add_space(6.0);
            add(ui)
        })
        .inner
}

/// A labelled row inside a section: muted label column, control on the right.
pub fn row<R>(ui: &mut Ui, t: &Tokens, label: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(210.0, 30.0), Sense::hover());
        let galley = ui.painter().layout(label.to_string(), font(13.5), t.muted, 204.0);
        ui.painter().galley(pos2(r.left(), r.center().y - galley.size().y / 2.0), galley, t.muted);
        add(ui)
    })
    .inner
}

/// Vehicle list card: picture, name, meta line, BR on the right.
#[allow(clippy::too_many_arguments)]
pub fn vehicle_card(ui: &mut Ui, t: &Tokens, tex: Option<&egui::TextureHandle>, fallback: Icon, name: &str, meta: &str, right: &str, selected: bool, height: f32) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    if !ui.is_rect_visible(r) {
        return resp;
    }
    let p = ui.painter();
    let fill = if selected {
        lerp_color(t.surface, t.accent, 0.1)
    } else if resp.hovered() {
        t.raised
    } else {
        t.surface
    };
    p.rect_filled(r, CornerRadius::same(12), fill);
    if selected {
        p.rect_stroke(r, CornerRadius::same(12), Stroke::new(1.5, t.accent), StrokeKind::Inside);
    }
    let img_h = height - 16.0;
    let img = Rect::from_min_size(pos2(r.left() + 8.0, r.top() + 8.0), vec2(img_h * 2.0, img_h));
    p.rect_filled(img, CornerRadius::same(8), if t.dark { Color32::from_black_alpha(90) } else { t.raised });
    match tex {
        Some(tex) => {
            let ts = tex.resolution_vec2();
            let k = (img.width() / ts.x).min(img.height() / ts.y);
            let shown = Rect::from_center_size(img.center(), ts * k);
            egui::Image::new(egui::load::SizedTexture::new(tex.id(), ts)).paint_at(ui, shown);
        }
        None => paint_icon(p, Rect::from_center_size(img.center(), vec2(img_h * 0.6, img_h * 0.6)), fallback, t.faint),
    }
    let tx = img.right() + 12.0;
    let right_galley = p.layout_no_wrap(right.to_string(), font_sb(13.0), if selected { t.accent } else { t.text });
    let right_x = r.right() - 12.0 - right_galley.size().x;
    let max_w = (right_x - tx - 8.0).max(40.0);
    let name_g = p.layout(name.to_string(), font_sb(14.5), t.text, max_w);
    let meta_g = p.layout_no_wrap(meta.to_string(), font(12.5), t.muted);
    let block_h = name_g.rows.first().map(|r| r.height()).unwrap_or(16.0) + 4.0 + meta_g.size().y;
    let y0 = r.center().y - block_h / 2.0;
    let first_row = name_g.rows.first().map(|row| row.height()).unwrap_or(16.0);
    let name_clip = Rect::from_min_size(pos2(tx, y0), vec2(max_w, first_row));
    p.with_clip_rect(name_clip).galley(pos2(tx, y0), name_g, t.text);
    p.with_clip_rect(Rect::from_min_size(pos2(tx, y0 + first_row + 4.0), vec2(max_w, meta_g.size().y))).galley(pos2(tx, y0 + first_row + 4.0), meta_g, t.muted);
    p.galley(pos2(right_x, r.center().y - right_galley.size().y / 2.0), right_galley, t.text);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

#[derive(Clone, Copy, PartialEq)]
pub enum ToastKind {
    Ok,
    Info,
    Warn,
    Err,
}

pub struct Toast {
    pub kind: ToastKind,
    pub text: String,
    pub born: f64,
}

/// Stack of messages at the bottom right; errors stay until clicked, others fade after 7 s.
pub fn toasts(ctx: &egui::Context, t: &Tokens, list: &mut Vec<Toast>, bottom_offset: f32) {
    let now = ctx.input(|i| i.time);
    list.retain(|m| m.kind == ToastKind::Err || now - m.born < 7.0);
    if list.is_empty() {
        return;
    }
    ctx.request_repaint_after(std::time::Duration::from_millis(250));
    let mut remove = None;
    egui::Area::new(egui::Id::unique("toasts"))
        .anchor(Align2::RIGHT_BOTTOM, vec2(-18.0, -bottom_offset))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            ui.set_max_width(380.0);
            for (i, m) in list.iter().enumerate().rev().take(5) {
                let c = match m.kind {
                    ToastKind::Ok => t.good,
                    ToastKind::Info => t.accent,
                    ToastKind::Warn => t.warn,
                    ToastKind::Err => t.bad,
                };
                let resp = egui::Frame::new()
                    .fill(t.surface)
                    .stroke(Stroke::new(1.0, t.border))
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(egui::Margin::symmetric(14, 10))
                    .shadow(egui::epaint::Shadow { offset: [0, 6], blur: 18, spread: 0, color: Color32::from_black_alpha(110) })
                    .show(ui, |ui| {
                        ui.set_width(352.0);
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
                            ui.painter().circle_filled(r.center(), 4.0, c);
                            ui.add(egui::Label::new(egui::RichText::new(&m.text).font(font(13.5)).color(t.text)).wrap());
                        });
                    })
                    .response
                    .interact(Sense::click());
                if resp.clicked() {
                    remove = Some(i);
                }
                ui.add_space(6.0);
            }
        });
    if let Some(i) = remove {
        list.remove(i);
    }
}

/// Simple stroked placeholder icon centred in a rect (used when no picture exists).
pub fn placeholder(p: &egui::Painter, r: Rect, icon_: Icon, t: &Tokens) {
    p.rect_filled(r, CornerRadius::same(12), if t.dark { Color32::from_black_alpha(90) } else { t.raised });
    let s = r.height().min(r.width()) * 0.4;
    paint_icon(p, Rect::from_center_size(r.center(), vec2(s, s)), icon_, t.faint);
}
