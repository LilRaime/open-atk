/*
 * Shared UI kit: soft cards, pill buttons, segmented controls, chips, steppers and vector glyphs.
 * All widgets are painted with pure geometry so they never depend on system font glyphs.
 */

#![allow(dead_code)]

use crate::theme::{
    font_semibold, COLOR_ACCENT, COLOR_ACCENT_TILE_ACTIVE, COLOR_BORDER, COLOR_CARD_BG,
    COLOR_DANGER, COLOR_DANGER_BORDER, COLOR_INPUT_BG, COLOR_ON_ACCENT, COLOR_ROW_BG,
    COLOR_TEXT_DIM, COLOR_TEXT_MUTED, COLOR_TEXT_PRIMARY,
};
use eframe::egui::{
    self, Align, Align2, Color32, CursorIcon, FontId, Layout, Margin, Pos2, Rect, Response, RichText,
    Rounding, Sense, Shape, Stroke, Ui, Vec2,
};

/* Vector glyphs available to buttons and icon buttons */
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Glyph {
    ChevronUp,
    ChevronDown,
    Trash,
    Plus,
    Minus,
    Dot,
    Close,
    Check,
    Info,
}

pub fn draw_glyph(painter: &egui::Painter, rect: Rect, glyph: Glyph, color: Color32) {
    let c = rect.center();
    let u = rect.width().min(rect.height()) / 20.0;
    let stroke = Stroke::new(1.6_f32, color);

    match glyph {
        Glyph::ChevronUp => {
            painter.line_segment([Pos2::new(c.x - 4.5 * u, c.y + 2.0 * u), Pos2::new(c.x, c.y - 2.5 * u)], stroke);
            painter.line_segment([Pos2::new(c.x, c.y - 2.5 * u), Pos2::new(c.x + 4.5 * u, c.y + 2.0 * u)], stroke);
        }
        Glyph::ChevronDown => {
            painter.line_segment([Pos2::new(c.x - 4.5 * u, c.y - 2.0 * u), Pos2::new(c.x, c.y + 2.5 * u)], stroke);
            painter.line_segment([Pos2::new(c.x, c.y + 2.5 * u), Pos2::new(c.x + 4.5 * u, c.y - 2.0 * u)], stroke);
        }
        Glyph::Plus => {
            painter.line_segment([Pos2::new(c.x - 5.0 * u, c.y), Pos2::new(c.x + 5.0 * u, c.y)], stroke);
            painter.line_segment([Pos2::new(c.x, c.y - 5.0 * u), Pos2::new(c.x, c.y + 5.0 * u)], stroke);
        }
        Glyph::Minus => {
            painter.line_segment([Pos2::new(c.x - 5.0 * u, c.y), Pos2::new(c.x + 5.0 * u, c.y)], stroke);
        }
        Glyph::Dot => {
            painter.circle_filled(c, 4.0 * u, color);
        }
        Glyph::Close => {
            painter.line_segment([Pos2::new(c.x - 4.0 * u, c.y - 4.0 * u), Pos2::new(c.x + 4.0 * u, c.y + 4.0 * u)], stroke);
            painter.line_segment([Pos2::new(c.x + 4.0 * u, c.y - 4.0 * u), Pos2::new(c.x - 4.0 * u, c.y + 4.0 * u)], stroke);
        }
        Glyph::Check => {
            let s = Stroke::new(1.8_f32, color);
            painter.line_segment([Pos2::new(c.x - 5.0 * u, c.y + 0.5 * u), Pos2::new(c.x - 1.5 * u, c.y + 4.0 * u)], s);
            painter.line_segment([Pos2::new(c.x - 1.5 * u, c.y + 4.0 * u), Pos2::new(c.x + 5.5 * u, c.y - 3.5 * u)], s);
        }
        Glyph::Info => {
            painter.circle_stroke(c, 7.5 * u, Stroke::new(1.3_f32, color));
            painter.circle_filled(Pos2::new(c.x, c.y - 3.0 * u), 1.1 * u, color);
            painter.line_segment(
                [Pos2::new(c.x, c.y - 0.5 * u), Pos2::new(c.x, c.y + 4.0 * u)],
                Stroke::new(1.4_f32, color),
            );
        }
        Glyph::Trash => {
            let s = Stroke::new(1.4_f32, color);
            /* Lid and handle */
            painter.line_segment([Pos2::new(c.x - 6.0 * u, c.y - 4.0 * u), Pos2::new(c.x + 6.0 * u, c.y - 4.0 * u)], s);
            painter.line_segment([Pos2::new(c.x - 2.0 * u, c.y - 6.0 * u), Pos2::new(c.x + 2.0 * u, c.y - 6.0 * u)], s);
            /* Body */
            let body = Rect::from_min_max(
                Pos2::new(c.x - 4.5 * u, c.y - 3.5 * u),
                Pos2::new(c.x + 4.5 * u, c.y + 6.0 * u),
            );
            painter.rect_stroke(body, Rounding::same(1.5), s);
            /* Ribs */
            painter.line_segment([Pos2::new(c.x - 1.5 * u, c.y - 1.0 * u), Pos2::new(c.x - 1.5 * u, c.y + 3.5 * u)], s);
            painter.line_segment([Pos2::new(c.x + 1.5 * u, c.y - 1.0 * u), Pos2::new(c.x + 1.5 * u, c.y + 3.5 * u)], s);
        }
    }
}

/* Borderless glyph button (chevrons, trash) that tints on hover */
pub fn icon_button(ui: &mut Ui, glyph: Glyph, size: f32, color: Color32, hover: Color32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let tint = if resp.hovered() { hover } else { color };
    draw_glyph(ui.painter(), rect, glyph, tint);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

/* Square bordered glyph button used by steppers */
pub fn square_button(ui: &mut Ui, glyph: Glyph, size: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let fill = if resp.is_pointer_button_down_on() {
        Color32::from_rgb(58, 58, 70)
    } else if resp.hovered() {
        Color32::from_rgb(46, 46, 56)
    } else {
        COLOR_ROW_BG
    };
    ui.painter().rect(rect, Rounding::same(8.0), fill, Stroke::new(1.0_f32, COLOR_BORDER));
    draw_glyph(ui.painter(), rect, glyph, Color32::from_gray(205));
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ButtonKind {
    /* Solid monochrome accent call-to-action */
    Primary,
    /* Neutral outlined button */
    Ghost,
    /* Crisp accent outline on active tile fill */
    Accent,
    /* Muted red outlined destructive action */
    Danger,
}

pub fn button_ex(
    ui: &mut Ui,
    text: &str,
    kind: ButtonKind,
    enabled: bool,
    width: Option<f32>,
    glyph: Option<Glyph>,
) -> Response {
    let font = if kind == ButtonKind::Primary {
        font_semibold(13.5)
    } else {
        FontId::proportional(13.5)
    };
    let text_w = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font.clone(), Color32::WHITE)
        .size()
        .x;
    let glyph_w = if glyph.is_some() { 20.0_f32 } else { 0.0_f32 };
    let w = width.unwrap_or(text_w + glyph_w + 32.0);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 34.0), sense);

    let hovered = enabled && resp.hovered();
    let pressed = enabled && resp.is_pointer_button_down_on();

    let (fill, stroke, fg) = if !enabled {
        (Color32::from_rgb(28, 31, 38), Stroke::new(1.0_f32, COLOR_BORDER), Color32::from_gray(105))
    } else {
        match kind {
            ButtonKind::Primary => {
                let f = if pressed {
                    Color32::from_rgb(205, 207, 212)
                } else if hovered {
                    Color32::from_rgb(245, 246, 248)
                } else {
                    COLOR_ACCENT
                };
                (f, Stroke::NONE, COLOR_ON_ACCENT)
            }
            ButtonKind::Ghost => {
                let f = if pressed {
                    Color32::from_rgb(52, 58, 70)
                } else if hovered {
                    Color32::from_rgb(42, 47, 57)
                } else {
                    COLOR_ROW_BG
                };
                (f, Stroke::new(1.0_f32, COLOR_BORDER), COLOR_TEXT_PRIMARY)
            }
            ButtonKind::Accent => {
                let f = if hovered { Color32::from_rgb(54, 59, 66) } else { COLOR_ACCENT_TILE_ACTIVE };
                (f, Stroke::new(1.2_f32, COLOR_ACCENT), COLOR_TEXT_PRIMARY)
            }
            ButtonKind::Danger => {
                let f = if hovered { Color32::from_rgb(38, 24, 28) } else { COLOR_CARD_BG };
                (f, Stroke::new(1.0_f32, COLOR_DANGER_BORDER), COLOR_DANGER)
            }
        }
    };

    ui.painter().rect(rect, Rounding::same(9.0), fill, stroke);

    let content_w = glyph_w + text_w;
    let start_x = rect.center().x - content_w / 2.0;
    if let Some(g) = glyph {
        let g_rect = Rect::from_center_size(Pos2::new(start_x + 7.0, rect.center().y), Vec2::splat(16.0));
        draw_glyph(ui.painter(), g_rect, g, fg);
    }
    ui.painter().text(
        Pos2::new(start_x + glyph_w, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        font,
        fg,
    );

    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

pub fn button(ui: &mut Ui, text: &str, kind: ButtonKind) -> Response {
    button_ex(ui, text, kind, true, None, None)
}

/* Closed rounded-rectangle polyline used to draw dashed borders */
fn rounded_rect_path(rect: Rect, r: f32) -> Vec<Pos2> {
    let mut pts = Vec::new();
    let corners = [
        (Pos2::new(rect.right() - r, rect.top() + r), -90.0_f32),
        (Pos2::new(rect.right() - r, rect.bottom() - r), 0.0_f32),
        (Pos2::new(rect.left() + r, rect.bottom() - r), 90.0_f32),
        (Pos2::new(rect.left() + r, rect.top() + r), 180.0_f32),
    ];
    for (center, start) in corners {
        for i in 0..=4 {
            let a = (start + i as f32 * 22.5).to_radians();
            pts.push(Pos2::new(center.x + r * a.cos(), center.y + r * a.sin()));
        }
    }
    let first = pts[0];
    pts.push(first);
    pts
}

/* Compact pill chip. `dashed` renders the "add something" outline style */
pub fn chip(ui: &mut Ui, text: &str, selected: bool, dashed: bool) -> Response {
    let font = FontId::proportional(13.0);
    let text_w = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font.clone(), Color32::WHITE)
        .size()
        .x;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(text_w + 26.0, 30.0), Sense::click());
    let hovered = resp.hovered();
    let rounding = 8.0_f32;

    if selected {
        ui.painter().rect_filled(rect, Rounding::same(rounding), COLOR_ACCENT);
    } else if dashed {
        let color = if hovered { COLOR_ACCENT } else { Color32::from_rgb(76, 82, 96) };
        let path = rounded_rect_path(rect.shrink(0.5), rounding);
        ui.painter().extend(Shape::dashed_line(&path, Stroke::new(1.0_f32, color), 4.0, 3.0));
    } else {
        let fill = if hovered { Color32::from_rgb(42, 47, 57) } else { COLOR_ROW_BG };
        ui.painter().rect(rect, Rounding::same(rounding), fill, Stroke::new(1.0_f32, COLOR_BORDER));
    }

    let fg = if selected {
        COLOR_ON_ACCENT
    } else if dashed {
        if hovered { COLOR_TEXT_PRIMARY } else { COLOR_TEXT_MUTED }
    } else {
        COLOR_TEXT_PRIMARY
    };
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, font, fg);

    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

/* Segmented pill control. Returns true when the selection changed */
pub fn segmented<T: Copy + PartialEq>(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    options: &[(T, &str)],
    value: &mut T,
) -> bool {
    let font = FontId::proportional(13.0);
    let pad = 3.0_f32;
    let seg_h = 32.0_f32;
    let widths: Vec<f32> = options
        .iter()
        .map(|(_, t)| {
            ui.painter()
                .layout_no_wrap((*t).to_owned(), font.clone(), Color32::WHITE)
                .size()
                .x
                + 28.0
        })
        .collect();
    let total = widths.iter().sum::<f32>() + pad * 2.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(total, seg_h + pad * 2.0), Sense::hover());
    ui.painter()
        .rect(rect, Rounding::same(11.0), COLOR_INPUT_BG, Stroke::new(1.0_f32, COLOR_BORDER));

    let base_id = ui.make_persistent_id(id_salt);
    let mut x = rect.left() + pad;
    let mut changed = false;
    for (i, (val, text)) in options.iter().enumerate() {
        let seg = Rect::from_min_size(Pos2::new(x, rect.top() + pad), Vec2::new(widths[i], seg_h));
        let resp = ui.interact(seg, base_id.with(i), Sense::click());
        let selected = *value == *val;

        if selected {
            ui.painter().rect_filled(seg, Rounding::same(8.0), COLOR_ACCENT);
        } else if resp.hovered() {
            ui.painter().rect_filled(seg, Rounding::same(8.0), COLOR_ROW_BG);
        }
        let fg = if selected {
            COLOR_ON_ACCENT
        } else if resp.hovered() {
            COLOR_TEXT_PRIMARY
        } else {
            COLOR_TEXT_MUTED
        };
        ui.painter().text(seg.center(), Align2::CENTER_CENTER, *text, font.clone(), fg);

        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if resp.clicked() && !selected {
            *value = *val;
            changed = true;
        }
        x += widths[i];
    }
    changed
}

/* Surface card with full-width fill */
pub fn card<R>(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
    card_with(ui, COLOR_CARD_BG, Stroke::new(1.0_f32, COLOR_BORDER), 18.0, add_contents)
}

pub fn card_with<R>(
    ui: &mut Ui,
    fill: Color32,
    stroke: Stroke,
    margin: f32,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    let inner_w = (ui.available_width() - margin * 2.0 - stroke.width * 2.0).max(120.0);
    egui::Frame::none()
        .fill(fill)
        .stroke(stroke)
        .rounding(Rounding::same(14.0))
        .inner_margin(Margin::same(margin))
        .show(ui, |ui| {
            ui.set_width(inner_w);
            add_contents(ui)
        })
        .inner
}

/* Page title row with muted subtitle and right-aligned actions */
pub fn page_header(ui: &mut Ui, title: &str, subtitle: &str, right: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            ui.label(RichText::new(title).font(font_semibold(24.0)).color(COLOR_TEXT_PRIMARY));
            ui.label(RichText::new(subtitle).size(13.0).color(COLOR_TEXT_MUTED));
        });
        ui.with_layout(Layout::right_to_left(Align::Center), right);
    });
    ui.add_space(16.0);
}

/* Small uppercase caption above a control group */
pub fn section_label(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(text.to_uppercase())
            .font(font_semibold(11.0))
            .color(COLOR_TEXT_DIM),
    );
}

/* Rounded text field with a visible border */
pub fn text_input(ui: &mut Ui, text: &mut String, hint: &str, width: f32) -> Response {
    let mut response = None;
    ui.scope(|ui| {
        let visuals = ui.visuals_mut();
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, COLOR_BORDER);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(76, 82, 96));
        visuals.widgets.inactive.rounding = Rounding::same(9.0);
        visuals.widgets.hovered.rounding = Rounding::same(9.0);
        visuals.selection.stroke = Stroke::new(1.0_f32, COLOR_ACCENT);
        let edit = egui::TextEdit::singleline(text)
            .hint_text(RichText::new(hint).color(COLOR_TEXT_DIM))
            .desired_width((width - 24.0).max(40.0))
            .margin(Margin::symmetric(12.0, 9.0))
            .font(FontId::proportional(14.0));
        response = Some(ui.add(edit));
    });
    response.expect("text input response")
}

/* Style scope used by numeric boxes so they look like dark input fields */
pub fn with_input_style<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.scope(|ui| {
        let visuals = ui.visuals_mut();
        for w in [
            &mut visuals.widgets.inactive,
            &mut visuals.widgets.hovered,
            &mut visuals.widgets.active,
        ] {
            w.bg_fill = COLOR_INPUT_BG;
            w.weak_bg_fill = COLOR_INPUT_BG;
            w.bg_stroke = Stroke::new(1.0_f32, COLOR_BORDER);
            w.rounding = Rounding::same(9.0);
        }
        visuals.selection.stroke = Stroke::new(1.0_f32, COLOR_ACCENT);
        add(ui)
    })
    .inner
}

/* Compact numeric box (drag or type) */
pub fn value_box(ui: &mut Ui, value: &mut u32, min: u32, max: u32, width: f32) -> bool {
    with_input_style(ui, |ui| {
        ui.add_sized(
            Vec2::new(width, 32.0),
            egui::DragValue::new(value).range(min..=max).speed(0.2),
        )
        .changed()
    })
}

/* "- [ 800 ] +" stepper. Returns (changed, finished). `finished` marks commit moments for hardware writes */
pub fn stepper(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    value: &mut u32,
    min: u32,
    max: u32,
    step: u32,
) -> (bool, bool) {
    let mut changed = false;
    let mut finished = false;

    ui.push_id(id_salt, |ui| {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);

        if square_button(ui, Glyph::Minus, 32.0).clicked() {
            *value = value.saturating_sub(step).max(min);
            changed = true;
            finished = true;
        }

        with_input_style(ui, |ui| {
            let resp = ui.add_sized(
                Vec2::new(76.0, 32.0),
                egui::DragValue::new(value).range(min..=max).speed(10.0),
            );
            if resp.changed() {
                changed = true;
            }
            if resp.lost_focus() || resp.drag_stopped() {
                finished = true;
            }
        });

        if square_button(ui, Glyph::Plus, 32.0).clicked() {
            *value = (*value + step).min(max);
            changed = true;
            finished = true;
        }
    });

    /* Snap to the hardware granularity once the edit is committed */
    if finished && step > 1 {
        let snapped = ((*value + step / 2) / step * step).clamp(min, max);
        if snapped != *value {
            *value = snapped;
            changed = true;
        }
    }

    (changed, finished)
}

/* Compact on/off switch with slate "off" track and crisp monochrome "on" state. Returns true when toggled */
pub fn toggle(ui: &mut Ui, id_salt: impl std::hash::Hash, on: &mut bool) -> bool {
    let id = ui.make_persistent_id(id_salt);
    let (rect, mut response) = ui.allocate_exact_size(Vec2::new(40.0, 22.0), Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    if ui.is_rect_visible(rect) {
        let how_on = ui.ctx().animate_bool_responsive(id, *on);
        let off_bg = COLOR_ROW_BG;
        let bg = Color32::from_rgb(
            egui::lerp(off_bg.r() as f32..=COLOR_ACCENT.r() as f32, how_on) as u8,
            egui::lerp(off_bg.g() as f32..=COLOR_ACCENT.g() as f32, how_on) as u8,
            egui::lerp(off_bg.b() as f32..=COLOR_ACCENT.b() as f32, how_on) as u8,
        );
        ui.painter().rect(rect, Rounding::same(11.0), bg, Stroke::new(1.0_f32, COLOR_BORDER));
        let knob_x = egui::lerp((rect.left() + 11.0)..=(rect.right() - 11.0), how_on);
        let knob = if *on {
            COLOR_ON_ACCENT
        } else {
            Color32::from_rgb(138, 146, 160)
        };
        ui.painter().circle_filled(Pos2::new(knob_x, rect.center().y), 7.5, knob);
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    response.changed()
}

/* Tinted text badge with explicit background and foreground colors */
pub fn badge_tinted(painter: &egui::Painter, rect: Rect, text: &str, bg: Color32, fg: Color32) {
    painter.rect_filled(rect, Rounding::same(6.0), bg);
    painter.text(rect.center(), Align2::CENTER_CENTER, text, font_semibold(10.5), fg);
}

/* Tinted text badge with a fixed width (used for macro step kinds) */
pub fn badge_fixed(painter: &egui::Painter, rect: Rect, text: &str, fg: Color32) {
    let bg = Color32::from_rgba_unmultiplied(fg.r(), fg.g(), fg.b(), 40);
    badge_tinted(painter, rect, text, bg, fg);
}

/* Slim horizontal u32 slider with 4px track and solid white/accent circular thumb */
pub fn slim_slider_u32(ui: &mut Ui, width: f32, value: &mut u32, min: u32, max: u32) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 24.0), Sense::click_and_drag());
    let pad = 8.0_f32;
    let x0 = rect.left() + pad;
    let x1 = (rect.right() - pad).max(x0 + 1.0);
    let cy = rect.center().y;
    let span = (max - min).max(1) as f32;

    let mut changed = false;
    if resp.dragged() || resp.is_pointer_button_down_on() || resp.clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let t = ((pos.x - x0) / (x1 - x0)).clamp(0.0, 1.0);
            let new_val = (min as f32 + t * span).round() as u32;
            let new_val = new_val.clamp(min, max);
            if new_val != *value {
                *value = new_val;
                changed = true;
            }
        }
    }
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    let t = ((*value).clamp(min, max) - min) as f32 / span;
    let knob_x = x0 + (x1 - x0) * t;
    let painter = ui.painter();

    painter.rect_filled(
        Rect::from_min_max(Pos2::new(x0, cy - 2.0), Pos2::new(x1, cy + 2.0)),
        Rounding::same(2.0),
        COLOR_BORDER,
    );
    painter.rect_filled(
        Rect::from_min_max(Pos2::new(x0, cy - 2.0), Pos2::new(knob_x, cy + 2.0)),
        Rounding::same(2.0),
        COLOR_ACCENT,
    );

    let center = Pos2::new(knob_x, cy);
    painter.circle_filled(center, 7.0, COLOR_ACCENT);
    painter.circle_stroke(center, 7.5, Stroke::new(1.0_f32, Color32::from_black_alpha(120)));

    changed
}

/* Parameter option pill matching the grey selection style (active slate fill + crisp border) */
pub fn option_pill(ui: &mut Ui, text: &str, selected: bool) -> Response {
    let font = FontId::proportional(12.5);
    let text_w = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font.clone(), Color32::WHITE)
        .size()
        .x;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(text_w + 26.0, 30.0), Sense::click());
    let hovered = resp.hovered();

    let (fill, stroke, fg) = if selected {
        (
            Color32::from_rgb(52, 57, 68),
            Stroke::new(1.0_f32, Color32::from_rgb(138, 147, 163)),
            COLOR_TEXT_PRIMARY,
        )
    } else {
        let bg = if hovered {
            Color32::from_rgb(40, 45, 55)
        } else {
            COLOR_ROW_BG
        };
        (bg, Stroke::new(1.0_f32, COLOR_BORDER), Color32::from_rgb(201, 205, 212))
    };

    ui.painter().rect(rect, Rounding::same(8.0), fill, stroke);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, font, fg);

    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

/* Subtle 1px horizontal divider line spanning the given width */
pub fn hairline_divider(ui: &mut Ui, width: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width.max(1.0), 1.0), Sense::hover());
    ui.painter().line_segment(
        [Pos2::new(rect.left(), rect.center().y), Pos2::new(rect.right(), rect.center().y)],
        Stroke::new(1.0_f32, COLOR_BORDER),
    );
}

/* Headless layout harness shared by the view tests */
#[cfg(test)]
pub mod test_support {
    use eframe::egui::{self, Frame, Margin, Pos2, Rect, Ui, Vec2};

    /* Renders a view the same way the app shell does (sidebar + padded scroll canvas) and returns how far
     * (in points) its content exceeds the available width. A value <= 0 means everything fits. */
    pub fn content_overflow(width: f32, height: f32, mut view: impl FnMut(&mut Ui)) -> f32 {
        let ctx = egui::Context::default();
        crate::theme::setup_custom_theme(&ctx);
        let mut overflow = f32::MIN;

        /* Two frames so width-dependent state settles */
        for _ in 0..2 {
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(width, height))),
                ..Default::default()
            };
            let _ = ctx.run(raw, |ctx| {
                egui::SidePanel::left("test_sidebar").exact_width(250.0).show(ctx, |_| {});
                egui::CentralPanel::default()
                    .frame(Frame::none().inner_margin(Margin { left: 24.0, right: 4.0, top: 24.0, bottom: 0.0 }))
                    .show(ctx, |ui| {
                        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                            Frame::none()
                                .inner_margin(Margin { left: 0.0, right: 20.0, top: 0.0, bottom: 12.0 })
                                .show(ui, |ui| {
                                    let limit = ui.max_rect().right();
                                    view(ui);
                                    overflow = ui.min_rect().right() - limit;
                                });
                        });
                    });
            });
        }
        overflow
    }
}
