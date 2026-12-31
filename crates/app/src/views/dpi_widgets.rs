/* Reusable widgets for the DPI Settings view: log-scale slider with stage markers, color swatches, and the floating HSV/RGB color picker. */

use crate::state::AtkControlApp;
use crate::theme::{COLOR_ACCENT, COLOR_BORDER, COLOR_CARD_BG, COLOR_TEXT_MUTED, COLOR_TEXT_PRIMARY};
use atk_protocol::DpiFamily;
use eframe::egui::{self, Align2, Color32, CursorIcon, FontId, Layout, Pos2, Rect, Response, RichText, Rounding, Sense, Stroke, Ui, Vec2};

/* Stage marker drawn on the slider track (one per DPI stage) */
pub struct SliderMarker {
    pub value: u32,
    pub color: Color32,
    pub active: bool,
}

/* Logarithmic scale keeps common gaming values (400..3200) well separated while reaching the sensor max */
fn dpi_to_t(value: u32, family: DpiFamily) -> f32 {
    let min = family.min_dpi() as f32;
    let max = family.max_dpi() as f32;
    let v = value.clamp(family.min_dpi(), family.max_dpi()) as f32;
    ((v / min).ln() / (max / min).ln()).clamp(0.0, 1.0)
}

fn t_to_dpi(t: f32, family: DpiFamily) -> u32 {
    let min = family.min_dpi() as f32;
    let max = family.max_dpi() as f32;
    let raw = min * (max / min).powf(t.clamp(0.0, 1.0));
    family.snap(raw.round() as u32)
}

/* Log-scale DPI slider with a light knob and a colored dot + value label for every stage. Returns (changed, finished) */
pub fn dpi_slider(
    ui: &mut Ui,
    width: f32,
    value: &mut u32,
    family: DpiFamily,
    markers: &[SliderMarker],
) -> (bool, bool) {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 48.0), Sense::click_and_drag());
    let pad = 12.0_f32;
    let x0 = rect.left() + pad;
    let x1 = rect.right() - pad;
    let track_y = rect.top() + 14.0;

    let mut changed = false;
    if resp.dragged() || resp.is_pointer_button_down_on() || resp.clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let t = ((pos.x - x0) / (x1 - x0)).clamp(0.0, 1.0);
            let new_val = t_to_dpi(t, family);
            if new_val != *value {
                *value = new_val;
                changed = true;
            }
        }
    }
    let finished = resp.drag_stopped() || resp.clicked();
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    let painter = ui.painter();
    let knob_x = x0 + (x1 - x0) * dpi_to_t(*value, family);

    /* Track and filled portion */
    painter.rect_filled(
        Rect::from_min_max(Pos2::new(x0, track_y - 2.5), Pos2::new(x1, track_y + 2.5)),
        Rounding::same(3.0),
        COLOR_BORDER,
    );
    painter.rect_filled(
        Rect::from_min_max(Pos2::new(x0, track_y - 2.5), Pos2::new(knob_x, track_y + 2.5)),
        Rounding::same(3.0),
        COLOR_ACCENT,
    );

    /* Stage dots (the active stage follows the live value instead of the stale stored one) */
    let mut labels: Vec<(f32, String, bool)> = Vec::new();
    for m in markers {
        let v = if m.active { *value } else { m.value };
        let mx = x0 + (x1 - x0) * dpi_to_t(v, family);
        painter.circle_filled(Pos2::new(mx, track_y), 4.5, m.color);
        painter.circle_stroke(Pos2::new(mx, track_y), 4.5, Stroke::new(1.0_f32, Color32::from_black_alpha(130)));
        labels.push((mx, v.to_string(), m.active));
    }

    /* Value labels: active first, then others that do not collide with an already drawn label */
    labels.sort_by_key(|a| std::cmp::Reverse(a.2));
    let mut drawn: Vec<f32> = Vec::new();
    for (mx, text, active) in labels {
        if drawn.iter().any(|dx| (dx - mx).abs() < 34.0) {
            continue;
        }
        drawn.push(mx);
        let lx = mx.clamp(rect.left() + 14.0, rect.right() - 14.0);
        painter.text(
            Pos2::new(lx, track_y + 15.0),
            Align2::CENTER_TOP,
            text,
            FontId::proportional(11.5),
            if active { COLOR_TEXT_PRIMARY } else { COLOR_TEXT_MUTED },
        );
    }

    /* Knob */
    let knob_center = Pos2::new(knob_x, track_y);
    painter.circle_filled(knob_center, 10.0, COLOR_ACCENT);
    painter.circle_stroke(knob_center, 10.0, Stroke::new(1.5_f32, Color32::from_rgb(200, 204, 212)));

    (changed, finished)
}

/* Solid color swatch; selected swatches get a crisp outer ring */
pub fn color_swatch(ui: &mut Ui, color: Color32, selected: bool, size: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let c = rect.center();
    ui.painter().circle_filled(c, size * 0.5 - 4.0, color);
    if selected {
        ui.painter().circle_stroke(c, size * 0.5 - 1.0, Stroke::new(1.5_f32, COLOR_ACCENT));
    } else if resp.hovered() {
        ui.painter().circle_stroke(c, size * 0.5 - 1.5, Stroke::new(1.5_f32, Color32::from_white_alpha(95)));
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

/* Rainbow disc swatch that opens the full color picker */
pub fn rainbow_swatch(ui: &mut Ui, selected: bool, size: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let c = rect.center();
    let radius = size * 0.5 - 3.5;

    let mut mesh = egui::epaint::Mesh::default();
    let segments = 28_u32;
    mesh.colored_vertex(c, Color32::WHITE);
    for i in 0..=segments {
        let f = i as f32 / segments as f32;
        let angle = f * std::f32::consts::TAU;
        let color = Color32::from(egui::ecolor::Hsva::new(f, 0.85, 1.0, 1.0));
        mesh.colored_vertex(c + Vec2::new(angle.cos(), angle.sin()) * radius, color);
    }
    for i in 0..segments {
        mesh.add_triangle(0, 1 + i, 2 + i);
    }
    ui.painter().add(egui::Shape::mesh(mesh));

    if selected {
        ui.painter().circle_stroke(c, size * 0.5 - 0.75, Stroke::new(2.0_f32, Color32::WHITE));
    } else if resp.hovered() {
        ui.painter().circle_stroke(c, size * 0.5 - 1.5, Stroke::new(1.5_f32, Color32::from_white_alpha(95)));
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}


/* Builds a (cols x rows) grid mesh whose vertex colors come from `color_at(u, v)` with u,v in 0..=1 */
fn gradient_mesh(rect: Rect, cols: usize, rows: usize, color_at: impl Fn(f32, f32) -> Color32) -> egui::epaint::Mesh {
    let mut mesh = egui::epaint::Mesh::default();
    for j in 0..=rows {
        for i in 0..=cols {
            let u = i as f32 / cols as f32;
            let v = j as f32 / rows as f32;
            let pos = Pos2::new(rect.left() + rect.width() * u, rect.top() + rect.height() * v);
            mesh.colored_vertex(pos, color_at(u, v));
        }
    }
    let stride = (cols + 1) as u32;
    for j in 0..rows as u32 {
        for i in 0..cols as u32 {
            let a = j * stride + i;
            mesh.add_triangle(a, a + 1, a + stride);
            mesh.add_triangle(a + 1, a + stride + 1, a + stride);
        }
    }
    mesh
}

/* Saturation (x) / Value (y) square for the current hue. Returns (changed, finished) */
fn saturation_value_square(ui: &mut Ui, width: f32, height: f32, hsva: &mut egui::ecolor::Hsva) -> (bool, bool) {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click_and_drag());
    let mut changed = false;
    if resp.dragged() || resp.is_pointer_button_down_on() || resp.clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            hsva.s = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
            hsva.v = (1.0 - (pos.y - rect.top()) / rect.height()).clamp(0.0, 1.0);
            changed = true;
        }
    }

    let hue = hsva.h;
    let mesh = gradient_mesh(rect, 12, 12, |u, v| {
        Color32::from(egui::ecolor::Hsva::new(hue, u, 1.0 - v, 1.0))
    });
    let painter = ui.painter();
    painter.add(egui::Shape::mesh(mesh));
    painter.rect_stroke(rect, Rounding::ZERO, Stroke::new(1.0_f32, Color32::from_rgb(58, 58, 70)));

    /* Handle: ring filled with the current color */
    let handle = Pos2::new(rect.left() + rect.width() * hsva.s, rect.top() + rect.height() * (1.0 - hsva.v));
    let [r, g, b] = hsva.to_srgb();
    painter.circle_filled(handle, 8.0, Color32::from_rgb(r, g, b));
    painter.circle_stroke(handle, 8.0, Stroke::new(2.0_f32, Color32::WHITE));
    painter.circle_stroke(handle, 9.5, Stroke::new(1.0_f32, Color32::from_black_alpha(150)));

    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
    }
    (changed, resp.drag_stopped() || resp.clicked())
}

/* Rainbow hue strip with a round knob. Returns (changed, finished) */
fn hue_strip(ui: &mut Ui, width: f32, hsva: &mut egui::ecolor::Hsva) -> (bool, bool) {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 22.0), Sense::click_and_drag());
    let pad = 10.0_f32;
    let bar = Rect::from_min_max(
        Pos2::new(rect.left() + pad, rect.center().y - 5.0),
        Pos2::new(rect.right() - pad, rect.center().y + 5.0),
    );

    let mut changed = false;
    if resp.dragged() || resp.is_pointer_button_down_on() || resp.clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            hsva.h = ((pos.x - bar.left()) / bar.width()).clamp(0.0, 1.0);
            changed = true;
        }
    }

    /* Seven stops are exact because RGB is linear between neighboring primary/secondary hues */
    let mesh = gradient_mesh(bar, 6, 1, |u, _| Color32::from(egui::ecolor::Hsva::new(u, 1.0, 1.0, 1.0)));
    let painter = ui.painter();
    painter.add(egui::Shape::mesh(mesh));
    painter.rect_stroke(bar, Rounding::same(2.0), Stroke::new(1.0_f32, Color32::from_rgb(58, 58, 70)));

    let knob = Pos2::new(bar.left() + bar.width() * hsva.h, bar.center().y);
    let hue_color = Color32::from(egui::ecolor::Hsva::new(hsva.h, 1.0, 1.0, 1.0));
    painter.circle_filled(knob, 9.0, hue_color);
    painter.circle_stroke(knob, 9.0, Stroke::new(2.0_f32, Color32::WHITE));
    painter.circle_stroke(knob, 10.5, Stroke::new(1.0_f32, Color32::from_black_alpha(150)));

    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    (changed, resp.drag_stopped() || resp.clicked())
}

/* Stage color popup: SV square, hue strip, HEX field and R/G/B boxes */
pub fn render_floating_color_picker(
    ctx: &egui::Context,
    app: &mut AtkControlApp,
    stage: u8,
    anchor_rect: egui::Rect,
    opened_this_frame: bool,
    rgb: (u8, u8, u8),
) {
    let (r, g, b) = rgb;
    let content_w = 244.0_f32;
    let popup_w = content_w + 28.0 + 2.0;

    /* Keep the popup inside the window: flip to the left of the anchor when it would overflow */
    let screen = ctx.screen_rect();
    let mut x = anchor_rect.left();
    if x + popup_w > screen.right() - 8.0 {
        x = (anchor_rect.right() - popup_w).max(screen.left() + 8.0);
    }
    let popup_pos = Pos2::new(x, anchor_rect.bottom() + 8.0);
    let area_id = egui::Id::new(("floating_color_picker", stage));

    /* Persist HSV between frames so hue/saturation do not jump when the color becomes gray or black */
    let hsva_id = egui::Id::new(("stage_color_hsva", stage));
    let hex_id = egui::Id::new(("stage_color_hex", stage));
    let mut hsva = ctx
        .data(|d| d.get_temp::<egui::ecolor::Hsva>(hsva_id))
        .filter(|h| h.to_srgb() == [r, g, b])
        .unwrap_or_else(|| egui::ecolor::Hsva::from_srgb([r, g, b]));

    let mut should_close = false;
    let mut changed = false;
    let mut finished = false;

    egui::Area::new(area_id)
        .order(egui::Order::Tooltip)
        .interactable(true)
        .fixed_pos(popup_pos)
        .show(ctx, |ui| {
            let frame = egui::Frame::none()
                .fill(COLOR_CARD_BG)
                .stroke(Stroke::new(1.0_f32, COLOR_BORDER))
                .rounding(Rounding::same(14.0))
                .shadow(egui::epaint::Shadow {
                    offset: Vec2::new(0.0, 10.0),
                    blur: 28.0,
                    spread: 0.0,
                    color: Color32::from_black_alpha(150),
                })
                .inner_margin(egui::Margin::same(14.0));

            let popup_resp = frame.show(ui, |ui| {
                ui.set_width(content_w);
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 10.0);

                /* Header: color dot, title, close */
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let (dot, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                    ui.painter().circle_filled(dot.center(), 6.0, Color32::from_rgb(r, g, b));
                    ui.painter().circle_stroke(dot.center(), 6.0, Stroke::new(1.0_f32, Color32::from_white_alpha(90)));
                    ui.label(
                        RichText::new(format!("Stage {} color", stage + 1))
                            .size(14.0)
                            .strong()
                            .color(Color32::from_rgb(230, 230, 236)),
                    );
                    ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                        if crate::ui_kit::icon_button(
                            ui,
                            crate::ui_kit::Glyph::Close,
                            22.0,
                            Color32::from_gray(140),
                            Color32::WHITE,
                        )
                        .clicked()
                        {
                            should_close = true;
                        }
                    });
                });

                let (c1, f1) = saturation_value_square(ui, content_w, 150.0, &mut hsva);
                let (c2, f2) = hue_strip(ui, content_w, &mut hsva);
                changed |= c1 | c2;
                finished |= f1 | f2;

                /* Preview swatch + HEX field */
                let mut rgb = hsva.to_srgb();
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    let (sw, _) = ui.allocate_exact_size(Vec2::new(34.0, 34.0), Sense::hover());
                    ui.painter().rect(
                        sw,
                        Rounding::same(9.0),
                        Color32::from_rgb(rgb[0], rgb[1], rgb[2]),
                        Stroke::new(1.0_f32, Color32::from_white_alpha(70)),
                    );

                    let has_focus = ui.ctx().memory(|m| m.has_focus(hex_id));
                    let mut hex = ui.ctx().data(|d| d.get_temp::<String>(hex_id)).unwrap_or_default();
                    if !has_focus {
                        hex = format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2]);
                    }
                    let hex_resp = crate::ui_kit::with_input_style(ui, |ui| {
                        ui.add_sized(
                            Vec2::new(content_w - 44.0, 34.0),
                            egui::TextEdit::singleline(&mut hex)
                                .id(hex_id)
                                .margin(egui::Margin::symmetric(10.0, 8.0))
                                .font(FontId::monospace(14.0))
                                .hint_text("#RRGGBB"),
                        )
                    });
                    if hex_resp.changed() {
                        let t = hex.trim().trim_start_matches('#');
                        if t.len() == 6 {
                            if let Ok(v) = u32::from_str_radix(t, 16) {
                                rgb = [(v >> 16) as u8, (v >> 8) as u8, v as u8];
                                hsva = egui::ecolor::Hsva::from_srgb(rgb);
                                changed = true;
                                finished = true;
                            }
                        }
                    }
                    ui.ctx().data_mut(|d| d.insert_temp(hex_id, hex));
                });

                /* R / G / B numeric boxes */
                let box_w = ((content_w - 16.0) / 3.0).floor();
                let mut edited = false;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    crate::ui_kit::with_input_style(ui, |ui| {
                        for (label, channel) in [("R", 0_usize), ("G", 1), ("B", 2)] {
                            let mut v = rgb[channel];
                            let resp = ui.add_sized(
                                Vec2::new(box_w, 32.0),
                                egui::DragValue::new(&mut v).range(0..=255).prefix(format!("{label}   ")),
                            );
                            if resp.changed() {
                                rgb[channel] = v;
                                edited = true;
                            }
                            if resp.lost_focus() || resp.drag_stopped() {
                                finished = true;
                            }
                        }
                    });
                });
                if edited {
                    hsva = egui::ecolor::Hsva::from_srgb(rgb);
                    changed = true;
                }
            });

            /* Dismiss popup on Escape key or primary click outside both the popup and its anchor swatch */
            if !opened_this_frame {
                if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                    should_close = true;
                } else if let Some(pos) = ctx.pointer_latest_pos() {
                    if ctx.input(|i| i.pointer.primary_clicked()) {
                        let popup_rect = popup_resp.response.rect.expand(6.0);
                        let anchor_expanded = anchor_rect.expand(4.0);
                        if !popup_rect.contains(pos) && !anchor_expanded.contains(pos) {
                            should_close = true;
                        }
                    }
                }
            }
        });

    /* Live preview while dragging; write to the mouse once the gesture is committed */
    if changed {
        let [nr, ng, nb] = hsva.to_srgb();
        if let Some(c) = app.mouse.stage_colors.get_mut(stage as usize) {
            *c = (nr, ng, nb);
        }
        if finished {
            app.apply_stage_color(stage, nr, ng, nb);
        }
    }
    ctx.data_mut(|d| d.insert_temp(hsva_id, hsva));

    if should_close {
        app.color_picker_open_stage = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /* The picker must render without panicking and stay inside the window even when anchored at the right edge */
    #[test]
    fn test_color_picker_stays_inside_window() {
        let ctx = egui::Context::default();
        crate::theme::setup_custom_theme(&ctx);
        let mut app = AtkControlApp::new();
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1008.0, 780.0));
        let anchor = Rect::from_min_size(Pos2::new(960.0, 300.0), Vec2::splat(26.0));

        for _ in 0..2 {
            let raw = egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            let _ = ctx.run(raw, |ctx| {
                render_floating_color_picker(ctx, &mut app, 1, anchor, true, (255, 160, 40));
            });
        }

        let area = ctx.memory(|m| m.area_rect(egui::Id::new(("floating_color_picker", 1_u8))));
        let rect = area.expect("popup area should exist");
        assert!(rect.right() <= screen.right(), "popup overflows right edge: {rect:?}");
        assert!(rect.left() >= screen.left(), "popup overflows left edge: {rect:?}");
    }

    #[test]
    fn test_dpi_scale_roundtrip() {
        for v in [50_u32, 400, 800, 1600, 3200, 30000] {
            assert_eq!(t_to_dpi(dpi_to_t(v, DpiFamily::Step50), DpiFamily::Step50), v);
        }
        for v in [10_u32, 450, 800, 1620, 10000, 10050, 20000, 30000, 36000, 42000] {
            assert_eq!(t_to_dpi(dpi_to_t(v, DpiFamily::Ultra), DpiFamily::Ultra), v);
        }
    }
}
