/*
 * Other Settings & Diagnostics View
 * - Top Row (2 equal columns on wide windows):
 *   Left: Window and system tray + Mouse theme
 *   Right: Device diagnostics (Read only)
 * - Bottom Row (Full width):
 *   Independent open-source disclaimer notice
 */

use crate::state::{AtkControlApp, MouseColor};
use crate::theme::{
    font_semibold, COLOR_BORDER, COLOR_CARD_BG, COLOR_INPUT_BG, COLOR_TEXT_MUTED,
    COLOR_TEXT_PRIMARY,
};
use crate::ui_kit::{draw_glyph, hairline_divider, page_header, toggle, Glyph};
use eframe::egui::{
    self, Align, Align2, Color32, CursorIcon, FontId, Layout, Pos2, Rect, RichText, Rounding,
    Sense, Stroke, Ui, Vec2,
};

pub fn render_other_settings_view(ui: &mut Ui, app: &mut AtkControlApp) {
    page_header(
        ui,
        "Other Settings",
        "Application behavior, hardware diagnostics and project information.",
        |_ui| {},
    );

    let available_w = ui.available_width();
    let gap = 16.0_f32;
    let use_two_cols = available_w >= 720.0;

    let total_row_w = if use_two_cols {
        let col_w = ((available_w - gap) / 2.0_f32).floor();
        let left_h_id = ui.make_persistent_id("other_left_col_height");
        let synced_left_h = ui.ctx().data(|d| d.get_temp::<f32>(left_h_id)).unwrap_or(360.0_f32);
        let mut actual_left_h = synced_left_h;

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(gap, 0.0);
            let left_resp = ui.allocate_ui_with_layout(
                Vec2::new(col_w, 0.0),
                Layout::top_down(Align::LEFT),
                |ui| {
                    ui.set_width(col_w);
                    render_tray_behavior_card(ui, app, col_w);
                    ui.add_space(12.0);
                    render_mouse_theme_card(ui, app, col_w);
                },
            );
            actual_left_h = left_resp.response.rect.height();

            ui.allocate_ui_with_layout(
                Vec2::new(col_w, 0.0),
                Layout::top_down(Align::LEFT),
                |ui| {
                    ui.set_width(col_w);
                    render_diagnostics_card(ui, app, col_w, synced_left_h);
                },
            );
        });

        if actual_left_h > 200.0 {
            ui.ctx().data_mut(|d| d.insert_temp(left_h_id, actual_left_h));
        }

        col_w * 2.0_f32 + gap
    } else {
        let col_w = available_w.floor();
        render_tray_behavior_card(ui, app, col_w);
        ui.add_space(12.0);
        render_mouse_theme_card(ui, app, col_w);
        ui.add_space(12.0);
        render_diagnostics_card(ui, app, col_w, 0.0);
        col_w
    };

    ui.add_space(12.0);
    render_disclaimer_card(ui, total_row_w);
}

/* Tile 1 (Left Top): Window and system tray */
fn render_tray_behavior_card(ui: &mut Ui, app: &mut AtkControlApp, width: f32) -> egui::Response {
    card_container(ui, width, 0.0, |ui, inner_w| {
        ui.label(
            RichText::new("Window and system tray")
                .font(font_semibold(15.5))
                .color(COLOR_TEXT_PRIMARY),
        );
        ui.add_space(3.0);
        ui.add(
            egui::Label::new(
                RichText::new("Close button action, startup behavior and battery alerts")
                    .size(12.0)
                    .color(COLOR_TEXT_MUTED),
            )
            .wrap(),
        );
        ui.add_space(10.0);
        hairline_divider(ui, inner_w);
        ui.add_space(10.0);

        let mut min_tray = app.preferences.minimize_to_tray;
        if preference_toggle_row(
            ui,
            "min_tray_toggle",
            &mut min_tray,
            "Minimize to tray on close",
            "When off, clicking X exits OpenATK completely.",
            inner_w,
        ) {
            app.preferences.minimize_to_tray = min_tray;
            app.preferences.save();
            let msg = if min_tray {
                "Close action: Minimize to system tray"
            } else {
                "Close action: Exit application completely"
            };
            app.set_status(msg, false);
        }

        ui.add_space(10.0);
        hairline_divider(ui, inner_w);
        ui.add_space(10.0);

        let mut startup = app.preferences.run_on_startup;
        if preference_toggle_row(
            ui,
            "startup_toggle",
            &mut startup,
            "Launch on Windows startup",
            "Starts minimized in the background on login.",
            inner_w,
        ) {
            app.preferences.apply_startup(startup);
            let msg = if startup {
                "Auto-startup enabled"
            } else {
                "Auto-startup disabled"
            };
            app.set_status(msg, false);
        }

        ui.add_space(10.0);
        hairline_divider(ui, inner_w);
        ui.add_space(10.0);

        let mut bat_warn = app.preferences.low_battery_warning;
        if preference_toggle_row(
            ui,
            "bat_warn_toggle",
            &mut bat_warn,
            "Low battery notification",
            "Shows a system toast when the battery drops below 15%.",
            inner_w,
        ) {
            app.preferences.low_battery_warning = bat_warn;
            app.preferences.save();
        }
    })
}

/* Tile 2 (Left Bottom): Mouse theme selector */
fn render_mouse_theme_card(ui: &mut Ui, app: &mut AtkControlApp, width: f32) -> egui::Response {
    card_container(ui, width, 0.0, |ui, inner_w| {
        let switch_w = 134.0_f32;
        let row_gap = 12.0_f32;
        let text_w = (inner_w - switch_w - row_gap).max(110.0);

        ui.horizontal_top(|ui| {
            ui.set_min_width(inner_w);
            ui.set_max_width(inner_w);
            ui.spacing_mut().item_spacing.x = row_gap;

            ui.allocate_ui_with_layout(
                Vec2::new(text_w, 0.0),
                Layout::top_down(Align::LEFT),
                |ui| {
                    ui.set_min_width(text_w);
                    ui.set_max_width(text_w);
                    ui.spacing_mut().item_spacing.y = 3.0;
                    ui.label(RichText::new("Mouse theme").font(font_semibold(14.5)).color(COLOR_TEXT_PRIMARY));
                    ui.add(
                        egui::Label::new(
                            RichText::new("Color of the mouse picture in the app")
                                .size(12.0)
                                .color(COLOR_TEXT_MUTED),
                        )
                        .wrap(),
                    );
                },
            );

            ui.allocate_ui_with_layout(
                Vec2::new(switch_w, 0.0),
                Layout::top_down(Align::RIGHT),
                |ui| {
                    ui.set_min_width(switch_w);
                    ui.set_max_width(switch_w);
                    ui.add_space(2.0);
                    let mut color = app.mouse_color;
                    if mouse_theme_segmented(ui, &mut color) {
                        app.set_active_mouse_color(color);
                    }
                },
            );
        });
    })
}

/* Recessed segmented pill control with active slate surface matching the Other Settings mockup */
fn mouse_theme_segmented(ui: &mut Ui, current: &mut MouseColor) -> bool {
    let options = [(MouseColor::White, "White"), (MouseColor::Black, "Black")];
    let pad = 3.0_f32;
    let seg_w = 64.0_f32;
    let seg_h = 30.0_f32;
    let total_w = seg_w * 2.0 + pad * 2.0;

    let (rect, _) = ui.allocate_exact_size(Vec2::new(total_w, seg_h + pad * 2.0), Sense::hover());
    ui.painter().rect(
        rect,
        Rounding::same(10.0),
        COLOR_INPUT_BG,
        Stroke::new(1.0_f32, COLOR_BORDER),
    );

    let base_id = ui.make_persistent_id("mouse_theme_segmented");
    let mut changed = false;
    for (i, (val, label)) in options.iter().enumerate() {
        let seg = Rect::from_min_size(
            Pos2::new(rect.left() + pad + seg_w * i as f32, rect.top() + pad),
            Vec2::new(seg_w, seg_h),
        );
        let resp = ui.interact(seg, base_id.with(i), Sense::click());
        let selected = *current == *val;

        if selected {
            ui.painter()
                .rect_filled(seg, Rounding::same(8.0), Color32::from_rgb(52, 57, 68));
        } else if resp.hovered() {
            ui.painter()
                .rect_filled(seg, Rounding::same(8.0), Color32::from_rgb(31, 35, 43));
        }

        let fg = if selected {
            COLOR_TEXT_PRIMARY
        } else if resp.hovered() {
            Color32::from_gray(215)
        } else {
            COLOR_TEXT_MUTED
        };
        ui.painter()
            .text(seg.center(), Align2::CENTER_CENTER, *label, FontId::proportional(12.5), fg);

        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if resp.clicked() && !selected {
            *current = *val;
            changed = true;
        }
    }
    changed
}

/* Tile 3 (Right): Device diagnostics */
fn render_diagnostics_card(
    ui: &mut Ui,
    app: &mut AtkControlApp,
    width: f32,
    min_height: f32,
) -> egui::Response {
    card_container(ui, width, min_height, |ui, inner_w| {
        ui.label(
            RichText::new("Device diagnostics")
                .font(font_semibold(15.5))
                .color(COLOR_TEXT_PRIMARY),
        );
        ui.add_space(3.0);
        ui.label(RichText::new("Read only").size(12.0).color(COLOR_TEXT_MUTED));
        ui.add_space(10.0);

        let conn_str = match app.mouse.mode {
            atk_device::ConnectionMode::Wired => "Wired (USB-C cable)",
            atk_device::ConnectionMode::WirelessDongle => "Wireless (2.4 GHz receiver)",
            atk_device::ConnectionMode::Bluetooth => "Bluetooth (BLE)",
            atk_device::ConnectionMode::Unknown => "Wireless / Auto",
        };
        let charge_str = if app.mouse.is_charging {
            format!("Charging · {}%", app.mouse.battery_pct)
        } else {
            format!("Discharging · {}%", app.mouse.battery_pct)
        };
        let fw_str = if app.mouse.firmware.is_empty() {
            "—".to_string()
        } else {
            app.mouse.firmware.clone()
        };
        let hw_id_str = if app.mouse.cid > 0 || app.mouse.mid > 0 {
            Some(format!("CID {}, MID {}", app.mouse.cid, app.mouse.mid))
        } else {
            None
        };
        let volt_str = format!(
            "{:.2} V ({} mV)",
            app.mouse.voltage_mv as f32 / 1000.0,
            app.mouse.voltage_mv
        );
        let vid_pid_desc = match app.mouse.product_id {
            0xF58A => "0x3554 / 0xF58A (Compx Nordic 1K Dongle)".to_string(),
            0xF58C => "0x3554 / 0xF58C (VXE R1 Pro Max Wired)".to_string(),
            0xF58E => "0x3554 / 0xF58E (VXE R1SE+ Wireless)".to_string(),
            0xF58F => "0x3554 / 0xF58F (VXE R1SE+ Wired)".to_string(),
            0xF588 => "0x3554 / 0xF588 (VXE R1 Pro Wireless)".to_string(),
            0xF589 => "0x3554 / 0xF589 (VXE R1 Pro Wired)".to_string(),
            0xF580 => "0x3554 / 0xF580 (VXE R1 SE Wireless)".to_string(),
            0xF581 => "0x3554 / 0xF581 (VXE R1 SE Wired)".to_string(),
            0x1085 => "0x3554 / 0x1085 (VXE Wireless Dongle)".to_string(),
            _ if app.mouse.vendor_id > 0 => format!("0x{:04X} / 0x{:04X}", app.mouse.vendor_id, app.mouse.product_id),
            _ => "0x3554 / 0xF58A (Compx Nordic 1K)".to_string(),
        };

        let mut rows: Vec<(&str, String)> = vec![
            ("Hardware model", app.mouse.model_name.clone()),
            ("Connection", conn_str.to_string()),
            ("Power state", charge_str),
            ("Firmware", fw_str),
        ];
        if let Some(hw_id) = hw_id_str {
            rows.push(("Hardware identity", hw_id));
        }
        rows.push(("Battery voltage", volt_str));
        rows.push(("Receiver RF ID", app.mouse.rf_id.clone()));
        rows.push(("USB VID / PID", vid_pid_desc));

        for (i, (label, value)) in rows.iter().enumerate() {
            if i > 0 {
                let (r, _) = ui.allocate_exact_size(Vec2::new(inner_w, 1.0), Sense::hover());
                ui.painter().line_segment(
                    [Pos2::new(r.left(), r.center().y), Pos2::new(r.right(), r.center().y)],
                    Stroke::new(1.0_f32, Color32::from_rgb(34, 38, 47)),
                );
            }
            diag_row(ui, label, value, inner_w);
        }
    })
}

/* Bottom Tile (Full Width): Independent open-source project notice */
fn render_disclaimer_card(ui: &mut Ui, width: f32) -> egui::Response {
    card_container(ui, width, 0.0, |ui, inner_w| {
        let icon_col_w = 24.0_f32;
        let text_w = (inner_w - icon_col_w - 8.0).max(160.0);

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;

            let (icon_rect, _) = ui.allocate_exact_size(Vec2::new(icon_col_w, 20.0), Sense::hover());
            let glyph_rect = Rect::from_center_size(icon_rect.center(), Vec2::splat(17.0));
            draw_glyph(ui.painter(), glyph_rect, Glyph::Info, COLOR_TEXT_MUTED);

            ui.allocate_ui_with_layout(
                Vec2::new(text_w, 0.0),
                Layout::top_down(Align::LEFT),
                |ui| {
                    ui.set_max_width(text_w);
                    ui.spacing_mut().item_spacing.y = 6.0;
                    ui.add(
                        egui::Label::new(
                            RichText::new(
                                "Independent open-source project, not an official product of ATK or VXE.",
                            )
                            .font(font_semibold(13.0))
                            .color(COLOR_TEXT_PRIMARY),
                        )
                        .wrap(),
                    );
                    ui.add(
                        egui::Label::new(
                            RichText::new(
                                "No affiliation, connection, sponsorship or endorsement from hub.atk.pro or www.atk.store. Hardware identifiers and trademarks belong to their respective owners and are used only for compatibility.",
                            )
                            .size(12.0)
                            .color(COLOR_TEXT_MUTED),
                        )
                        .wrap(),
                    );
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        ui.label(
                            RichText::new("GitHub repository and issues:")
                                .size(12.0)
                                .color(COLOR_TEXT_MUTED),
                        );
                        ui.hyperlink_to(
                            RichText::new("github.com/LilRaime/open-atk")
                                .size(12.0)
                                .color(COLOR_TEXT_PRIMARY)
                                .underline(),
                            "https://github.com/LilRaime/open-atk",
                        );
                    });
                },
            );
        });
    })
}

/* Diagnostics key/value row with wrapped right-aligned value so long USB IDs stay inside the card */
fn diag_row(ui: &mut Ui, label: &str, value: &str, inner_w: f32) {
    let label_w = 132.0_f32.min(inner_w * 0.42);
    let val_w = (inner_w - label_w - 8.0).max(80.0);

    ui.add_space(5.0);
    ui.horizontal_top(|ui| {
        ui.set_min_width(inner_w);
        ui.set_max_width(inner_w);
        ui.spacing_mut().item_spacing.x = 8.0;

        ui.allocate_ui_with_layout(
            Vec2::new(label_w, 0.0),
            Layout::top_down(Align::LEFT),
            |ui| {
                ui.set_min_width(label_w);
                ui.set_max_width(label_w);
                ui.label(RichText::new(label).size(12.5).color(COLOR_TEXT_MUTED));
            },
        );

        ui.allocate_ui_with_layout(
            Vec2::new(val_w, 0.0),
            Layout::top_down(Align::RIGHT),
            |ui| {
                ui.set_min_width(val_w);
                ui.set_max_width(val_w);
                ui.add(
                    egui::Label::new(
                        RichText::new(value)
                            .font(font_semibold(12.5))
                            .color(COLOR_TEXT_PRIMARY),
                    )
                    .wrap(),
                );
            },
        );
    });
    ui.add_space(5.0);
}

/* Row with title + subtitle on the left and a monochrome toggle switch on the right */
fn preference_toggle_row(
    ui: &mut Ui,
    id_salt: &str,
    value: &mut bool,
    title: &str,
    subtitle: &str,
    row_width: f32,
) -> bool {
    let mut changed = false;
    let toggle_w = 40.0_f32;
    let row_gap = 12.0_f32;
    let text_w = (row_width - toggle_w - row_gap).max(120.0_f32);

    ui.horizontal_top(|ui| {
        ui.set_min_width(row_width);
        ui.set_max_width(row_width);
        ui.spacing_mut().item_spacing.x = row_gap;

        ui.allocate_ui_with_layout(
            Vec2::new(text_w, 0.0),
            Layout::top_down(Align::LEFT),
            |ui| {
                ui.set_min_width(text_w);
                ui.set_max_width(text_w);
                ui.spacing_mut().item_spacing.y = 3.0;
                ui.label(RichText::new(title).font(font_semibold(13.5)).color(COLOR_TEXT_PRIMARY));
                ui.add(
                    egui::Label::new(RichText::new(subtitle).size(12.0).color(COLOR_TEXT_MUTED))
                        .wrap(),
                );
            },
        );

        ui.allocate_ui_with_layout(
            Vec2::new(toggle_w, 0.0),
            Layout::top_down(Align::RIGHT),
            |ui| {
                ui.set_min_width(toggle_w);
                ui.set_max_width(toggle_w);
                ui.add_space(7.0);
                if toggle(ui, id_salt, value) {
                    changed = true;
                }
            },
        );
    });

    changed
}

fn card_container<R>(
    ui: &mut Ui,
    width: f32,
    min_height: f32,
    add_contents: impl FnOnce(&mut Ui, f32) -> R,
) -> egui::Response {
    let margin = 16.0_f32;
    let inner_w = (width - margin * 2.0).max(160.0_f32);
    let inner_min_h = (min_height - margin * 2.0).max(0.0_f32);

    let frame = egui::Frame::none()
        .fill(COLOR_CARD_BG)
        .stroke(Stroke::new(1.0_f32, COLOR_BORDER))
        .rounding(Rounding::same(14.0))
        .inner_margin(egui::Margin::same(margin));
    frame
        .show(ui, |ui| {
            ui.set_min_width(inner_w);
            ui.set_max_width(inner_w);
            if inner_min_h > 0.0 {
                ui.set_min_height(inner_min_h);
            }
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
    fn test_other_view_layout_at_1920() {
        let ctx = eframe::egui::Context::default();
        crate::theme::setup_custom_theme(&ctx);
        let mut raw_input = eframe::egui::RawInput::default();
        raw_input.screen_rect = Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1920.0, 1080.0)));

        let mut app = AtkControlApp::new();

        let _ = ctx.run(raw_input, |ctx| {
            eframe::egui::SidePanel::left("left_sidebar")
                .exact_width(250.0)
                .show(ctx, |_| {});

            eframe::egui::TopBottomPanel::bottom("bottom_disclaimer")
                .show(ctx, |_| {});

            eframe::egui::CentralPanel::default()
                .frame(
                    eframe::egui::Frame::none().inner_margin(eframe::egui::Margin {
                        left: 24.0,
                        right: 4.0,
                        top: 24.0,
                        bottom: 0.0,
                    }),
                )
                .show(ctx, |ui| {
                    eframe::egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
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

                                    let mut left_rect = Rect::NOTHING;
                                    let mut right_rect = Rect::NOTHING;
                                    ui.horizontal_top(|ui| {
                                        ui.spacing_mut().item_spacing = Vec2::new(gap, 0.0);
                                        let l = ui.allocate_ui_with_layout(
                                            Vec2::new(col_w, 0.0),
                                            Layout::top_down(Align::LEFT),
                                            |ui| {
                                                render_tray_behavior_card(ui, &mut app, col_w);
                                                ui.add_space(12.0);
                                                render_mouse_theme_card(ui, &mut app, col_w);
                                            },
                                        );
                                        left_rect = l.response.rect;
                                        right_rect = ui
                                            .allocate_ui_with_layout(
                                                Vec2::new(col_w, 0.0),
                                                Layout::top_down(Align::LEFT),
                                                |ui| {
                                                    render_diagnostics_card(
                                                        ui,
                                                        &mut app,
                                                        col_w,
                                                        left_rect.height(),
                                                    );
                                                },
                                            )
                                            .response
                                            .rect;
                                    });

                                    let total_row_w = col_w * 2.0_f32 + gap;
                                    let r3 = render_disclaimer_card(ui, total_row_w).rect;

                                    assert_eq!(left_rect.min.y, right_rect.min.y, "Columns must align at the top");
                                    assert!(
                                        (left_rect.height() - right_rect.height()).abs() <= 1.0,
                                        "Right diagnostics card must match left column height: {} vs {}",
                                        left_rect.height(),
                                        right_rect.height()
                                    );
                                    assert_eq!(left_rect.min.x, r3.min.x, "Disclaimer must align with left column");
                                    assert_eq!(right_rect.max.x, r3.max.x, "Disclaimer must align with right column");
                                });
                        });
                });
        });
    }

    #[test]
    fn test_other_view_fits_at_all_widths() {
        for &w in &WIDTHS {
            let mut app = AtkControlApp::new();
            let overflow = content_overflow(w, 780.0, |ui| render_other_settings_view(ui, &mut app));
            assert!(overflow <= 1.0, "Other view overflows by {overflow}pt at {w}pt wide");
        }
    }
}
