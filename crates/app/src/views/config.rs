/* Configuration Management View (2-Column Unified JSON Hardware Profile Backup & Parameters) */

use crate::state::AtkControlApp;
use crate::theme::{
    font_semibold, COLOR_BORDER, COLOR_CARD_BG, COLOR_DANGER, COLOR_DANGER_BORDER, COLOR_ROW_BG,
    COLOR_SUCCESS, COLOR_TEXT_DIM, COLOR_TEXT_MUTED, COLOR_TEXT_PRIMARY,
};
use crate::ui_kit::{
    button_ex, hairline_divider, page_header, section_label, square_button, ButtonKind, Glyph,
};
use eframe::egui::{
    self, Align, Color32, Layout, Margin, Pos2, Rect, RichText, Rounding, Sense, Stroke, Ui, Vec2,
};
use serde::{Deserialize, Serialize};

fn default_profile_name() -> String {
    "OpenATK Profile".to_string()
}

fn default_stage_color() -> [u8; 3] {
    [255, 255, 255]
}

fn default_sleep_idx() -> usize {
    1
}

fn default_light_brightness() -> u8 {
    2
}

fn default_light_speed() -> u8 {
    1
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StageDpiEntry {
    pub stage: u8,
    pub x: u32,
    pub y: u32,
    #[serde(default = "default_stage_color")]
    pub color_rgb: [u8; 3],
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ExportedProfile {
    pub model: String,
    #[serde(default = "default_profile_name")]
    pub profile_name: String,
    pub polling_rate_hz: u16,
    pub active_stage: u8,
    pub stage_count: u8,
    pub stages_dpi: Vec<StageDpiEntry>,
    pub lod_mm: f32,
    pub debounce_ms: u8,
    pub motion_sync: bool,
    #[serde(default)]
    pub straight_line_correction: bool,
    #[serde(default)]
    pub ripple_control: bool,
    #[serde(default)]
    pub ultra_long_range: bool,
    #[serde(default = "default_sleep_idx")]
    pub sleep_time_idx: usize,
    #[serde(default)]
    pub dpi_light_mode: u8,
    #[serde(default = "default_light_brightness")]
    pub dpi_light_brightness: u8,
    #[serde(default = "default_light_speed")]
    pub dpi_light_speed: u8,
    #[serde(default)]
    pub button_mappings: Vec<String>,
}

pub fn render_config_management_view(ui: &mut Ui, app: &mut AtkControlApp) {
    let was_modal_open = app.factory_reset_modal_open;

    page_header(
        ui,
        "Configuration Management",
        "Full hardware profile backup, JSON export and import (100% compatible with vxectl).",
        |_ui| {},
    );

    let available_w = ui.available_width();
    let gap = 16.0_f32;
    let use_two_cols = available_w >= 680.0;

    if use_two_cols {
        let left_w = ((available_w - gap) * 0.58).floor();
        let right_w = (available_w - gap - left_w).floor();
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(gap, 0.0);
            ui.allocate_ui_with_layout(
                Vec2::new(left_w, 0.0),
                Layout::top_down(Align::LEFT),
                |ui| {
                    ui.set_width(left_w);
                    render_params_card(ui, app, left_w);
                },
            );
            ui.allocate_ui_with_layout(
                Vec2::new(right_w, 0.0),
                Layout::top_down(Align::LEFT),
                |ui| {
                    ui.set_width(right_w);
                    render_backup_card(ui, app, right_w);
                    ui.add_space(16.0);
                    render_factory_reset_card(ui, app, right_w);
                },
            );
        });
    } else {
        let col_w = available_w.floor();
        render_params_card(ui, app, col_w);
        ui.add_space(16.0);
        render_backup_card(ui, app, col_w);
        ui.add_space(16.0);
        render_factory_reset_card(ui, app, col_w);
    }

    let opened_this_frame = !was_modal_open && app.factory_reset_modal_open;
    if app.factory_reset_modal_open {
        render_factory_reset_modal(ui.ctx(), app, opened_this_frame);
    }
}

/* Column 1 (Left Tile): Current Hardware Profile & Features */
fn render_params_card(ui: &mut Ui, app: &mut AtkControlApp, width: f32) -> egui::Response {
    card_container(ui, width, COLOR_BORDER, |ui, inner_w| {
        ui.horizontal(|ui| {
            ui.set_width(inner_w);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                ui.label(RichText::new("Current profile").font(font_semibold(15.5)).color(COLOR_TEXT_PRIMARY));
                ui.label(RichText::new("Live parameters loaded on the device").size(12.0).color(COLOR_TEXT_MUTED));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                egui::Frame::none()
                    .fill(COLOR_ROW_BG)
                    .stroke(Stroke::new(1.0_f32, COLOR_BORDER))
                    .rounding(Rounding::same(8.0))
                    .inner_margin(Margin::symmetric(12.0, 6.0))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(app.mouse.model_name.to_uppercase())
                                .font(font_semibold(12.0))
                                .color(COLOR_TEXT_PRIMARY),
                        );
                    });
            });
        });
        ui.add_space(16.0);

        let active_dpi = app
            .mouse
            .stages_dpi
            .get(app.mouse.active_stage as usize)
            .map(|&(x, y)| if x == y { format!("{x} DPI") } else { format!("{x} x {y} DPI") })
            .unwrap_or_else(|| "800 DPI".to_string());
        const SLEEP_LABELS: [&str; 8] = ["30 s", "1 min", "2 min", "3 min", "5 min", "20 min", "25 min", "30 min"];
        let sleep_str = SLEEP_LABELS.get(app.mouse.sleep_time_idx).copied().unwrap_or("1 min");
        let led_str = match app.mouse.dpi_light_mode {
            1 => "Always on",
            2 => "Breathing",
            _ => "Off (closed)",
        };

        let profile_fields = [
            ("Polling frequency", format!("{} Hz", app.mouse.polling_rate)),
            (
                "Active DPI stage",
                format!(
                    "Stage {} of {} · {}",
                    app.mouse.active_stage + 1,
                    app.mouse.stage_count,
                    active_dpi
                ),
            ),
            (
                "LOD height",
                if app.mouse.lod_code == 2 {
                    "2.0 mm (High)".to_string()
                } else {
                    "1.0 mm (Low)".to_string()
                },
            ),
            ("Switch debounce", format!("{} ms", app.mouse.debounce_ms)),
            ("Sleep timeout", sleep_str.to_string()),
            ("DPI indicator LED", led_str.to_string()),
        ];

        let tile_gap = 10.0_f32;
        let tile_w = ((inner_w - tile_gap) / 2.0).floor();
        for pair in profile_fields.chunks(2) {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = tile_gap;
                for (label, value) in pair {
                    summary_tile(ui, label, value, tile_w);
                }
            });
            ui.add_space(10.0);
        }

        ui.add_space(8.0);
        section_label(ui, "Features");
        ui.add_space(8.0);

        let features = [
            ("Motion sync", app.mouse.motion_sync),
            ("Straight line correction", app.mouse.straight_line_correction),
            ("Ripple correction", app.mouse.ripple_control),
            ("Ultra long range mode", app.mouse.ultra_long_range),
        ];

        for (i, (label, enabled)) in features.iter().enumerate() {
            if i > 0 {
                let (r, _) = ui.allocate_exact_size(Vec2::new(inner_w, 1.0), Sense::hover());
                ui.painter().line_segment(
                    [Pos2::new(r.left(), r.center().y), Pos2::new(r.right(), r.center().y)],
                    Stroke::new(1.0_f32, Color32::from_rgb(34, 38, 47)),
                );
            }
            feature_bool_row(ui, label, *enabled, inner_w);
        }
    })
}

/* Column 2 Top: Profile Backup (Export / Import JSON) */
fn render_backup_card(ui: &mut Ui, app: &mut AtkControlApp, width: f32) -> egui::Response {
    card_container(ui, width, COLOR_BORDER, |ui, inner_w| {
        ui.label(
            RichText::new("Profile backup")
                .font(font_semibold(15.5))
                .color(COLOR_TEXT_PRIMARY),
        );
        ui.add_space(4.0);
        ui.add(
            egui::Label::new(
                RichText::new(
                    "Saves DPI stages, RGB colors, button mappings, sensor parameters and LED effects into a portable JSON file.",
                )
                .size(12.5)
                .color(COLOR_TEXT_MUTED),
            )
            .wrap(),
        );
        ui.add_space(16.0);

        let btn_gap = 10.0_f32;
        let btn_w = ((inner_w - btn_gap) / 2.0).floor();
        let mut export_clicked = false;
        let mut import_clicked = false;

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = btn_gap;
            if button_ex(ui, "Export profile", ButtonKind::Primary, true, Some(btn_w), None).clicked() {
                export_clicked = true;
            }
            if button_ex(ui, "Import profile", ButtonKind::Ghost, true, Some(btn_w), None).clicked() {
                import_clicked = true;
            }
        });

        if export_clicked {
            export_profile_json(app);
        }
        if import_clicked {
            import_profile_json(app);
        }

        ui.add_space(12.0);
        ui.add(
            egui::Label::new(
                RichText::new("open_atk_profile.json · compatible with vxectl CLI")
                    .size(11.5)
                    .color(COLOR_TEXT_DIM),
            )
            .wrap(),
        );
    })
}

/* Column 2 Bottom: Factory Reset Card with muted red outline */
fn render_factory_reset_card(ui: &mut Ui, app: &mut AtkControlApp, width: f32) -> egui::Response {
    card_container(ui, width, COLOR_DANGER_BORDER, |ui, inner_w| {
        ui.label(RichText::new("Factory reset").font(font_semibold(15.5)).color(COLOR_TEXT_PRIMARY));
        ui.add_space(4.0);
        ui.add(
            egui::Label::new(
                RichText::new(
                    "Resets DPI stages, polling rate, sensor parameters, lighting, and all button bindings to factory defaults. This cannot be undone, so export a backup first.",
                )
                .size(12.5)
                .color(COLOR_TEXT_MUTED),
            )
            .wrap(),
        );
        ui.add_space(16.0);
        if button_ex(
            ui,
            "Restore factory defaults...",
            ButtonKind::Danger,
            true,
            Some(inner_w),
            None,
        )
        .clicked()
        {
            app.factory_reset_modal_open = true;
        }
    })
}

/* Confirmation dialog modal for full hardware factory reset */
fn render_factory_reset_modal(
    ctx: &egui::Context,
    app: &mut AtkControlApp,
    opened_this_frame: bool,
) {
    let screen = ctx.screen_rect();
    let modal_w = 490.0_f32.min((screen.width() - 32.0).max(300.0));
    let modal_h = 272.0_f32.min((screen.height() - 32.0).max(240.0));
    let modal_rect = Rect::from_center_size(screen.center(), Vec2::new(modal_w, modal_h));

    let mut close_modal = ctx.input(|i| i.key_pressed(egui::Key::Escape));
    let mut confirm_reset = false;

    egui::Area::new(egui::Id::new("factory_reset_confirm_modal"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .interactable(true)
        .show(ctx, |ui| {
            let (_, backdrop_resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            let painter = ui.painter();

            /* Dim background so controls behind modal remain inactive */
            painter.rect_filled(
                screen,
                Rounding::ZERO,
                Color32::from_rgba_unmultiplied(8, 9, 12, 165),
            );

            if !opened_this_frame
                && backdrop_resp.clicked()
                && ui
                    .input(|i| i.pointer.interact_pos())
                    .is_some_and(|p| !modal_rect.contains(p))
            {
                close_modal = true;
            }

            /* Modal shadow, card fill, and muted danger outline */
            painter.rect_filled(
                modal_rect.expand(4.0),
                Rounding::same(18.0),
                Color32::from_rgba_unmultiplied(0, 0, 0, 85),
            );
            painter.rect_filled(modal_rect, Rounding::same(14.0), COLOR_CARD_BG);
            painter.rect_stroke(
                modal_rect,
                Rounding::same(14.0),
                Stroke::new(1.0_f32, COLOR_DANGER_BORDER),
            );

            let content_rect = modal_rect.shrink(20.0);
            let inner_w = content_rect.width();

            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(content_rect), |child_ui| {
                child_ui.horizontal(|ui| {
                    ui.set_min_width(inner_w);
                    ui.set_max_width(inner_w);

                    /* Muted crimson circular warning emblem */
                    let (badge_rect, _) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::hover());
                    let c = badge_rect.center();
                    ui.painter()
                        .circle_filled(c, 13.0, Color32::from_rgb(66, 36, 41));
                    ui.painter().line_segment(
                        [Pos2::new(c.x, c.y - 4.8), Pos2::new(c.x, c.y + 1.2)],
                        Stroke::new(1.8_f32, COLOR_DANGER),
                    );
                    ui.painter()
                        .circle_filled(Pos2::new(c.x, c.y + 4.2), 1.2, COLOR_DANGER);

                    ui.add_space(10.0);
                    ui.label(
                        RichText::new("Restore factory defaults?")
                            .font(font_semibold(16.5))
                            .color(COLOR_TEXT_PRIMARY),
                    );

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if square_button(ui, Glyph::Close, 28.0).clicked() {
                            close_modal = true;
                        }
                    });
                });

                child_ui.add_space(12.0);
                hairline_divider(child_ui, inner_w);
                child_ui.add_space(12.0);

                child_ui.add(
                    egui::Label::new(
                        RichText::new("All hardware settings will be reset and written to onboard memory:")
                            .size(12.5)
                            .color(COLOR_TEXT_MUTED),
                    )
                    .wrap(),
                );
                child_ui.add_space(10.0);

                let box_inner_w = (inner_w - 24.0).max(120.0);
                egui::Frame::none()
                    .fill(COLOR_ROW_BG)
                    .stroke(Stroke::new(1.0_f32, COLOR_BORDER))
                    .rounding(Rounding::same(8.0))
                    .inner_margin(Margin::symmetric(12.0, 9.0))
                    .show(child_ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_min_width(box_inner_w);
                            ui.set_max_width(box_inner_w);
                            ui.spacing_mut().item_spacing.y = 4.0;
                            for item in [
                                "• DPI stages (400 / 800 / 1600 / 3200), Stage 2 active, 1000 Hz",
                                "• Sensor & power (LOD 1.0 mm, 4 ms debounce, 1 min sleep, LED off)",
                                "• Button mappings and active macro bindings",
                            ] {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(item).size(12.0).color(COLOR_TEXT_PRIMARY),
                                    )
                                    .wrap(),
                                );
                            }
                        });
                    });

                child_ui.add_space(14.0);

                let btn_gap = 10.0_f32;
                let btn_w = ((inner_w - btn_gap) / 2.0).floor();
                child_ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = btn_gap;
                    if button_ex(ui, "Cancel", ButtonKind::Ghost, true, Some(btn_w), None).clicked()
                    {
                        close_modal = true;
                    }
                    if button_ex(
                        ui,
                        "Restore defaults",
                        ButtonKind::Danger,
                        true,
                        Some(btn_w),
                        None,
                    )
                    .clicked()
                    {
                        confirm_reset = true;
                    }
                });
            });
        });

    if confirm_reset {
        app.factory_reset();
    } else if close_modal {
        app.factory_reset_modal_open = false;
    }
}

fn export_profile_json(app: &mut AtkControlApp) {
    let count = app.mouse.stage_count.clamp(1, 6) as usize;
    let mut stages_dpi = Vec::with_capacity(count);
    for idx in 0..count {
        let (x, y) = app.mouse.stages_dpi.get(idx).copied().unwrap_or((800, 800));
        let (r, g, b) = app
            .mouse
            .stage_colors
            .get(idx)
            .copied()
            .unwrap_or((255, 255, 255));
        stages_dpi.push(StageDpiEntry {
            stage: (idx + 1) as u8,
            x,
            y,
            color_rgb: [r, g, b],
        });
    }

    let profile = ExportedProfile {
        model: app.mouse.model_name.clone(),
        profile_name: "OpenATK Profile".to_string(),
        polling_rate_hz: app.mouse.polling_rate,
        active_stage: app.mouse.active_stage + 1,
        stage_count: app.mouse.stage_count,
        stages_dpi,
        lod_mm: if app.mouse.lod_code == 2 { 2.0 } else { 1.0 },
        debounce_ms: app.mouse.debounce_ms,
        motion_sync: app.mouse.motion_sync,
        straight_line_correction: app.mouse.straight_line_correction,
        ripple_control: app.mouse.ripple_control,
        ultra_long_range: app.mouse.ultra_long_range,
        sleep_time_idx: app.mouse.sleep_time_idx,
        dpi_light_mode: app.mouse.dpi_light_mode,
        dpi_light_brightness: app.mouse.dpi_light_brightness,
        dpi_light_speed: app.mouse.dpi_light_speed,
        button_mappings: app.mouse.buttons.iter().map(|b| b.action.clone()).collect(),
    };

    if let Ok(json_str) = serde_json::to_string_pretty(&profile) {
        let export_path = "open_atk_profile.json";
        if std::fs::write(export_path, json_str).is_ok() {
            app.set_info(format!("Profile saved to {}", export_path));
        } else {
            app.set_status("Failed to save profile", true);
        }
    }
}

fn import_profile_json(app: &mut AtkControlApp) {
    let import_path = "open_atk_profile.json";
    match std::fs::read_to_string(import_path) {
        Ok(json_str) => match serde_json::from_str::<ExportedProfile>(&json_str) {
            Ok(profile) => {
                let target_count = profile.stage_count.clamp(1, 6);
                app.mouse.stage_count = target_count;
                if let Some(tx) = &app.action_tx {
                    let _ = tx.send(crate::state::DeviceAction::SetStageCount(target_count));
                }
                for entry in &profile.stages_dpi {
                    if entry.stage >= 1 && entry.stage <= target_count {
                        let idx = entry.stage - 1;
                        app.apply_dpi(idx, entry.x, entry.y);
                        app.apply_stage_color(
                            idx,
                            entry.color_rgb[0],
                            entry.color_rgb[1],
                            entry.color_rgb[2],
                        );
                    }
                }

                let active_zero_based = profile.active_stage.saturating_sub(1).min(target_count - 1);
                app.apply_active_stage(active_zero_based);
                app.apply_polling(profile.polling_rate_hz);

                let lod_code = if profile.lod_mm >= 1.5 { 2 } else { 1 };
                app.apply_lod(lod_code);
                app.apply_debounce(profile.debounce_ms);
                app.apply_motion_sync(profile.motion_sync);
                app.apply_straight_line(profile.straight_line_correction);
                app.apply_ripple_control(profile.ripple_control);
                app.apply_ultra_long_range(profile.ultra_long_range);
                app.apply_sleep_time(profile.sleep_time_idx);
                app.apply_dpi_light(
                    profile.dpi_light_mode,
                    profile.dpi_light_brightness,
                    profile.dpi_light_speed,
                );

                for (idx, act) in profile.button_mappings.iter().enumerate() {
                    if idx < app.mouse.buttons.len() {
                        app.apply_button_mapping(idx, act);
                    }
                }

                app.set_status("Profile imported", false);
            }
            Err(e) => app.set_status(format!("Invalid profile JSON format: {e}"), true),
        },
        Err(_) => app.set_status("Profile file not found", true),
    }
}

fn summary_tile(ui: &mut Ui, label: &str, value: &str, width: f32) {
    let margin_x = 12.0_f32;
    let inner_w = (width - margin_x * 2.0).max(60.0);
    egui::Frame::none()
        .fill(COLOR_ROW_BG)
        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(38, 43, 53)))
        .rounding(Rounding::same(10.0))
        .inner_margin(Margin::symmetric(margin_x, 10.0))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_min_width(inner_w);
                ui.set_max_width(inner_w);
                ui.set_min_height(36.0);
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.label(RichText::new(label).size(11.5).color(COLOR_TEXT_MUTED));
                ui.add(
                    egui::Label::new(
                        RichText::new(value)
                            .font(font_semibold(13.0))
                            .color(COLOR_TEXT_PRIMARY),
                    )
                    .wrap(),
                );
            });
        });
}

fn feature_bool_row(ui: &mut Ui, label: &str, enabled: bool, inner_w: f32) {
    let (dot_col, text_col, state_text) = if enabled {
        (COLOR_SUCCESS, COLOR_SUCCESS, "Enabled")
    } else {
        (COLOR_TEXT_DIM, COLOR_TEXT_MUTED, "Disabled")
    };

    ui.add_space(9.0);
    ui.horizontal(|ui| {
        ui.set_min_width(inner_w);
        ui.set_max_width(inner_w);
        ui.label(RichText::new(label).size(13.0).color(COLOR_TEXT_PRIMARY));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.label(RichText::new(state_text).size(12.5).color(text_col));
            let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
            ui.painter().circle_filled(dot_rect.center(), 3.0, dot_col);
        });
    });
    ui.add_space(9.0);
}

fn card_container<R>(
    ui: &mut Ui,
    width: f32,
    border_color: Color32,
    add_contents: impl FnOnce(&mut Ui, f32) -> R,
) -> egui::Response {
    let margin = 18.0_f32;
    let inner_w = (width - margin * 2.0 - 2.0).max(160.0_f32);
    let frame = eframe::egui::Frame::none()
        .fill(COLOR_CARD_BG)
        .stroke(Stroke::new(1.0_f32, border_color))
        .rounding(Rounding::same(14.0))
        .inner_margin(Margin::same(margin));
    frame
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
    fn test_config_view_layout_at_1920() {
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
                .frame(eframe::egui::Frame::none().inner_margin(Margin {
                    left: 24.0,
                    right: 4.0,
                    top: 24.0,
                    bottom: 0.0,
                }))
                .show(ctx, |ui| {
                    eframe::egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            eframe::egui::Frame::none()
                                .inner_margin(Margin {
                                    left: 0.0,
                                    right: 20.0,
                                    top: 0.0,
                                    bottom: 12.0,
                                })
                                .show(ui, |ui| {
                                    let available_w = ui.available_width();
                                    let gap = 16.0_f32;
                                    let left_w = ((available_w - gap) * 0.58).floor();
                                    let right_w = (available_w - gap - left_w).floor();

                                    let mut r1 = Rect::NOTHING;
                                    let mut r2 = Rect::NOTHING;
                                    ui.horizontal_top(|ui| {
                                        ui.spacing_mut().item_spacing = Vec2::new(gap, 0.0);
                                        ui.allocate_ui_with_layout(
                                            Vec2::new(left_w, 0.0),
                                            Layout::top_down(Align::LEFT),
                                            |ui| {
                                                r1 = render_params_card(ui, &mut app, left_w).rect;
                                            },
                                        );
                                        ui.allocate_ui_with_layout(
                                            Vec2::new(right_w, 0.0),
                                            Layout::top_down(Align::LEFT),
                                            |ui| {
                                                r2 = render_backup_card(ui, &mut app, right_w).rect;
                                            },
                                        );
                                    });

                                    assert_eq!(r1.min.y, r2.min.y, "Left and right top cards must align at the top");
                                    assert!(r1.width() > r2.width(), "Left profile card should be wider than backup card");
                                });
                        });
                });
        });
    }

    #[test]
    fn test_config_view_fits_at_all_widths() {
        for &w in &WIDTHS {
            let mut app = AtkControlApp::new();
            let overflow = content_overflow(w, 780.0, |ui| render_config_management_view(ui, &mut app));
            assert!(overflow <= 1.0, "Config view overflows by {overflow}pt at {w}pt wide");

            app.factory_reset_modal_open = true;
            let modal_overflow =
                content_overflow(w, 780.0, |ui| render_config_management_view(ui, &mut app));
            assert!(
                modal_overflow <= 1.0,
                "Config view with factory reset modal overflows by {modal_overflow}pt at {w}pt wide"
            );
        }
    }

    #[test]
    fn test_factory_reset_resets_all_parameters() {
        let mut app = AtkControlApp::new();
        app.mouse.polling_rate = 250;
        app.mouse.stage_count = 6;
        app.mouse.active_stage = 4;
        app.mouse.stages_dpi = vec![(1200, 1400); 6];
        app.mouse.stage_colors = vec![(10, 20, 30); 6];
        app.mouse.independent_xy = vec![true; 6];
        app.mouse.lod_code = 2;
        app.mouse.debounce_ms = 15;
        app.mouse.motion_sync = false;
        app.mouse.straight_line_correction = true;
        app.mouse.ripple_control = true;
        app.mouse.ultra_long_range = true;
        app.mouse.sleep_time_idx = 6;
        app.mouse.dpi_light_mode = 2;
        app.mouse.dpi_light_brightness = 1;
        app.mouse.dpi_light_speed = 2;
        app.apply_button_mapping(4, "Vol +");
        app.factory_reset_modal_open = true;

        app.factory_reset();

        assert!(!app.factory_reset_modal_open);
        assert_eq!(app.mouse.polling_rate, 1000);
        assert_eq!(app.mouse.stage_count, 4);
        assert_eq!(app.mouse.active_stage, 1);
        assert_eq!(
            app.mouse.stages_dpi,
            vec![(400, 400), (800, 800), (1600, 1600), (3200, 3200)]
        );
        assert_eq!(
            app.mouse.stage_colors,
            vec![
                (155, 93, 229),
                (255, 255, 255),
                (0, 180, 255),
                (255, 0, 128),
            ]
        );
        assert_eq!(app.mouse.independent_xy, vec![false; 6]);
        assert_eq!(app.mouse.lod_code, 1);
        assert_eq!(app.mouse.debounce_ms, 4);
        assert!(app.mouse.motion_sync);
        assert!(!app.mouse.straight_line_correction);
        assert!(!app.mouse.ripple_control);
        assert!(!app.mouse.ultra_long_range);
        assert_eq!(app.mouse.sleep_time_idx, 1);
        assert_eq!(app.mouse.dpi_light_mode, 0);
        assert_eq!(app.mouse.dpi_light_brightness, 2);
        assert_eq!(app.mouse.dpi_light_speed, 1);
        assert_eq!(app.mouse.buttons[4].action, "Advance");
    }
}
