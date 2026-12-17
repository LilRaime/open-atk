/* Sidebar view rendering for OpenATK (monochrome dark-grey reference layout) */

use crate::device_selector::render_device_selector_panel;
use crate::icons::{draw_icon, IconType};
use crate::state::{AtkControlApp, NavItem};
use crate::theme::{
    font_semibold, COLOR_ACCENT, COLOR_BG_SIDEBAR, COLOR_BORDER, COLOR_CARD_BG, COLOR_DANGER,
    COLOR_ON_ACCENT, COLOR_ROW_BG, COLOR_SUCCESS, COLOR_TEXT_DIM, COLOR_TEXT_MUTED,
    COLOR_TEXT_PRIMARY,
};
use eframe::egui::{
    Align2, Color32, CursorIcon, FontId, Pos2, Rect, RichText, Rounding, Sense, Stroke, Ui, Vec2,
};

/* Resolved display attributes for the sidebar header card across all connection/battery states */
#[derive(Clone, Debug, PartialEq, Eq)]
struct HeaderStatus {
    bat_color: Color32,
    bat_pct: u8,
    charging: bool,
    pct_text: String,
    pct_color: Color32,
    conn_icon: Option<IconType>,
    conn_label: &'static str,
    conn_label_color: Color32,
}

impl HeaderStatus {
    fn from_device(
        connected: bool,
        bat_pct: u8,
        is_charging: bool,
        mode: atk_device::ConnectionMode,
    ) -> Self {
        if !connected {
            return Self {
                bat_color: COLOR_TEXT_DIM,
                bat_pct: 0,
                charging: false,
                pct_text: "--%".to_string(),
                pct_color: COLOR_TEXT_DIM,
                conn_icon: None,
                conn_label: "Disconnected",
                conn_label_color: COLOR_TEXT_DIM,
            };
        }

        let neutral_bat = Color32::from_rgb(200, 204, 212);
        let is_wired = mode == atk_device::ConnectionMode::Wired;
        let is_actively_charging = (is_charging || is_wired) && bat_pct < 100;
        let is_low = !is_actively_charging && bat_pct > 0 && bat_pct < 20;

        let (conn_icon, mode_label) = match mode {
            atk_device::ConnectionMode::Wired => (IconType::Cable, "Wired"),
            atk_device::ConnectionMode::Bluetooth => (IconType::Bluetooth, "Bluetooth"),
            _ => (IconType::Wireless, "2.4 GHz"),
        };

        if is_actively_charging {
            Self {
                bat_color: COLOR_SUCCESS,
                bat_pct,
                charging: true,
                pct_text: format!("{}%", bat_pct),
                pct_color: COLOR_TEXT_PRIMARY,
                conn_icon: Some(conn_icon),
                conn_label: "Charging",
                conn_label_color: COLOR_SUCCESS,
            }
        } else if is_low {
            Self {
                bat_color: COLOR_DANGER,
                bat_pct,
                charging: false,
                pct_text: format!("{}%", bat_pct),
                pct_color: COLOR_DANGER,
                conn_icon: Some(conn_icon),
                conn_label: mode_label,
                conn_label_color: COLOR_TEXT_MUTED,
            }
        } else {
            Self {
                bat_color: neutral_bat,
                bat_pct,
                charging: false,
                pct_text: format!("{}%", bat_pct),
                pct_color: COLOR_TEXT_PRIMARY,
                conn_icon: Some(conn_icon),
                conn_label: mode_label,
                conn_label_color: COLOR_TEXT_MUTED,
            }
        }
    }
}

/* Renders all top and middle sidebar content (header status card, device selector, nav items) */
pub fn render_sidebar_content(ui: &mut Ui, app: &mut AtkControlApp) {
    ui.spacing_mut().item_spacing = Vec2::new(0.0, 2.0);

    let (bat_pct, is_chg, mode) =
        if let Some(entry) = app.device_list.get(app.selected_device_idx) {
            (
                if entry.battery_pct > 0 {
                    entry.battery_pct
                } else {
                    app.mouse.battery_pct
                },
                entry.is_charging
                    || app.mouse.is_charging
                    || entry.mode == atk_device::ConnectionMode::Wired,
                entry.mode,
            )
        } else {
            (
                app.mouse.battery_pct,
                app.mouse.is_charging || app.mouse.mode == atk_device::ConnectionMode::Wired,
                app.mouse.mode,
            )
        };
    let status = HeaderStatus::from_device(app.connected, bat_pct, is_chg, mode);

    /* 1. Unified Sidebar Header: calm battery + connection telemetry line over bold model name */
    let total_w = ui.available_width();
    let (header_rect, header_resp) =
        ui.allocate_exact_size(Vec2::new(total_w, 56.0), Sense::click());
    let header_hover = header_resp.hovered();
    let painter = ui.painter();

    if header_hover {
        painter.rect_filled(header_rect, Rounding::same(8.0), COLOR_CARD_BG);
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    let left_x = header_rect.min.x + 2.0;
    let top_y = header_rect.min.y + 13.0;

    /* Battery Icon */
    let bat_rect = Rect::from_center_size(Pos2::new(left_x + 9.0, top_y), Vec2::new(18.0, 10.5));
    draw_icon(
        painter,
        bat_rect,
        IconType::Battery {
            pct: status.bat_pct,
            charging: status.charging,
        },
        status.bat_color,
    );

    /* Battery percentage text */
    let pct_x = bat_rect.max.x + 6.0;
    let pct_font = font_semibold(13.0);
    let pct_w = painter
        .layout_no_wrap(status.pct_text.clone(), pct_font.clone(), status.pct_color)
        .size()
        .x;
    painter.text(
        Pos2::new(pct_x, top_y),
        Align2::LEFT_CENTER,
        &status.pct_text,
        pct_font,
        status.pct_color,
    );

    /* Connection Mode Icon & Label */
    let conn_label_x = if let Some(icon) = status.conn_icon {
        let conn_rect = Rect::from_center_size(
            Pos2::new(pct_x + pct_w + 18.5, top_y),
            Vec2::new(13.0, 13.0),
        );
        draw_icon(painter, conn_rect, icon, COLOR_TEXT_MUTED);
        conn_rect.max.x + 5.0
    } else {
        pct_x + pct_w + 12.0
    };
    painter.text(
        Pos2::new(conn_label_x, top_y),
        Align2::LEFT_CENTER,
        status.conn_label,
        FontId::proportional(12.5),
        status.conn_label_color,
    );

    /* Active Device Name (bold uppercase, clickable card toggles device list) */
    let dev_title = if app.connected {
        app.active_device_name().to_uppercase()
    } else {
        "NO DEVICE CONNECTED".to_string()
    };
    let dev_color = if app.connected {
        COLOR_TEXT_PRIMARY
    } else {
        COLOR_TEXT_MUTED
    };
    let text_clip_rect = Rect::from_min_max(
        Pos2::new(left_x, header_rect.min.y + 26.0),
        Pos2::new(header_rect.max.x - 4.0, header_rect.max.y - 2.0),
    );
    painter.with_clip_rect(text_clip_rect).text(
        Pos2::new(left_x, header_rect.min.y + 39.0),
        Align2::LEFT_CENTER,
        dev_title,
        font_semibold(15.0),
        dev_color,
    );

    if header_resp.clicked() {
        app.device_selector_open = !app.device_selector_open;
    }

    /* 2. Device Selection List */
    if app.device_selector_open {
        ui.add_space(10.0);
        render_device_selector_panel(ui, app);
        ui.add_space(8.0);
    } else {
        ui.add_space(10.0);
    }

    /* 3. Section header: "MOUSE CONFIGURATION" */
    ui.label(
        RichText::new("MOUSE CONFIGURATION")
            .font(font_semibold(11.0))
            .color(COLOR_TEXT_DIM),
    );
    ui.add_space(6.0);

    /* 4. Navigation Items */
    sidebar_item(
        ui,
        "Key change",
        IconType::Mouse,
        NavItem::KeyChange,
        &mut app.active_nav,
    );
    sidebar_item(
        ui,
        "Macros",
        IconType::Macro,
        NavItem::MacroSettings,
        &mut app.active_nav,
    );
    sidebar_item(
        ui,
        "DPI",
        IconType::Dpi,
        NavItem::DpiSettings,
        &mut app.active_nav,
    );
    sidebar_item(
        ui,
        "Performance",
        IconType::Performance,
        NavItem::PerformanceSettings,
        &mut app.active_nav,
    );
    sidebar_item(
        ui,
        "Parameters",
        IconType::Parameters,
        NavItem::ParameterSettings,
        &mut app.active_nav,
    );
    sidebar_item(
        ui,
        "Configuration",
        IconType::Config,
        NavItem::ConfigManagement,
        &mut app.active_nav,
    );
    sidebar_item(
        ui,
        "Other",
        IconType::Settings,
        NavItem::OtherSettings,
        &mut app.active_nav,
    );
}

/* Renders the bottom toolbar (Bug feedback & Refresh) strictly pinned to the bottom of SidePanel */
pub fn render_bottom_toolbar(ui: &mut Ui, app: &mut AtkControlApp) {
    let total_w = ui.available_width();
    let bar_h = 34.0;
    let (toolbar_rect, _) = ui.allocate_exact_size(Vec2::new(total_w, bar_h), Sense::hover());

    let gap = 8.0_f32;
    let b1_w = ((total_w - gap) / 2.0).floor();
    let b2_w = (total_w - gap - b1_w).max(1.0);
    let b1_rect = Rect::from_min_size(toolbar_rect.min, Vec2::new(b1_w, bar_h));
    let b2_rect = Rect::from_min_size(
        Pos2::new(toolbar_rect.max.x - b2_w, toolbar_rect.min.y),
        Vec2::new(b2_w, bar_h),
    );

    if draw_bottom_button(ui, b1_rect, "Bug feedback") {
        app.set_info("Report issues: https://github.com/LilRaime/open-atk");
    }
    if draw_bottom_button(ui, b2_rect, "Refresh") {
        app.refresh_hardware();
    }
}

/* Backward-compatible full sidebar renderer */
#[allow(dead_code)]
pub fn render_sidebar(ui: &mut Ui, app: &mut AtkControlApp) {
    render_sidebar_content(ui, app);
    ui.add_space(8.0);
    render_bottom_toolbar(ui, app);
}

fn sidebar_item(ui: &mut Ui, label: &str, icon: IconType, item: NavItem, current: &mut NavItem) {
    let is_selected = *current == item;

    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 36.0), Sense::click());
    let hovered = resp.hovered();

    let bg_color = if is_selected {
        COLOR_ROW_BG
    } else if hovered {
        COLOR_CARD_BG
    } else {
        COLOR_BG_SIDEBAR
    };

    let text_color = if is_selected {
        COLOR_TEXT_PRIMARY
    } else if hovered {
        Color32::from_gray(215)
    } else {
        COLOR_TEXT_MUTED
    };

    let icon_color = if is_selected {
        COLOR_TEXT_PRIMARY
    } else if hovered {
        Color32::from_gray(200)
    } else {
        COLOR_TEXT_MUTED
    };

    ui.painter()
        .rect_filled(rect, Rounding::same(9.0), bg_color);

    /* Crisp 3px vertical accent indicator pill along the left edge of the selected item */
    if is_selected {
        let bar_rect = Rect::from_min_max(
            Pos2::new(rect.min.x, rect.min.y + 4.0),
            Pos2::new(rect.min.x + 3.0, rect.max.y - 4.0),
        );
        ui.painter()
            .rect_filled(bar_rect, Rounding::same(2.0), COLOR_ACCENT);
    }

    /* Draw Vector Icon */
    let icon_rect = Rect::from_center_size(
        Pos2::new(rect.min.x + 18.0, rect.center().y),
        Vec2::splat(16.0),
    );
    draw_icon(ui.painter(), icon_rect, icon, icon_color);

    /* Draw Label text */
    let nav_font = if is_selected {
        font_semibold(13.5)
    } else {
        FontId::proportional(13.5)
    };
    ui.painter().text(
        Pos2::new(rect.min.x + 38.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        nav_font,
        text_color,
    );

    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if resp.clicked() {
        *current = item;
    }

    ui.add_space(2.0);
}

fn draw_bottom_button(ui: &mut Ui, rect: Rect, label: &str) -> bool {
    let resp = ui.allocate_rect(rect, Sense::click());
    let hovered = resp.hovered();
    let is_down = resp.is_pointer_button_down_on();

    let bg = if is_down {
        COLOR_ACCENT
    } else if hovered {
        COLOR_ROW_BG
    } else {
        COLOR_CARD_BG
    };

    let text_color = if is_down {
        COLOR_ON_ACCENT
    } else {
        COLOR_TEXT_PRIMARY
    };

    ui.painter().rect(
        rect,
        Rounding::same(9.0),
        bg,
        Stroke::new(1.0_f32, COLOR_BORDER),
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(12.5),
        text_color,
    );

    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Align, Layout};

    #[test]
    fn test_sidebar_alignment() {
        let ctx = eframe::egui::Context::default();
        let _ = ctx.run(Default::default(), |ctx| {
            eframe::egui::SidePanel::left("left_sidebar")
                .exact_width(250.0)
                .frame(
                    eframe::egui::Frame::none()
                        .inner_margin(eframe::egui::Margin::symmetric(14.0, 10.0)),
                )
                .show(ctx, |ui| {
                    let (item_rect, _) = ui
                        .allocate_exact_size(Vec2::new(ui.available_width(), 36.0), Sense::click());
                    let mut b1_min_x = 0.0;
                    let mut b2_max_x = 0.0;
                    ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                        let total_w = ui.available_width();
                        let bar_h = 34.0;
                        let (toolbar_rect, _) =
                            ui.allocate_exact_size(Vec2::new(total_w, bar_h), Sense::hover());
                        let gap = 8.0_f32;
                        let b1_w = ((total_w - gap) / 2.0).floor();
                        let b2_w = (total_w - gap - b1_w).max(1.0);
                        let b1_rect = Rect::from_min_size(toolbar_rect.min, Vec2::new(b1_w, bar_h));
                        let b2_rect = Rect::from_min_size(
                            Pos2::new(toolbar_rect.max.x - b2_w, toolbar_rect.min.y),
                            Vec2::new(b2_w, bar_h),
                        );
                        b1_min_x = b1_rect.min.x;
                        b2_max_x = b2_rect.max.x;
                    });
                    assert_eq!(
                        item_rect.min.x, b1_min_x,
                        "Bug feedback left edge must match sidebar_item left edge"
                    );
                    assert_eq!(
                        item_rect.max.x, b2_max_x,
                        "Refresh right edge must match sidebar_item right edge"
                    );
                });
        });
    }

    #[test]
    fn test_sidebar_header_states() {
        use atk_device::ConnectionMode;

        let wireless = HeaderStatus::from_device(true, 95, false, ConnectionMode::WirelessDongle);
        assert_eq!(wireless.pct_text, "95%");
        assert_eq!(wireless.conn_label, "2.4 GHz");
        assert_eq!(wireless.conn_icon, Some(IconType::Wireless));
        assert!(!wireless.charging);
        assert_eq!(wireless.pct_color, COLOR_TEXT_PRIMARY);
        assert_eq!(wireless.conn_label_color, COLOR_TEXT_MUTED);

        let wired_full = HeaderStatus::from_device(true, 100, true, ConnectionMode::Wired);
        assert_eq!(wired_full.pct_text, "100%");
        assert_eq!(wired_full.conn_label, "Wired");
        assert_eq!(wired_full.conn_icon, Some(IconType::Cable));
        assert!(!wired_full.charging);
        assert_eq!(wired_full.pct_color, COLOR_TEXT_PRIMARY);
        assert_eq!(wired_full.conn_label_color, COLOR_TEXT_MUTED);

        let wired_charging = HeaderStatus::from_device(true, 80, true, ConnectionMode::Wired);
        assert_eq!(wired_charging.pct_text, "80%");
        assert_eq!(wired_charging.conn_label, "Charging");
        assert_eq!(wired_charging.conn_icon, Some(IconType::Cable));
        assert!(wired_charging.charging);
        assert_eq!(wired_charging.bat_color, COLOR_SUCCESS);
        assert_eq!(wired_charging.conn_label_color, COLOR_SUCCESS);

        let low_battery = HeaderStatus::from_device(true, 12, false, ConnectionMode::WirelessDongle);
        assert_eq!(low_battery.pct_text, "12%");
        assert_eq!(low_battery.conn_label, "2.4 GHz");
        assert!(!low_battery.charging);
        assert_eq!(low_battery.bat_color, COLOR_DANGER);
        assert_eq!(low_battery.pct_color, COLOR_DANGER);
        assert_eq!(low_battery.conn_label_color, COLOR_TEXT_MUTED);

        let disconnected = HeaderStatus::from_device(false, 0, false, ConnectionMode::Unknown);
        assert_eq!(disconnected.pct_text, "--%");
        assert_eq!(disconnected.conn_label, "Disconnected");
        assert_eq!(disconnected.conn_icon, None);
        assert_eq!(disconnected.pct_color, COLOR_TEXT_DIM);
    }
}
