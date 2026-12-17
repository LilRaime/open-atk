/*
 * Parameter Settings View
 * - Left column: Sensor card (Movement sync, LOD height, Advanced: Straight line + Ripple) & Buttons card (Debounce delay)
 * - Right column: Power and wireless card (Sleep time, Ultra long range) & Lighting card (DPI light effect)
 */

use crate::icons::{draw_param_icon, ParamIcon};
use crate::state::AtkControlApp;
use crate::theme::{
    font_semibold, COLOR_BORDER, COLOR_CARD_BG, COLOR_TEXT_MUTED, COLOR_TEXT_PRIMARY,
};
use crate::ui_kit::{hairline_divider, option_pill, page_header, section_label, toggle};
use eframe::egui::{self, Align, Color32, Layout, RichText, Rounding, Sense, Stroke, Ui, Vec2};

pub fn render_parameter_view(ui: &mut Ui, app: &mut AtkControlApp) {
    page_header(
        ui,
        "Parameter Settings",
        "Sensor tracking, switch debounce, sleep timers and wireless radio mode.",
        |_ui| {},
    );

    let available_w = ui.available_width();
    let gap = 16.0_f32;
    let use_two_cols = available_w >= 700.0;

    if use_two_cols {
        let col_w = ((available_w - gap) / 2.0_f32).floor();

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(gap, 0.0);

            /* Left Column: Sensor + Buttons */
            ui.allocate_ui_with_layout(
                Vec2::new(col_w, 0.0),
                Layout::top_down(Align::LEFT),
                |ui| {
                    ui.set_width(col_w);
                    render_sensor_card(ui, app, col_w);
                    ui.add_space(16.0);
                    render_buttons_card(ui, app, col_w);
                },
            );

            /* Right Column: Power and wireless + Lighting */
            ui.allocate_ui_with_layout(
                Vec2::new(col_w, 0.0),
                Layout::top_down(Align::LEFT),
                |ui| {
                    ui.set_width(col_w);
                    render_power_card(ui, app, col_w);
                    ui.add_space(16.0);
                    render_lighting_card(ui, app, col_w);
                },
            );
        });
    } else {
        let col_w = available_w.floor();
        render_sensor_card(ui, app, col_w);
        ui.add_space(16.0);
        render_buttons_card(ui, app, col_w);
        ui.add_space(16.0);
        render_power_card(ui, app, col_w);
        ui.add_space(16.0);
        render_lighting_card(ui, app, col_w);
    }
}

/* Toggle row with title + wrapped subtitle on left and compact monochrome switch on right */
fn param_toggle_row(
    ui: &mut Ui,
    id_salt: &str,
    val: &mut bool,
    title: &str,
    subtitle: &str,
    inner_w: f32,
) -> bool {
    let mut changed = false;
    let text_w = (inner_w - 56.0_f32).max(120.0_f32);

    ui.horizontal(|ui| {
        ui.set_min_width(inner_w);
        ui.set_max_width(inner_w);

        ui.allocate_ui_with_layout(
            Vec2::new(text_w, 0.0),
            Layout::top_down(Align::LEFT),
            |ui| {
                ui.set_max_width(text_w);
                ui.spacing_mut().item_spacing.y = 3.0;
                ui.label(RichText::new(title).font(font_semibold(13.5)).color(COLOR_TEXT_PRIMARY));
                ui.add(
                    egui::Label::new(RichText::new(subtitle).size(12.0).color(COLOR_TEXT_MUTED))
                        .wrap(),
                );
            },
        );

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if toggle(ui, id_salt, val) {
                changed = true;
            }
        });
    });

    changed
}

/* Wrapped option pills row */
fn pill_grid<T: Copy + PartialEq>(
    ui: &mut Ui,
    options: &[(T, &str)],
    current: T,
    mut on_select: impl FnMut(T),
) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
        for &(val, label) in options {
            if option_pill(ui, label, val == current).clicked() {
                on_select(val);
            }
        }
    });
}

/* 1. Sensor Card */
fn render_sensor_card(ui: &mut Ui, app: &mut AtkControlApp, width: f32) -> egui::Response {
    card_container(ui, width, |ui, inner_w| {
        ui.horizontal(|ui| {
            draw_param_icon(ui, ParamIcon::MotionSync);
            ui.label(RichText::new("Sensor").font(font_semibold(15.5)).color(COLOR_TEXT_PRIMARY));
        });
        ui.add_space(16.0);

        /* Movement synchronization */
        let mut ms = app.mouse.motion_sync;
        if param_toggle_row(
            ui,
            "param_motion_sync",
            &mut ms,
            "Movement synchronization",
            "Smooths movement for accurate trajectories, adds minor latency.",
            inner_w,
        ) {
            app.apply_motion_sync(ms);
        }

        ui.add_space(14.0);
        hairline_divider(ui, inner_w);
        ui.add_space(14.0);

        /* LOD height tolerance */
        ui.label(RichText::new("LOD height tolerance").font(font_semibold(13.5)).color(COLOR_TEXT_PRIMARY));
        ui.add_space(3.0);
        ui.add(
            egui::Label::new(
                RichText::new("Maximum working distance from mouse bottom to surface.")
                    .size(12.0)
                    .color(COLOR_TEXT_MUTED),
            )
            .wrap(),
        );
        ui.add_space(10.0);

        const LOD_OPTIONS: &[(u8, &str)] = &[(1, "1 mm"), (2, "2 mm")];
        pill_grid(ui, LOD_OPTIONS, app.mouse.lod_code, |val| {
            app.apply_lod(val);
        });

        ui.add_space(14.0);
        hairline_divider(ui, inner_w);
        ui.add_space(14.0);

        /* Advanced toggles */
        section_label(ui, "Advanced");
        ui.add_space(10.0);

        let mut sl = app.mouse.straight_line_correction;
        if param_toggle_row(
            ui,
            "param_straight_line",
            &mut sl,
            "Straight line correction",
            "Corrects offset jitter on straight moves, useful for drawing.",
            inner_w,
        ) {
            app.apply_straight_line(sl);
        }

        ui.add_space(14.0);

        let mut rp = app.mouse.ripple_control;
        if param_toggle_row(
            ui,
            "param_ripple",
            &mut rp,
            "Ripple correction",
            "Removes wave-like jitter during high-speed movement.",
            inner_w,
        ) {
            app.apply_ripple_control(rp);
        }
    })
}

/* 2. Buttons Card */
fn render_buttons_card(ui: &mut Ui, app: &mut AtkControlApp, width: f32) -> egui::Response {
    card_container(ui, width, |ui, _inner_w| {
        ui.horizontal(|ui| {
            draw_param_icon(ui, ParamIcon::Debounce);
            ui.label(RichText::new("Buttons").font(font_semibold(15.5)).color(COLOR_TEXT_PRIMARY));
        });
        ui.add_space(14.0);

        ui.label(RichText::new("Key debounce delay").font(font_semibold(13.5)).color(COLOR_TEXT_PRIMARY));
        ui.add_space(3.0);
        ui.add(
            egui::Label::new(
                RichText::new("Prevents repeated or false triggers from rapid presses.")
                    .size(12.0)
                    .color(COLOR_TEXT_MUTED),
            )
            .wrap(),
        );
        ui.add_space(12.0);

        const DEBOUNCE_OPTIONS: &[(u8, &str)] = &[
            (0, "0 ms"),
            (1, "1 ms"),
            (2, "2 ms"),
            (4, "4 ms"),
            (8, "8 ms"),
            (15, "15 ms"),
            (20, "20 ms"),
        ];
        pill_grid(ui, DEBOUNCE_OPTIONS, app.mouse.debounce_ms, |val| {
            app.apply_debounce(val);
        });
    })
}

/* 3. Power and wireless Card */
fn render_power_card(ui: &mut Ui, app: &mut AtkControlApp, width: f32) -> egui::Response {
    card_container(ui, width, |ui, inner_w| {
        ui.horizontal(|ui| {
            draw_param_icon(ui, ParamIcon::Sleep);
            ui.label(RichText::new("Power and wireless").font(font_semibold(15.5)).color(COLOR_TEXT_PRIMARY));
        });
        ui.add_space(14.0);

        ui.label(RichText::new("Sleep time").font(font_semibold(13.5)).color(COLOR_TEXT_PRIMARY));
        ui.add_space(3.0);
        ui.add(
            egui::Label::new(
                RichText::new(
                    "After this much inactivity the mouse enters secondary sleep to save battery. The receiver light turning off is unrelated.",
                )
                .size(12.0)
                .color(COLOR_TEXT_MUTED),
            )
            .wrap(),
        );
        ui.add_space(12.0);

        const SLEEP_OPTIONS: &[(usize, &str)] = &[
            (0, "30 s"),
            (1, "1 min"),
            (2, "2 min"),
            (3, "3 min"),
            (4, "5 min"),
            (5, "20 min"),
            (6, "25 min"),
            (7, "30 min"),
        ];
        pill_grid(ui, SLEEP_OPTIONS, app.mouse.sleep_time_idx, |idx| {
            app.apply_sleep_time(idx);
        });

        ui.add_space(16.0);
        hairline_divider(ui, inner_w);
        ui.add_space(14.0);

        let mut ulr = app.mouse.ultra_long_range;
        if param_toggle_row(
            ui,
            "param_ultra_long_range",
            &mut ulr,
            "Ultra long range mode",
            "Better wireless at long distances, uses more power.",
            inner_w,
        ) {
            app.apply_ultra_long_range(ulr);
        }
    })
}

/* 4. Lighting Card */
fn render_lighting_card(ui: &mut Ui, app: &mut AtkControlApp, width: f32) -> egui::Response {
    card_container(ui, width, |ui, inner_w| {
        let active_idx = app.mouse.active_stage as usize;
        let (sr, sg, sb) = app
            .mouse
            .stage_colors
            .get(active_idx)
            .copied()
            .unwrap_or((255, 255, 255));
        let stage_color = Color32::from_rgb(sr, sg, sb);

        ui.horizontal(|ui| {
            ui.set_width(inner_w);
            draw_param_icon(ui, ParamIcon::DpiLight);
            ui.label(RichText::new("Lighting").font(font_semibold(15.5)).color(COLOR_TEXT_PRIMARY));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("Stage {} color", active_idx + 1))
                        .size(12.0)
                        .color(COLOR_TEXT_MUTED),
                );
                let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                ui.painter().circle_filled(dot_rect.center(), 4.5, stage_color);
                ui.painter().circle_stroke(
                    dot_rect.center(),
                    4.5,
                    Stroke::new(1.0_f32, Color32::from_white_alpha(80)),
                );
            });
        });
        ui.add_space(14.0);

        ui.label(RichText::new("DPI light effect").font(font_semibold(13.5)).color(COLOR_TEXT_PRIMARY));
        ui.add_space(3.0);
        ui.add(
            egui::Label::new(
                RichText::new("Lights the DPI indicator with the active stage color.")
                    .size(12.0)
                    .color(COLOR_TEXT_MUTED),
            )
            .wrap(),
        );
        ui.add_space(12.0);

        const LIGHT_MODES: &[(u8, &str)] = &[(0, "Close"), (1, "Always on"), (2, "Breathing")];
        let cur_mode = app.mouse.dpi_light_mode;
        let cur_bright = app.mouse.dpi_light_brightness;
        let cur_speed = app.mouse.dpi_light_speed;

        pill_grid(ui, LIGHT_MODES, cur_mode, |mode| {
            app.apply_dpi_light(mode, cur_bright, cur_speed);
        });

        if cur_mode != 0 {
            ui.add_space(12.0);
            ui.label(RichText::new("Brightness").size(12.0).color(COLOR_TEXT_MUTED));
            ui.add_space(6.0);

            const BRIGHT_OPTIONS: &[(u8, &str)] = &[(0, "Min"), (1, "Medium"), (2, "Max")];
            pill_grid(ui, BRIGHT_OPTIONS, cur_bright, |b| {
                app.apply_dpi_light(cur_mode, b, cur_speed);
            });

            if cur_mode == 2 {
                ui.add_space(12.0);
                ui.label(RichText::new("Speed").size(12.0).color(COLOR_TEXT_MUTED));
                ui.add_space(6.0);

                const SPEED_OPTIONS: &[(u8, &str)] = &[(0, "Slowest"), (1, "Medium"), (2, "Fastest")];
                pill_grid(ui, SPEED_OPTIONS, cur_speed, |s| {
                    app.apply_dpi_light(cur_mode, cur_bright, s);
                });
            }
        }
    })
}

/* Monochrome slate surface card with explicit outer width */
fn card_container<R>(
    ui: &mut Ui,
    width: f32,
    add_contents: impl FnOnce(&mut Ui, f32) -> R,
) -> egui::Response {
    let margin = 18.0_f32;
    let inner_w = (width - margin * 2.0 - 2.0).max(160.0_f32);

    egui::Frame::none()
        .fill(COLOR_CARD_BG)
        .stroke(Stroke::new(1.0_f32, COLOR_BORDER))
        .rounding(Rounding::same(14.0))
        .inner_margin(egui::Margin::same(margin))
        .show(ui, |ui| {
            ui.set_min_width(inner_w);
            ui.set_max_width(inner_w);
            add_contents(ui, inner_w)
        })
        .response
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui_kit::test_support::content_overflow;
    use eframe::egui::{Pos2, Rect, Vec2};

    const WIDTHS: [f32; 3] = [852.0, 1008.0, 1670.0];

    #[test]
    fn test_parameters_view_layout_at_1920() {
        let ctx = eframe::egui::Context::default();
        crate::theme::setup_custom_theme(&ctx);
        let mut raw_input = eframe::egui::RawInput::default();
        raw_input.screen_rect = Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1920.0, 1080.0)));

        let mut app = AtkControlApp::new();

        let _ = ctx.run(raw_input, |ctx| {
            eframe::egui::SidePanel::left("left_sidebar").exact_width(250.0).show(ctx, |_| {});
            eframe::egui::TopBottomPanel::bottom("bottom_disclaimer").show(ctx, |_| {});
            eframe::egui::CentralPanel::default()
                .frame(eframe::egui::Frame::none().inner_margin(eframe::egui::Margin {
                    left: 24.0,
                    right: 4.0,
                    top: 24.0,
                    bottom: 0.0,
                }))
                .show(ctx, |ui| {
                    eframe::egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                        eframe::egui::Frame::none()
                            .inner_margin(eframe::egui::Margin {
                                left: 0.0,
                                right: 20.0,
                                top: 0.0,
                                bottom: 12.0,
                            })
                            .show(ui, |ui| {
                                let available_w = ui.available_width();
                                let gap = 16.0_f32;
                                let col_w = ((available_w - gap) / 2.0_f32).floor();

                                let mut r_sensor = Rect::NOTHING;
                                let mut r_buttons = Rect::NOTHING;
                                let mut r_power = Rect::NOTHING;
                                let mut r_lighting = Rect::NOTHING;

                                ui.horizontal_top(|ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(gap, 0.0);
                                    ui.allocate_ui_with_layout(
                                        Vec2::new(col_w, 0.0),
                                        Layout::top_down(Align::LEFT),
                                        |ui| {
                                            r_sensor = render_sensor_card(ui, &mut app, col_w).rect;
                                            ui.add_space(16.0);
                                            r_buttons = render_buttons_card(ui, &mut app, col_w).rect;
                                        },
                                    );
                                    ui.allocate_ui_with_layout(
                                        Vec2::new(col_w, 0.0),
                                        Layout::top_down(Align::LEFT),
                                        |ui| {
                                            r_power = render_power_card(ui, &mut app, col_w).rect;
                                            ui.add_space(16.0);
                                            r_lighting = render_lighting_card(ui, &mut app, col_w).rect;
                                        },
                                    );
                                });

                                assert_eq!(r_sensor.min.y, r_power.min.y, "Left and right top cards must align at top");
                                assert_eq!(r_sensor.width(), r_power.width(), "Left and right columns must have equal widths");
                                assert_eq!(r_buttons.width(), r_lighting.width(), "Bottom cards must have equal widths");
                            });
                    });
                });
        });
    }

    #[test]
    fn test_parameters_view_fits_at_all_widths() {
        for &w in &WIDTHS {
            let mut app = AtkControlApp::new();
            let overflow = content_overflow(w, 780.0, |ui| render_parameter_view(ui, &mut app));
            assert!(overflow <= 1.0, "Parameter view overflows by {overflow}pt at {w}pt wide");
        }
    }
}
