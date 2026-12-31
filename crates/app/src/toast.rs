/*
 * Floating Toast Notifications
 * Renders bottom-center overlay notifications above the footer without shifting layout.
 * Variants match the dark-grey design system: Success, Success + Undo, Info, and persistent Error.
 */

use crate::state::AtkControlApp;
use crate::theme::{
    font_semibold, COLOR_BORDER, COLOR_DANGER, COLOR_INFO, COLOR_ROW_BG, COLOR_SUCCESS,
    COLOR_TEXT_MUTED, COLOR_TEXT_PRIMARY,
};
use crate::ui_kit::{draw_glyph, Glyph};
use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontId, Pos2, Rect, Rounding, Sense, Stroke, Vec2,
};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ToastKind {
    Success,
    Info,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ToastUndo {
    RestoreButtons(Vec<String>),
}

#[derive(Clone, Debug)]
pub struct ToastMessage {
    pub text: String,
    pub kind: ToastKind,
    pub created_at: Instant,
    pub duration: Option<Duration>,
    pub undo: Option<ToastUndo>,
}

impl ToastMessage {
    pub fn new(text: String, kind: ToastKind, undo: Option<ToastUndo>) -> Self {
        let duration = match kind {
            ToastKind::Error => Some(Duration::from_secs(4)),
            ToastKind::Success | ToastKind::Info => {
                if text.contains("http") {
                    Some(Duration::from_secs(6))
                } else if undo.is_some() {
                    Some(Duration::from_secs(4))
                } else {
                    Some(Duration::from_secs(3))
                }
            }
        };

        Self {
            text,
            kind,
            created_at: Instant::now(),
            duration,
            undo,
        }
    }

    pub fn remaining_fraction(&self) -> Option<f32> {
        let dur = self.duration?;
        let total = dur.as_secs_f32().max(0.001);
        let frac = 1.0 - (self.created_at.elapsed().as_secs_f32() / total);
        Some(frac.clamp(0.0, 1.0))
    }

    pub fn is_expired(&self) -> bool {
        self.duration
            .is_some_and(|dur| self.created_at.elapsed() >= dur)
    }
}

/* Paints either the Info ("i") or Error ("!") vector icon inside the circular badge */
fn draw_badge_mark(painter: &egui::Painter, center: Pos2, kind: ToastKind, color: Color32) {
    match kind {
        ToastKind::Success => {
            let icon_rect = Rect::from_center_size(center, Vec2::splat(13.0));
            draw_glyph(painter, icon_rect, Glyph::Check, color);
        }
        ToastKind::Info => {
            painter.circle_filled(Pos2::new(center.x, center.y - 3.6), 1.1, color);
            painter.line_segment(
                [Pos2::new(center.x, center.y - 0.8), Pos2::new(center.x, center.y + 4.2)],
                Stroke::new(1.5_f32, color),
            );
        }
        ToastKind::Error => {
            painter.line_segment(
                [Pos2::new(center.x, center.y - 4.2), Pos2::new(center.x, center.y + 1.0)],
                Stroke::new(1.6_f32, color),
            );
            painter.circle_filled(Pos2::new(center.x, center.y + 3.8), 1.1, color);
        }
    }
}

/* Renders at most one floating toast centered above the footer over `canvas_rect`. Returns its rect when visible. */
pub fn render_toast_overlay(
    ctx: &egui::Context,
    app: &mut AtkControlApp,
    canvas_rect: Rect,
) -> Option<Rect> {
    let (text, kind, progress, has_undo) = {
        let toast = app.toast.as_ref()?;
        if toast.is_expired() {
            app.toast = None;
            return None;
        }
        (
            toast.text.clone(),
            toast.kind,
            toast.remaining_fraction(),
            toast.undo.is_some(),
        )
    };

    if canvas_rect.width() < 120.0 || canvas_rect.height() < 60.0 {
        return None;
    }

    let font = FontId::proportional(13.0);
    let undo_font = font_semibold(13.0);
    let url_parts = text.find("https://").map(|idx| {
        let (prefix, full_url) = text.split_at(idx);
        let display_url = full_url.strip_prefix("https://").unwrap_or(full_url);
        (prefix, full_url, display_url)
    });

    let right_extra = if has_undo {
        88.0_f32
    } else if kind == ToastKind::Error {
        36.0_f32
    } else {
        16.0_f32
    };
    let left_prefix_w = 12.0_f32 + 22.0_f32 + 10.0_f32;
    let max_w = (canvas_rect.width() - 48.0).clamp(200.0, 520.0);
    let min_w = 180.0_f32.min(max_w);

    let (raw_text_w, prefix_w, url_w) = if let Some((prefix, _, display_url)) = url_parts {
        ctx.fonts(|f| {
            let pw = f
                .layout_no_wrap(prefix.to_string(), font.clone(), COLOR_TEXT_PRIMARY)
                .size()
                .x;
            let uw = f
                .layout_no_wrap(display_url.to_string(), font.clone(), COLOR_INFO)
                .size()
                .x;
            (pw + uw, pw, uw)
        })
    } else {
        let w = ctx.fonts(|f| {
            f.layout_no_wrap(text.clone(), font.clone(), COLOR_TEXT_PRIMARY)
                .size()
                .x
        });
        (w, 0.0, 0.0)
    };

    let desired_w = (left_prefix_w + raw_text_w + right_extra).clamp(min_w, max_w);
    let avail_text_w = (desired_w - left_prefix_w - right_extra).max(100.0);
    let stack_url = url_parts.is_some() && (prefix_w + url_w > avail_text_w);

    let wrapped_galley = ctx.fonts(|f| {
        f.layout(text.clone(), font.clone(), COLOR_TEXT_PRIMARY, avail_text_w)
    });
    let line_h = wrapped_galley.size().y.clamp(16.0, 20.0);
    let body_h = if stack_url {
        line_h * 2.0 + 2.0
    } else {
        wrapped_galley.size().y
    };
    let toast_h = (body_h + 20.0).max(40.0);

    let toast_rect = Rect::from_min_size(
        Pos2::new(
            (canvas_rect.center().x - desired_w * 0.5).floor(),
            (canvas_rect.bottom() - 16.0 - toast_h).floor(),
        ),
        Vec2::new(desired_w, toast_h),
    );

    let (card_fill, card_stroke, badge_fill, badge_fg, progress_color) = match kind {
        ToastKind::Success => (
            COLOR_ROW_BG,
            Stroke::new(1.0_f32, COLOR_BORDER),
            Color32::from_rgb(38, 52, 43),
            COLOR_SUCCESS,
            Color32::from_rgba_unmultiplied(156, 197, 154, 185),
        ),
        ToastKind::Info => (
            COLOR_ROW_BG,
            Stroke::new(1.0_f32, COLOR_BORDER),
            Color32::from_rgb(44, 49, 58),
            COLOR_TEXT_MUTED,
            Color32::from_rgba_unmultiplied(138, 147, 163, 185),
        ),
        ToastKind::Error => (
            Color32::from_rgb(35, 25, 29),
            Stroke::new(1.0_f32, Color32::from_rgb(108, 54, 62)),
            Color32::from_rgb(66, 36, 41),
            COLOR_DANGER,
            Color32::from_rgba_unmultiplied(217, 154, 154, 175),
        ),
    };

    let mut undo_clicked = false;
    let mut close_clicked = false;
    let mut open_url: Option<String> = None;

    egui::Area::new(egui::Id::new("floating_toast_overlay"))
        .order(egui::Order::Foreground)
        .fixed_pos(toast_rect.min)
        .interactable(true)
        .show(ctx, |ui| {
            let (rect, _) = ui.allocate_exact_size(toast_rect.size(), Sense::hover());
            let painter = ui.painter();

            /* Soft ambient shadow and toast surface */
            painter.rect_filled(
                rect.expand(3.0),
                Rounding::same(13.0),
                Color32::from_rgba_unmultiplied(0, 0, 0, 95),
            );
            painter.rect(rect, Rounding::same(10.0), card_fill, card_stroke);

            /* Left circular status icon */
            let badge_center = Pos2::new(rect.left() + 12.0 + 11.0, rect.center().y);
            painter.circle_filled(badge_center, 11.0, badge_fill);
            draw_badge_mark(painter, badge_center, kind, badge_fg);

            /* Message body (with clickable URL support when present) */
            let text_left = rect.left() + left_prefix_w;
            if let Some((prefix, url, display_url)) = url_parts {
                let prefix_galley =
                    painter.layout_no_wrap(prefix.to_string(), font.clone(), COLOR_TEXT_PRIMARY);
                let url_galley_probe =
                    painter.layout_no_wrap(display_url.to_string(), font.clone(), COLOR_INFO);
                let url_size = url_galley_probe.size();
                let (prefix_pos, url_pos, url_hit) = if stack_url {
                    let top_y = rect.center().y - (prefix_galley.size().y + url_size.y + 2.0) * 0.5;
                    let p_pos = Pos2::new(text_left, top_y);
                    let u_pos = Pos2::new(text_left, top_y + prefix_galley.size().y + 2.0);
                    let u_hit = Rect::from_min_size(
                        u_pos,
                        Vec2::new(url_size.x.min(avail_text_w).max(20.0), url_size.y + 4.0),
                    );
                    (p_pos, u_pos, u_hit)
                } else {
                    let text_y = rect.center().y - prefix_galley.size().y * 0.5;
                    let p_pos = Pos2::new(text_left, text_y);
                    let u_pos = Pos2::new(text_left + prefix_galley.size().x, text_y);
                    let u_hit = Rect::from_min_size(
                        Pos2::new(u_pos.x, rect.top() + 4.0),
                        Vec2::new(
                            url_size.x.min(avail_text_w - prefix_galley.size().x).max(20.0),
                            rect.height() - 8.0,
                        ),
                    );
                    (p_pos, u_pos, u_hit)
                };

                painter.galley(prefix_pos, prefix_galley, COLOR_TEXT_PRIMARY);

                let url_resp = ui.interact(
                    url_hit,
                    egui::Id::new("toast_link_action"),
                    Sense::click(),
                );
                let link_col = if url_resp.hovered() {
                    COLOR_TEXT_PRIMARY
                } else {
                    COLOR_INFO
                };
                let url_galley = painter.layout(
                    display_url.to_string(),
                    font.clone(),
                    link_col,
                    avail_text_w,
                );
                let rendered_url_w = url_galley.size().x;
                let rendered_url_h = url_galley.size().y;
                painter.galley(url_pos, url_galley, link_col);
                let underline_y = url_pos.y + rendered_url_h - 1.0;
                painter.line_segment(
                    [
                        Pos2::new(url_pos.x, underline_y),
                        Pos2::new(url_pos.x + rendered_url_w, underline_y),
                    ],
                    Stroke::new(1.0_f32, link_col),
                );
                if url_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if url_resp.clicked() {
                    open_url = Some(url.to_string());
                }
            } else {
                let text_y = rect.center().y - wrapped_galley.size().y * 0.5;
                painter.galley(
                    Pos2::new(text_left, text_y),
                    wrapped_galley,
                    COLOR_TEXT_PRIMARY,
                );
            }

            /* Optional right-hand Undo button */
            if has_undo {
                let undo_rect = Rect::from_min_max(
                    Pos2::new(rect.right() - 56.0, rect.top() + 5.0),
                    Pos2::new(rect.right() - 12.0, rect.bottom() - 5.0),
                );
                let undo_resp = ui.interact(
                    undo_rect,
                    egui::Id::new("toast_undo_btn"),
                    Sense::click(),
                );
                let undo_col = if undo_resp.hovered() {
                    Color32::WHITE
                } else {
                    COLOR_TEXT_PRIMARY
                };
                painter.text(
                    undo_rect.center(),
                    Align2::CENTER_CENTER,
                    "Undo",
                    undo_font,
                    undo_col,
                );
                if undo_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if undo_resp.clicked() {
                    undo_clicked = true;
                }
            } else if kind == ToastKind::Error {
                /* Persistent Error toast close ("x") button */
                let close_rect = Rect::from_center_size(
                    Pos2::new(rect.right() - 18.0, rect.center().y),
                    Vec2::splat(22.0),
                );
                let close_resp = ui.interact(
                    close_rect,
                    egui::Id::new("toast_close_btn"),
                    Sense::click(),
                );
                let close_col = if close_resp.hovered() {
                    COLOR_TEXT_PRIMARY
                } else {
                    COLOR_TEXT_MUTED
                };
                draw_glyph(
                    painter,
                    Rect::from_center_size(close_rect.center(), Vec2::splat(11.0)),
                    Glyph::Close,
                    close_col,
                );
                if close_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if close_resp.clicked() {
                    close_clicked = true;
                }
            }

            /* Shrinking bottom countdown bar for auto-dismissing toasts */
            if let Some(frac) = progress {
                if frac > 0.0 {
                    let bar_left = rect.left() + 8.0;
                    let bar_w = (rect.width() - 16.0).max(0.0) * frac;
                    let bar_rect = Rect::from_min_max(
                        Pos2::new(bar_left, rect.bottom() - 2.0),
                        Pos2::new(bar_left + bar_w, rect.bottom()),
                    );
                    painter.rect_filled(bar_rect, Rounding::same(1.0), progress_color);
                }
            }
        });

    if let Some(url) = open_url {
        ctx.open_url(egui::OpenUrl::new_tab(url));
    }
    if undo_clicked {
        if let Some(undo) = app.toast.take().and_then(|t| t.undo) {
            app.apply_toast_undo(undo);
        }
    } else if close_clicked {
        app.toast = None;
    }

    Some(toast_rect)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::setup_custom_theme;

    fn run_toast_frame(
        app: &mut AtkControlApp,
        screen_w: f32,
        screen_h: f32,
    ) -> (Option<Rect>, Rect) {
        let ctx = egui::Context::default();
        setup_custom_theme(&ctx);

        let mut toast_rect = None;
        let mut measured_canvas = Rect::NOTHING;
        for _ in 0..2 {
            let raw_input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(screen_w, screen_h))),
                ..Default::default()
            };
            let _ = ctx.run(raw_input, |ctx| {
                let side_right = egui::SidePanel::left("test_sidebar")
                    .resizable(false)
                    .exact_width(250.0)
                    .show(ctx, |ui| {
                        ui.allocate_space(Vec2::new(220.0, 20.0));
                    })
                    .response
                    .rect
                    .right();
                let footer_top = egui::TopBottomPanel::bottom("test_footer")
                    .show(ctx, |ui| {
                        ui.label("Unofficial Community Suite");
                    })
                    .response
                    .rect
                    .top();
                egui::CentralPanel::default().show(ctx, |_| {});
                let screen = ctx.screen_rect();
                let canvas = Rect::from_min_max(
                    Pos2::new(side_right, screen.top()),
                    Pos2::new(screen.right(), footer_top),
                );
                measured_canvas = canvas;
                toast_rect = render_toast_overlay(ctx, app, canvas);
            });
        }
        (toast_rect, measured_canvas)
    }

    #[test]
    fn test_toast_variants_fit_inside_canvas() {
        let mut app = AtkControlApp::new();
        app.set_status("Mouse color set to White", false);
        let (r_success, c1) = run_toast_frame(&mut app, 1200.0, 780.0);
        let r_success = r_success.expect("success toast visible");
        assert!(
            r_success.width() < 280.0
                && r_success.left() >= c1.left()
                && r_success.right() <= c1.right()
                && r_success.bottom() <= c1.bottom(),
            "success toast {r_success:?} outside canvas {c1:?}"
        );

        app.restore_defaults();
        let (r_undo, c2) = run_toast_frame(&mut app, 1200.0, 780.0);
        let r_undo = r_undo.expect("undo toast visible");
        assert!(
            r_undo.width() >= 180.0
                && r_undo.width() <= 420.0
                && r_undo.left() >= c2.left()
                && r_undo.right() <= c2.right()
                && r_undo.bottom() <= c2.bottom(),
            "undo toast {r_undo:?} outside canvas {c2:?}"
        );

        app.set_info("Profile saved to open_atk_profile.json");
        let (r_info, c3) = run_toast_frame(&mut app, 1200.0, 780.0);
        let r_info = r_info.expect("info toast visible");
        assert!(
            r_info.left() >= c3.left()
                && r_info.right() <= c3.right()
                && r_info.bottom() <= c3.bottom(),
            "info toast {r_info:?} outside canvas {c3:?}"
        );

        app.set_status("Can't reach the mouse. Check the receiver.", true);
        let (r_err, c4) = run_toast_frame(&mut app, 1200.0, 780.0);
        let r_err = r_err.expect("error toast visible");
        assert!(
            r_err.left() >= c4.left()
                && r_err.right() <= c4.right()
                && r_err.bottom() <= c4.bottom(),
            "error toast {r_err:?} outside canvas {c4:?}"
        );

        app.set_info("Report issues: https://github.com/LilRaime/open-atk");
        let (r_url, c5) = run_toast_frame(&mut app, 1200.0, 780.0);
        let r_url = r_url.expect("url toast visible");
        assert!(
            r_url.left() >= c5.left()
                && r_url.right() <= c5.right()
                && r_url.bottom() <= c5.bottom(),
            "url toast {r_url:?} outside canvas {c5:?}"
        );
    }

    #[test]
    fn test_toast_durations() {
        let err = ToastMessage::new("Disconnected".to_string(), ToastKind::Error, None);
        assert_eq!(err.duration, Some(Duration::from_secs(4)));
        assert!(err.remaining_fraction().is_some());
        assert!(!err.is_expired());

        let ok = ToastMessage::new("Saved".to_string(), ToastKind::Success, None);
        assert_eq!(ok.duration, Some(Duration::from_secs(3)));
        assert!(ok.remaining_fraction().is_some());

        let url = ToastMessage::new(
            "Report issues: https://github.com/LilRaime/open-atk".to_string(),
            ToastKind::Info,
            None,
        );
        assert_eq!(url.duration, Some(Duration::from_secs(6)));
    }

    #[test]
    fn test_restore_defaults_undo_restores_bindings() {
        let mut app = AtkControlApp::new();
        app.apply_button_mapping(4, "Vol +");
        assert_eq!(app.mouse.buttons[4].action, "Vol +");

        app.restore_defaults();
        assert_eq!(app.mouse.buttons[4].action, "Advance");
        let undo = app
            .toast
            .as_ref()
            .and_then(|t| t.undo.clone())
            .expect("restore_defaults should attach Undo");
        app.apply_toast_undo(undo);
        assert_eq!(app.mouse.buttons[4].action, "Vol +");
    }
}
