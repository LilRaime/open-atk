/*
 * DPI Settings View
 * - Row of stage cards (the active stage is highlighted with a crisp monochrome border and an ACTIVE badge)
 * - Editor panel for the active stage: stepper, log-scale slider with stage markers, quick presets
 * - Side column: independent X/Y switch, indicator color swatches (+ full picker), delete stage
 */

use crate::state::AtkControlApp;
use crate::theme::{
    font_semibold, COLOR_ACCENT, COLOR_ACCENT_TINT, COLOR_BORDER, COLOR_CARD_BG, COLOR_ON_ACCENT,
    COLOR_ROW_BG, COLOR_TEXT_MUTED, COLOR_TEXT_PRIMARY,
};
use crate::ui_kit::{
    button_ex, card, chip, page_header, stepper, toggle, ButtonKind, Glyph,
};
use crate::views::dpi_widgets::{
    color_swatch, dpi_slider, rainbow_swatch, render_floating_color_picker, SliderMarker,
};
use atk_protocol::DpiFamily;
use eframe::egui::{Align, Align2, Color32, CursorIcon, FontId, Layout, Pos2, Rect, RichText, Rounding, Sense, Stroke, Ui, Vec2};

const MAX_STAGES: u8 = 6;

/* Muted pastel palette matching the monochrome grey theme */
const STAGE_PALETTE: [(u8, u8, u8); 6] = [
    (157, 147, 201),
    (255, 255, 255),
    (111, 144, 196),
    (191, 147, 198),
    (156, 197, 154),
    (207, 133, 133),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Axis {
    Both,
    X,
    Y,
}

pub fn render_dpi_view(ui: &mut Ui, app: &mut AtkControlApp) {
    let can_add = app.mouse.stage_count < MAX_STAGES;
    let active_family = if app.preview.paw3950_ultra {
        DpiFamily::Ultra
    } else {
        app.mouse.dpi_family
    };
    let subtitle = if app.preview.paw3950_ultra && app.mouse.dpi_family == DpiFamily::Step50 {
        "Preview: PAW3950Ultra (10–42,000 DPI, step 10)."
    } else if active_family == DpiFamily::Ultra {
        "PAW3950Ultra (10–42,000 DPI, step 10), X/Y axes and colors."
    } else {
        "Sensitivity stages, independent X/Y axes and indicator colors."
    };
    let mut add_clicked = false;
    page_header(
        ui,
        "DPI Settings",
        subtitle,
        |ui| {
            if button_ex(ui, "Add DPI file", ButtonKind::Primary, can_add, None, Some(Glyph::Plus)).clicked() {
                add_clicked = true;
            }
        },
    );
    if add_clicked {
        app.apply_add_stage();
    }

    /* Stage cards: up to 4 per row, 3 per row when the mouse has 5-6 stages */
    let count = app.mouse.stage_count.max(1) as usize;
    let cols = if count <= 4 { count } else { 3 };
    let gap = 12.0_f32;
    let card_w = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).floor();
    let stages: Vec<u8> = (0..app.mouse.stage_count.max(1)).collect();

    for chunk in stages.chunks(cols) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(gap, 0.0);
            for &s in chunk {
                render_stage_card(ui, app, s, card_w);
            }
        });
        ui.add_space(gap);
    }

    /* Editor for the active stage */
    let active = app.mouse.active_stage.min(app.mouse.stage_count.saturating_sub(1));
    card(ui, |ui| {
        let inner_w = ui.available_width();
        let right_w = 246.0_f32;
        let col_gap = 36.0_f32;

        if inner_w >= 600.0 {
            let left_w = inner_w - right_w - col_gap;
            let row_resp = ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(col_gap, 0.0);
                let left_resp = ui.allocate_ui_with_layout(Vec2::new(left_w, 0.0), Layout::top_down(Align::LEFT), |ui| {
                    ui.set_width(left_w);
                    render_sensitivity_column(ui, app, active, left_w);
                });
                let right_resp = ui.allocate_ui_with_layout(Vec2::new(right_w, 0.0), Layout::top_down(Align::LEFT), |ui| {
                    ui.set_width(right_w);
                    render_options_column(ui, app, active, right_w);
                });
                (left_resp.response.rect, right_resp.response.rect)
            });
            let (l_rect, r_rect) = row_resp.inner;
            let top = l_rect.top().min(r_rect.top()) + 2.0;
            let bottom = l_rect.bottom().max(r_rect.bottom()) - 2.0;
            let div_x = l_rect.right() + col_gap * 0.5;
            ui.painter().line_segment(
                [Pos2::new(div_x, top), Pos2::new(div_x, bottom)],
                Stroke::new(1.0_f32, COLOR_BORDER),
            );
        } else {
            render_sensitivity_column(ui, app, active, inner_w);
            ui.add_space(18.0);
            render_options_column(ui, app, active, inner_w);
        }
    });

    ui.add_space(10.0);
    ui.label(
        RichText::new("Tip: the DPI Cycle button on the mouse switches between these stages.")
            .size(12.0)
            .color(COLOR_TEXT_MUTED),
    );
}

/* One selectable stage card: color dot, "Stage N", big DPI number and an ACTIVE badge */
fn render_stage_card(ui: &mut Ui, app: &mut AtkControlApp, s: u8, width: f32) {
    let is_active = s == app.mouse.active_stage;
    let (x, y) = app.mouse.stages_dpi.get(s as usize).copied().unwrap_or((800, 800));
    let (r, g, b) = app.mouse.stage_colors.get(s as usize).copied().unwrap_or((255, 255, 255));
    let independent = app.mouse.independent_xy.get(s as usize).copied().unwrap_or(false);

    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 86.0), Sense::click());
    let resp = if is_active {
        resp
    } else {
        resp.on_hover_text(format!("Click to activate Stage {}", s + 1))
    };
    let hovered = resp.hovered();

    let (fill, stroke) = if is_active {
        (COLOR_ACCENT_TINT, Stroke::new(1.5_f32, COLOR_ACCENT))
    } else if hovered {
        (COLOR_ROW_BG, Stroke::new(1.0_f32, Color32::from_rgb(68, 75, 90)))
    } else {
        (COLOR_CARD_BG, Stroke::new(1.0_f32, COLOR_BORDER))
    };
    let painter = ui.painter();
    painter.rect(rect, Rounding::same(14.0), fill, stroke);

    /* Header: color dot + stage title (number only when the card is too narrow for the ACTIVE badge) */
    painter.circle_filled(Pos2::new(rect.left() + 18.0, rect.top() + 21.0), 4.5, Color32::from_rgb(r, g, b));
    let title = if width >= 140.0 { format!("Stage {}", s + 1) } else { format!("{}", s + 1) };
    painter.text(
        Pos2::new(rect.left() + 30.0, rect.top() + 21.0),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(12.5),
        if is_active { COLOR_TEXT_PRIMARY } else { COLOR_TEXT_MUTED },
    );

    /* ACTIVE badge */
    if is_active {
        let badge = Rect::from_center_size(Pos2::new(rect.right() - 36.0, rect.top() + 21.0), Vec2::new(52.0, 18.0));
        painter.rect_filled(badge, Rounding::same(6.0), COLOR_ACCENT);
        painter.text(
            badge.center(),
            Align2::CENTER_CENTER,
            "ACTIVE",
            font_semibold(10.0),
            COLOR_ON_ACCENT,
        );
    }

    /* Big DPI value with small unit suffix */
    let big = x.to_string();
    let big_font = font_semibold(27.0);
    let big_w = painter
        .layout_no_wrap(big.clone(), big_font.clone(), COLOR_TEXT_PRIMARY)
        .size()
        .x;
    painter.text(
        Pos2::new(rect.left() + 16.0, rect.top() + 56.0),
        Align2::LEFT_CENTER,
        big,
        big_font,
        COLOR_TEXT_PRIMARY,
    );
    let suffix = if independent { format!("/ {} DPI", y) } else { "DPI".to_string() };
    painter.text(
        Pos2::new(rect.left() + 16.0 + big_w + 6.0, rect.top() + 61.0),
        Align2::LEFT_CENTER,
        suffix,
        FontId::proportional(12.0),
        COLOR_TEXT_MUTED,
    );

    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if resp.clicked() && !is_active {
        app.apply_active_stage(s);
    }
}

/* Left column: sensitivity editor (one block, or two blocks when X/Y are independent) */
fn render_sensitivity_column(ui: &mut Ui, app: &mut AtkControlApp, s: u8, width: f32) {
    let independent = app.mouse.independent_xy.get(s as usize).copied().unwrap_or(false);
    if independent {
        render_axis_block(ui, app, s, Axis::X, &format!("Stage {} · X axis", s + 1), width);
        ui.add_space(18.0);
        render_axis_block(ui, app, s, Axis::Y, &format!("Stage {} · Y axis", s + 1), width);
    } else {
        render_axis_block(ui, app, s, Axis::Both, &format!("Stage {} sensitivity", s + 1), width);
    }
}

/* Title + stepper, slider with stage markers, and quick presets for one axis */
fn render_axis_block(ui: &mut Ui, app: &mut AtkControlApp, s: u8, axis: Axis, title: &str, width: f32) {
    let (cx, cy) = app.mouse.stages_dpi.get(s as usize).copied().unwrap_or((800, 800));
    let mut value = if axis == Axis::Y { cy } else { cx };
    let mut changed = false;
    let mut finished = false;

    /* Title row: label on the left, stepper pinned to the right */
    let active_family = if app.preview.paw3950_ultra {
        DpiFamily::Ultra
    } else {
        app.mouse.dpi_family
    };
    let prev_val = value;
    ui.horizontal(|ui| {
        ui.set_width(width);
        ui.label(RichText::new(title).font(font_semibold(15.5)).color(COLOR_TEXT_PRIMARY));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.allocate_ui_with_layout(Vec2::new(154.0, 32.0), Layout::left_to_right(Align::Center), |ui| {
                let step = active_family.step_for(value);
                let (c, f) = stepper(
                    ui,
                    ("dpi_stepper", s, axis as u8),
                    &mut value,
                    active_family.min_dpi(),
                    active_family.max_dpi(),
                    step,
                );
                changed |= c;
                finished |= f;
            });
        });
    });
    if (changed || finished) && !active_family.is_valid(value) {
        if active_family == DpiFamily::Ultra && (10001..10050).contains(&value) {
            value = if value > prev_val { 10050 } else { 10000 };
        } else if active_family == DpiFamily::Ultra && (30001..30100).contains(&value) {
            value = if value > prev_val { 30100 } else { 30000 };
        } else {
            value = active_family.snap(value);
        }
    }
    ui.add_space(10.0);

    /* Slider with a dot + label for every stage on the same axis */
    let markers: Vec<SliderMarker> = (0..app.mouse.stage_count as usize)
        .map(|i| {
            let (mx, my) = app.mouse.stages_dpi.get(i).copied().unwrap_or((800, 800));
            let (r, g, b) = app.mouse.stage_colors.get(i).copied().unwrap_or((255, 255, 255));
            SliderMarker {
                value: if axis == Axis::Y { my } else { mx },
                color: Color32::from_rgb(r, g, b),
                active: i == s as usize,
            }
        })
        .collect();
    let (slider_changed, slider_finished) = dpi_slider(ui, width, &mut value, active_family, &markers);
    changed |= slider_changed;
    finished |= slider_finished;

    /* Quick presets */
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(7.0, 0.0);
        ui.label(RichText::new("Presets").size(12.5).color(COLOR_TEXT_MUTED));
        for preset in [400_u32, 800, 1600, 3200] {
            if chip(ui, &preset.to_string(), value == preset, false).clicked() {
                value = preset;
                changed = true;
                finished = true;
            }
        }
    });

    if changed {
        if let Some(st) = app.mouse.stages_dpi.get_mut(s as usize) {
            match axis {
                Axis::Both => *st = (value, value),
                Axis::X => st.0 = value,
                Axis::Y => st.1 = value,
            }
        }
    }
    if finished {
        let (x, y) = app.mouse.stages_dpi.get(s as usize).copied().unwrap_or((value, value));
        app.apply_dpi(s, x, y);
    }
}

/* Right column: independent X/Y switch, indicator color, delete stage */
fn render_options_column(ui: &mut Ui, app: &mut AtkControlApp, s: u8, width: f32) {
    let (cx, _) = app.mouse.stages_dpi.get(s as usize).copied().unwrap_or((800, 800));
    let independent = app.mouse.independent_xy.get(s as usize).copied().unwrap_or(false);
    let (r, g, b) = app.mouse.stage_colors.get(s as usize).copied().unwrap_or((255, 255, 255));

    /* Separate X / Y */
    ui.horizontal(|ui| {
        ui.set_width(width);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(RichText::new("Separate X / Y").font(font_semibold(14.5)).color(COLOR_TEXT_PRIMARY));
            ui.label(RichText::new("Set each axis on its own").size(11.5).color(COLOR_TEXT_MUTED));
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let mut on = independent;
            if toggle(ui, ("dpi_independent", s), &mut on) {
                if let Some(flag) = app.mouse.independent_xy.get_mut(s as usize) {
                    *flag = on;
                }
                if !on {
                    app.apply_dpi(s, cx, cx);
                }
            }
        });
    });

    ui.add_space(18.0);

    /* Indicator color swatches */
    ui.label(RichText::new("Indicator color").font(font_semibold(14.5)).color(COLOR_TEXT_PRIMARY));
    ui.add_space(6.0);

    let is_preset = STAGE_PALETTE.contains(&(r, g, b));
    let picker_open = app.color_picker_open_stage == Some(s);
    let mut custom_rect = Rect::NOTHING;
    let mut opened_this_frame = false;

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(7.0, 0.0);
        for (pr, pg, pb) in STAGE_PALETTE {
            let selected = (r, g, b) == (pr, pg, pb);
            if color_swatch(ui, Color32::from_rgb(pr, pg, pb), selected, 26.0).clicked() {
                app.apply_stage_color(s, pr, pg, pb);
                app.color_picker_open_stage = None;
            }
        }
        let custom = rainbow_swatch(ui, !is_preset || picker_open, 26.0).on_hover_text("Custom color");
        custom_rect = custom.rect;
        if custom.clicked() {
            if picker_open {
                app.color_picker_open_stage = None;
            } else {
                app.color_picker_open_stage = Some(s);
                opened_this_frame = true;
            }
        }
    });

    ui.add_space(18.0);

    /* Delete stage */
    let can_delete = app.mouse.stage_count > 1;
    let label = format!("Delete stage {}", s + 1);
    if button_ex(ui, &label, ButtonKind::Danger, can_delete, Some(width.min(280.0)), Some(Glyph::Trash)).clicked() {
        app.color_picker_open_stage = None;
        app.apply_delete_stage(s);
    }

    /* Floating full color picker (opened from the rainbow swatch) */
    if app.color_picker_open_stage == Some(s) && custom_rect != Rect::NOTHING {
        render_floating_color_picker(ui.ctx(), app, s, custom_rect, opened_this_frame, (r, g, b));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui_kit::test_support::content_overflow;

    /* Window widths in points: min window (980 px / 1.15 zoom), default window, and a 1920 px monitor */
    const WIDTHS: [f32; 3] = [852.0, 1008.0, 1670.0];

    #[test]
    fn test_dpi_view_fits_at_all_widths() {
        for &w in &WIDTHS {
            let mut app = AtkControlApp::new();
            let overflow = content_overflow(w, 780.0, |ui| render_dpi_view(ui, &mut app));
            assert!(overflow <= 1.0, "DPI view overflows by {overflow}pt at {w}pt wide");
        }
    }

    #[test]
    fn test_dpi_view_fits_with_six_independent_stages() {
        for &w in &WIDTHS {
            let mut app = AtkControlApp::new();
            app.mouse.stage_count = 6;
            app.mouse.stages_dpi = vec![(400, 400), (800, 1200), (1600, 1600), (3200, 3200), (6400, 6400), (30000, 30000)];
            app.mouse.stage_colors = STAGE_PALETTE.to_vec();
            app.mouse.independent_xy = vec![false, true, false, false, false, false];
            app.mouse.active_stage = 1;
            let overflow = content_overflow(w, 780.0, |ui| render_dpi_view(ui, &mut app));
            assert!(overflow <= 1.0, "DPI view (6 stages) overflows by {overflow}pt at {w}pt wide");
        }
    }

    #[test]
    fn test_dpi_view_fits_in_ultra_preview() {
        for &w in &WIDTHS {
            let mut app = AtkControlApp::new();
            app.preview.paw3950_ultra = true;
            app.mouse.stages_dpi = vec![(450, 450), (1620, 1620), (10050, 10050), (42000, 42000)];
            app.mouse.active_stage = 3;
            let overflow = content_overflow(w, 780.0, |ui| render_dpi_view(ui, &mut app));
            assert!(overflow <= 1.0, "DPI view (Ultra preview) overflows by {overflow}pt at {w}pt wide");
        }
    }
}
