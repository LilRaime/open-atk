/*
 * Performance Settings View
 * - Page header: "Performance Settings" + subtitle
 * - Outer card with "Polling rate" title, subtitle, and right-aligned "Current: N Hz" pill
 * - Dynamic selectable polling rate tiles (125..1000 Hz on 1K/wired, up to 4K/8K on compatible receivers)
 */

use crate::state::AtkControlApp;
use crate::theme::{
    font_semibold, COLOR_ACCENT, COLOR_ACCENT_TILE_ACTIVE, COLOR_BORDER, COLOR_ROW_BG,
    COLOR_TEXT_MUTED, COLOR_TEXT_PRIMARY,
};
use crate::ui_kit::{card, draw_glyph, page_header, Glyph};
use eframe::egui::{
    self, Align, Align2, Color32, CursorIcon, FontId, Layout, Pos2, Rect, RichText, Rounding,
    Sense, Stroke, Ui, Vec2,
};

struct PollingOption {
    hz: u16,
    interval: &'static str,
    note: &'static str,
}

const POLLING_OPTIONS: [PollingOption; 7] = [
    PollingOption {
        hz: 125,
        interval: "Every 8 ms",
        note: "Longest delay, least battery use",
    },
    PollingOption {
        hz: 250,
        interval: "Every 4 ms",
        note: "Balanced for everyday use",
    },
    PollingOption {
        hz: 500,
        interval: "Every 2 ms",
        note: "Low latency",
    },
    PollingOption {
        hz: 1000,
        interval: "Every 1 ms",
        note: "Competitive standard",
    },
    PollingOption {
        hz: 2000,
        interval: "Every 0.5 ms",
        note: "High-speed wireless receiver",
    },
    PollingOption {
        hz: 4000,
        interval: "Every 0.25 ms",
        note: "Ultra-low latency, higher battery draw",
    },
    PollingOption {
        hz: 8000,
        interval: "Every 0.125 ms",
        note: "Maximum responsiveness, highest battery draw",
    },
];

pub fn render_performance_view(ui: &mut Ui, app: &mut AtkControlApp) {
    page_header(
        ui,
        "Performance Settings",
        "Receiver polling frequency.",
        |_ui| {},
    );

    let current_hz = app.mouse.polling_rate;
    let real_max_hz = atk_device::DeviceScanner::max_polling_rate_hz(
        app.mouse.mode,
        app.mouse.product_id,
        &app.mouse.model_name,
        current_hz,
    );
    let max_hz = app
        .preview
        .polling_ceiling
        .map(|p| p.max(real_max_hz))
        .unwrap_or(real_max_hz);
    let visible_options: Vec<&PollingOption> =
        POLLING_OPTIONS.iter().filter(|o| o.hz <= max_hz).collect();
    let subtitle = if app
        .preview
        .polling_ceiling
        .is_some_and(|p| p > real_max_hz)
    {
        format!(
            "Preview mode (up to {} Hz) — rates above {} Hz are visual preview only.",
            max_hz, real_max_hz
        )
    } else if max_hz > 1000 {
        format!(
            "A higher rate lowers latency at the cost of battery life. Up to {} Hz supported on this receiver.",
            max_hz
        )
    } else {
        "A higher rate lowers latency. 1000 Hz is the standard for competitive play.".to_string()
    };
    let mut selected_hz = None;

    card(ui, |ui| {
        let inner_w = ui.available_width();

        /* Top row: Polling rate heading on the left, fixed-height Current pill on the right */
        let prefix_galley = ui.painter().layout_no_wrap(
            "Current: ".to_string(),
            FontId::proportional(12.5),
            COLOR_TEXT_MUTED,
        );
        let value_galley = ui.painter().layout_no_wrap(
            format!("{} Hz", current_hz),
            font_semibold(12.5),
            COLOR_TEXT_PRIMARY,
        );
        let pill_w = (prefix_galley.size().x + value_galley.size().x + 24.0).ceil();
        let pill_h = 28.0_f32;
        let row_gap = 12.0_f32;
        let left_w = (inner_w - pill_w - row_gap).max(160.0);

        ui.horizontal_top(|ui| {
            ui.set_min_width(inner_w);
            ui.set_max_width(inner_w);
            ui.spacing_mut().item_spacing.x = row_gap;

            ui.allocate_ui_with_layout(
                Vec2::new(left_w, 0.0),
                Layout::top_down(Align::LEFT),
                |ui| {
                    ui.set_min_width(left_w);
                    ui.set_max_width(left_w);
                    ui.spacing_mut().item_spacing.y = 4.0;
                    ui.label(RichText::new("Polling rate").font(font_semibold(15.5)).color(COLOR_TEXT_PRIMARY));
                    ui.add(
                        egui::Label::new(
                            RichText::new(subtitle)
                                .size(13.0)
                                .color(COLOR_TEXT_MUTED),
                        )
                        .wrap(),
                    );
                },
            );

            let (pill_rect, _) = ui.allocate_exact_size(Vec2::new(pill_w, pill_h), Sense::hover());
            ui.painter().rect(
                pill_rect,
                Rounding::same(8.0),
                COLOR_ROW_BG,
                Stroke::new(1.0_f32, COLOR_BORDER),
            );
            let text_x = pill_rect.left() + 12.0;
            let text_y = pill_rect.center().y - prefix_galley.size().y * 0.5;
            let val_x = text_x + prefix_galley.size().x;
            let val_y = pill_rect.center().y - value_galley.size().y * 0.5;
            ui.painter().galley(Pos2::new(text_x, text_y), prefix_galley, COLOR_TEXT_MUTED);
            ui.painter().galley(Pos2::new(val_x, val_y), value_galley, COLOR_TEXT_PRIMARY);
        });

        ui.add_space(18.0);

        /* 4x1 on 1K, balanced 3x2 on 4K (6 tiles), 4+3 on 8K (7 tiles), 2 columns when narrow */
        let cols = if inner_w < 560.0 {
            2
        } else if visible_options.len() == 6 {
            3
        } else {
            4
        };
        let gap = 12.0_f32;
        let tile_w = ((inner_w - gap * (cols as f32 - 1.0)) / cols as f32).floor();

        for (row_idx, chunk) in visible_options.chunks(cols).enumerate() {
            if row_idx > 0 {
                ui.add_space(gap);
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(gap, 0.0);
                for opt in chunk {
                    if render_polling_tile(ui, opt, current_hz == opt.hz, tile_w).0 {
                        selected_hz = Some(opt.hz);
                    }
                }
            });
        }
    });

    if let Some(hz) = selected_hz {
        if hz > real_max_hz {
            app.mouse.polling_rate = hz;
            app.set_info(format!("Preview only: {} Hz requires a 4K/8K receiver", hz));
        } else {
            app.apply_polling(hz);
        }
    }
}

fn render_polling_tile(ui: &mut Ui, opt: &PollingOption, is_active: bool, width: f32) -> (bool, Rect) {
    let tile_h = 116.0_f32;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, tile_h), Sense::click());
    let hovered = resp.hovered();

    let (fill, stroke) = if is_active {
        (COLOR_ACCENT_TILE_ACTIVE, Stroke::new(1.5_f32, COLOR_ACCENT))
    } else if hovered {
        (
            Color32::from_rgb(38, 43, 52),
            Stroke::new(1.0_f32, Color32::from_rgb(66, 73, 86)),
        )
    } else {
        (COLOR_ROW_BG, Stroke::new(1.0_f32, COLOR_BORDER))
    };

    let painter = ui.painter();
    painter.rect(rect, Rounding::same(12.0), fill, stroke);

    /* Top-right checkmark on the active tile */
    if is_active {
        let check_rect = Rect::from_center_size(
            Pos2::new(rect.right() - 22.0, rect.top() + 26.0),
            Vec2::splat(16.0),
        );
        draw_glyph(painter, check_rect, Glyph::Check, COLOR_TEXT_PRIMARY);
    }

    /* Big Hz value + small "Hz" unit */
    let num_str = opt.hz.to_string();
    let num_font = font_semibold(24.0);
    let num_w = painter
        .layout_no_wrap(num_str.clone(), num_font.clone(), COLOR_TEXT_PRIMARY)
        .size()
        .x;
    painter.text(
        Pos2::new(rect.left() + 16.0, rect.top() + 26.0),
        Align2::LEFT_CENTER,
        num_str,
        num_font,
        COLOR_TEXT_PRIMARY,
    );
    painter.text(
        Pos2::new(rect.left() + 16.0 + num_w + 4.0, rect.top() + 30.0),
        Align2::LEFT_CENTER,
        "Hz",
        FontId::proportional(12.5),
        COLOR_TEXT_MUTED,
    );

    /* Interval line */
    painter.text(
        Pos2::new(rect.left() + 16.0, rect.top() + 54.0),
        Align2::LEFT_CENTER,
        opt.interval,
        FontId::proportional(12.5),
        Color32::from_rgb(200, 206, 216),
    );

    /* Wrapped description painted directly inside the tile without mutating parent cursor */
    let note_rect = Rect::from_min_max(
        Pos2::new(rect.left() + 16.0, rect.top() + 68.0),
        Pos2::new(rect.right() - 14.0, rect.bottom() - 10.0),
    );
    let note_galley = painter.layout(
        opt.note.to_string(),
        FontId::proportional(11.5),
        COLOR_TEXT_MUTED,
        note_rect.width(),
    );
    painter.galley(note_rect.min, note_galley, COLOR_TEXT_MUTED);

    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    (resp.clicked(), rect)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui_kit::test_support::content_overflow;

    const WIDTHS: [f32; 3] = [852.0, 1008.0, 1670.0];

    #[test]
    fn test_performance_view_fits_at_all_widths() {
        for &w in &WIDTHS {
            let mut app = AtkControlApp::new();
            let overflow = content_overflow(w, 780.0, |ui| render_performance_view(ui, &mut app));
            assert!(
                overflow <= 1.0,
                "Performance view overflows by {overflow}pt at {w}pt wide"
            );
        }
    }

    #[test]
    fn test_performance_view_height_stays_compact() {
        use eframe::egui::Margin;

        let ctx = eframe::egui::Context::default();
        crate::theme::setup_custom_theme(&ctx);
        let mut app = AtkControlApp::new();
        let mut rendered_h = 0.0_f32;

        for _ in 0..2 {
            let raw_input = eframe::egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1008.0, 780.0))),
                ..Default::default()
            };
            let _ = ctx.run(raw_input, |ctx| {
                eframe::egui::SidePanel::left("test_sidebar")
                    .exact_width(250.0)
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
                                        render_performance_view(ui, &mut app);
                                        rendered_h = ui.min_rect().height();
                                    });
                            });
                    });
            });
        }
        assert!(
            rendered_h > 150.0 && rendered_h < 340.0,
            "Performance view stretched unexpectedly: height = {rendered_h}"
        );
    }

    #[test]
    fn test_polling_tiles_do_not_overlap() {
        let ctx = eframe::egui::Context::default();
        crate::theme::setup_custom_theme(&ctx);
        let raw_input = eframe::egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1008.0, 780.0))),
            ..Default::default()
        };

        let gap = 12.0_f32;
        let tile_w = 180.0_f32;
        let mut rects = Vec::new();

        let _ = ctx.run(raw_input, |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(gap, 0.0);
                    for opt in &POLLING_OPTIONS[..4] {
                        let (_, r) = render_polling_tile(ui, opt, opt.hz == 1000, tile_w);
                        rects.push(r);
                    }
                });
            });
        });

        assert_eq!(rects.len(), 4);
        for i in 0..3 {
            assert!(
                rects[i + 1].left() >= rects[i].right() + gap - 0.5,
                "Tile {} overlapped tile {}: {:?} vs {:?}",
                i + 1,
                i,
                rects[i + 1],
                rects[i]
            );
        }
        let span = rects[3].right() - rects[0].left();
        let expected_span = tile_w * 4.0 + gap * 3.0;
        assert!(
            (span - expected_span).abs() <= 1.0,
            "Unexpected 4-tile row span: {span} vs {expected_span}"
        );
    }

    #[test]
    fn test_performance_view_fits_with_4k_and_8k_receivers() {
        let cases = [
            (0xF58D_u16, "VXE R1 PRO MAX", 4000_u16),
            (0x1040_u16, "ATK MAD R MAJOR", 8000_u16),
        ];
        for (pid, model, hz) in cases {
            for &w in &WIDTHS {
                let mut app = AtkControlApp::new();
                app.mouse.mode = atk_device::ConnectionMode::WirelessDongle;
                app.mouse.product_id = pid;
                app.mouse.model_name = model.to_string();
                app.mouse.polling_rate = hz;
                let overflow =
                    content_overflow(w, 780.0, |ui| render_performance_view(ui, &mut app));
                assert!(
                    overflow <= 1.0,
                    "Performance view ({hz} Hz, {pid:#06X}) overflows by {overflow}pt at {w}pt wide"
                );
            }
        }
    }
}
