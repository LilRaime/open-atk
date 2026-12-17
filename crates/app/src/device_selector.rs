/* Device selector cards rendered inside the left sidebar */

use crate::icons::{draw_icon, IconType};
use crate::state::AtkControlApp;
use crate::theme::{
    font_semibold, COLOR_ACCENT, COLOR_BORDER, COLOR_CARD_BG, COLOR_DANGER, COLOR_ROW_BG,
    COLOR_SUCCESS, COLOR_TEXT_DIM, COLOR_TEXT_MUTED, COLOR_TEXT_PRIMARY,
};
use eframe::egui::{Align2, Color32, CursorIcon, FontId, Pos2, Rect, Rounding, Sense, Stroke, Ui, Vec2};

pub fn render_device_selector_panel(ui: &mut Ui, app: &mut AtkControlApp) {
    let total_w = ui.available_width();

    /* Header: "DEVICES" */
    let (header_rect, _) = ui.allocate_exact_size(Vec2::new(total_w, 16.0), Sense::hover());
    ui.painter().text(
        Pos2::new(header_rect.min.x + 2.0, header_rect.center().y),
        Align2::LEFT_CENTER,
        "DEVICES",
        font_semibold(11.0),
        COLOR_TEXT_DIM,
    );

    ui.add_space(6.0);

    /* Empty state card when no devices are connected */
    if app.device_list.is_empty() {
        let (empty_rect, _) = ui.allocate_exact_size(Vec2::new(total_w, 54.0), Sense::hover());
        let painter = ui.painter();
        painter.rect(
            empty_rect,
            Rounding::same(11.0),
            COLOR_CARD_BG,
            Stroke::new(1.0_f32, COLOR_BORDER),
        );
        painter.text(
            Pos2::new(empty_rect.center().x, empty_rect.center().y - 8.0),
            Align2::CENTER_CENTER,
            "No devices detected",
            FontId::proportional(12.5),
            COLOR_TEXT_MUTED,
        );
        painter.text(
            Pos2::new(empty_rect.center().x, empty_rect.center().y + 9.0),
            Align2::CENTER_CENTER,
            "Connect via 2.4 GHz or USB-C",
            FontId::proportional(10.5),
            COLOR_TEXT_DIM,
        );
        ui.add_space(2.0);
        return;
    }

    /* Monochrome device selector cards matching the reference layout */
    let card_h = 54.0_f32;
    let devices = app.device_list.clone();
    for (idx, dev) in devices.iter().enumerate() {
        let is_selected = idx == app.selected_device_idx;
        let (card_rect, resp) = ui.allocate_exact_size(Vec2::new(total_w, card_h), Sense::click());
        let hovered = resp.hovered();
        let painter = ui.painter();

        let bg_color = if is_selected {
            Color32::from_rgb(39, 41, 45)
        } else if hovered {
            COLOR_ROW_BG
        } else {
            COLOR_CARD_BG
        };

        let border_stroke = if is_selected {
            Stroke::new(1.2_f32, COLOR_ACCENT)
        } else if hovered {
            Stroke::new(1.0_f32, Color32::from_rgb(68, 75, 90))
        } else {
            Stroke::new(1.0_f32, COLOR_BORDER)
        };
        painter.rect(card_rect, Rounding::same(11.0), bg_color, border_stroke);

        /* Left square icon box with vector mouse glyph */
        let icon_box = Rect::from_min_size(
            Pos2::new(card_rect.min.x + 10.0, card_rect.center().y - 16.0),
            Vec2::new(32.0, 32.0),
        );
        painter.rect_filled(icon_box, Rounding::same(8.0), COLOR_ROW_BG);
        let mouse_icon_rect = Rect::from_center_size(icon_box.center(), Vec2::splat(16.0));
        draw_icon(
            painter,
            mouse_icon_rect,
            IconType::Mouse,
            if is_selected { COLOR_TEXT_PRIMARY } else { COLOR_TEXT_MUTED },
        );

        /* Right 2-line content: Uppercase model name + connection/battery subtext */
        let text_x = icon_box.max.x + 10.0;
        let row1_y = card_rect.center().y - 8.5;
        let row2_y = card_rect.center().y + 9.0;

        let card_clip = Rect::from_min_max(
            Pos2::new(text_x, card_rect.min.y),
            Pos2::new(card_rect.max.x - 10.0, card_rect.max.y),
        );
        painter.with_clip_rect(card_clip).text(
            Pos2::new(text_x, row1_y),
            Align2::LEFT_CENTER,
            dev.model_name.to_uppercase(),
            font_semibold(13.0),
            COLOR_TEXT_PRIMARY,
        );

        let is_wired = dev.mode == atk_device::ConnectionMode::Wired;
        let is_actively_charging = (dev.is_charging || is_wired) && dev.battery_pct < 100;
        let mode_label = if is_actively_charging {
            "Charging"
        } else {
            match dev.mode {
                atk_device::ConnectionMode::Wired => "Wired",
                atk_device::ConnectionMode::Bluetooth => "Bluetooth",
                _ => "Wireless",
            }
        };
        let sub_text = format!("{} · {}%", mode_label, dev.battery_pct);
        let sub_color = if is_actively_charging {
            COLOR_SUCCESS
        } else if dev.battery_pct > 0 && dev.battery_pct < 20 {
            COLOR_DANGER
        } else {
            COLOR_TEXT_MUTED
        };
        painter.with_clip_rect(card_clip).text(
            Pos2::new(text_x, row2_y),
            Align2::LEFT_CENTER,
            sub_text,
            FontId::proportional(11.5),
            sub_color,
        );

        if hovered {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if resp.clicked() {
            app.select_device(idx);
        }

        ui.add_space(6.0);
    }
}
