/*
 * Key Change Settings View
 * Renders the top-down mouse photo, adaptive monochrome concentric hotspots,
 * connector lines, callout badges, button remapping modal, and defaults restore.
 */

use crate::state::{AtkControlApp, MouseColor};
use crate::theme::{
    font_semibold, COLOR_ACCENT, COLOR_ACCENT_TILE_ACTIVE, COLOR_BORDER, COLOR_CARD_BG,
    COLOR_INPUT_BG, COLOR_ROW_BG, COLOR_TEXT_MUTED, COLOR_TEXT_PRIMARY,
};
use crate::ui_kit::{
    button_ex, hairline_divider, option_pill, section_label, square_button, ButtonKind, Glyph,
};
use atk_protocol::{
    format_shortcut_combo, hid_keycode_from_name, ShortcutSpec, MOD_LALT, MOD_LCTRL, MOD_LSHIFT,
    MOD_LWIN,
};
use eframe::egui::{
    self, Align, Align2, Color32, CursorIcon, FontId, Layout, Pos2, Rect, RichText, Rounding,
    Sense, Stroke, Ui, Vec2,
};

pub fn render_key_change_view(ui: &mut Ui, app: &mut AtkControlApp) {
    let available_size = ui.available_size();

    /* Centered mouse position exactly as in reference layout */
    let center = Pos2::new(
        ui.min_rect().min.x + available_size.x * 0.5,
        ui.min_rect().min.y + available_size.y * 0.44,
    );

    let total_h = available_size.y.max(center.y - ui.min_rect().min.y + 305.0);
    let (_response, painter) =
        ui.allocate_painter(Vec2::new(available_size.x, total_h), Sense::hover());

    /* 1. Mouse image dimensions (preserve texture aspect ratio at height 440) */
    let mouse_h = 440.0;

    /* Render official transparent high-res PNG (pre-rendered natural drop shadow) */
    if let Some(texture) = app.current_mouse_texture() {
        let [tw, th] = texture.size();
        let aspect = tw as f32 / th.max(1) as f32;
        let draw_w = (mouse_h * aspect).clamp(215.0, 240.0);
        let mouse_rect = Rect::from_center_size(center, Vec2::new(draw_w, mouse_h));
        painter.image(
            texture.id(),
            mouse_rect,
            Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    }

    /* 2. Button Hotspots & Badges (1:1 pixel-accurate layout with adaptive concentric hotspots) */
    /* (index, hotspot_offset, badge_offset, default_size, default_title) */
    let button_coords = [
        /* 0: Left Button (LKM - locked from remapping) */
        (
            0,
            Vec2::new(-36.0, -177.0),
            Vec2::new(-105.0, -180.0),
            Vec2::new(100.0, 50.0),
            "Left Button",
        ),
        /* 1: Right Click */
        (
            1,
            Vec2::new(87.0, -51.0),
            Vec2::new(156.0, -52.0),
            Vec2::new(104.0, 50.0),
            "Right Click",
        ),
        /* 2: Middle Key (directly on scroll wheel!) */
        (
            2,
            Vec2::new(5.0, -126.0),
            Vec2::new(76.0, -126.0),
            Vec2::new(102.0, 50.0),
            "Middle Key",
        ),
        /* 3: Back (lower side button - badge placed to right on mouse body!) */
        (
            3,
            Vec2::new(-108.0, 18.0),
            Vec2::new(-32.0, 14.0),
            Vec2::new(104.0, 50.0),
            "Back",
        ),
        /* 4: Advance (upper side button - badge placed to left outside mouse!) */
        (
            4,
            Vec2::new(-94.0, -47.0),
            Vec2::new(-162.0, -42.0),
            Vec2::new(96.0, 50.0),
            "Advance",
        ),
        /* 5: DPI Cycle (palm button on right) */
        (
            5,
            Vec2::new(63.0, 55.0),
            Vec2::new(126.0, 60.0),
            Vec2::new(92.0, 50.0),
            "DPI Cycle",
        ),
    ];

    let modal_open = app.selected_button_idx.is_some();
    let is_white = app.mouse_color == MouseColor::White;
    let is_black = app.mouse_color == MouseColor::Black;
    let mut clicked_button = None;

    for &(btn_idx, hotspot_off, badge_off, badge_size, default_title) in &button_coords {
        let hotspot_pos = center + hotspot_off;

        /* Action title from app state */
        let action_text = app
            .mouse
            .buttons
            .get(btn_idx)
            .map(|b| b.action.as_str())
            .unwrap_or(default_title);

        /* Format macro text cleanly to prevent overflow */
        let (display_title, clean_action) =
            if let Some(stripped) = action_text.strip_prefix("Macro: ") {
                (format!("{} (Macro)", default_title), stripped)
            } else {
                (default_title.to_string(), action_text)
            };

        /* Dynamically compute width to fit text with comfortable padding */
        let sub_len = clean_action.chars().count();
        let title_len = display_title.chars().count();
        let max_len = sub_len.max(title_len);
        let needed_w = (max_len as f32 * 7.6 + 24.0).max(badge_size.x);
        let actual_w = needed_w.min(165.0);

        /* Truncate action text gracefully if it still exceeds max width */
        let final_action = if clean_action.chars().count() > 18 {
            let mut s: String = clean_action.chars().take(17).collect();
            s.push('…');
            s
        } else {
            clean_action.to_string()
        };

        /* Position badge so it expands gracefully without overlapping hotspots */
        let badge_pos = if btn_idx == 3 {
            /* Back button badge: anchored right of side hotspot so it expands rightward across the mouse */
            let left_edge = hotspot_pos.x + 24.0;
            Pos2::new(left_edge + actual_w * 0.5, center.y + badge_off.y)
        } else if badge_off.x < 0.0 {
            /* Left badges (Left Button, Advance): expand leftwards */
            let right_edge = center.x + badge_off.x + badge_size.x * 0.5;
            Pos2::new(right_edge - actual_w * 0.5, center.y + badge_off.y)
        } else {
            /* Right badges (Middle Key, Right Click, DPI Cycle): expand rightwards */
            let left_edge = center.x + badge_off.x - badge_size.x * 0.5;
            Pos2::new(left_edge + actual_w * 0.5, center.y + badge_off.y)
        };

        let dynamic_size = Vec2::new(actual_w, badge_size.y);
        let badge_rect = Rect::from_center_size(badge_pos, dynamic_size);
        let dot_hit_rect = Rect::from_center_size(hotspot_pos, Vec2::splat(26.0));

        let badge_resp = ui.allocate_rect(badge_rect, Sense::click());
        let dot_resp = ui.allocate_rect(dot_hit_rect, Sense::click());

        let is_selected = app.selected_button_idx == Some(btn_idx);
        let is_hovered = !modal_open && (badge_resp.hovered() || dot_resp.hovered());
        let is_highlighted = is_selected || is_hovered;
        if is_hovered {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }

        /* Connector line from hotspot center to facing edge of callout badge */
        let badge_anchor = if badge_rect.center().x < hotspot_pos.x {
            Pos2::new(badge_rect.right(), badge_rect.center().y)
        } else {
            Pos2::new(badge_rect.left(), badge_rect.center().y)
        };
        let line_stroke = if is_highlighted {
            Stroke::new(
                1.25_f32,
                Color32::from_rgba_unmultiplied(186, 194, 208, 230),
            )
        } else {
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(138, 147, 163, 191))
        };
        painter.line_segment([hotspot_pos, badge_anchor], line_stroke);

        /* Adaptive monochrome concentric hotspot marker on top of the connector line */
        draw_hotspot_marker(&painter, hotspot_pos, is_white, is_highlighted);

        /* Callout badge painted on top */
        draw_callout_badge(
            &painter,
            badge_rect,
            &display_title,
            &final_action,
            is_selected,
            is_hovered,
        );

        if !modal_open && (badge_resp.clicked() || dot_resp.clicked()) {
            if btn_idx == 0 {
                /* Left click is locked to prevent disabling primary click */
                app.set_status("Left Button cannot be remapped", true);
            } else {
                clicked_button = Some(btn_idx);
            }
        }
    }

    let opened_this_frame = if let Some(id) = clicked_button {
        let next = if app.selected_button_idx == Some(id) {
            None
        } else {
            Some(id)
        };
        app.selected_button_idx = next;
        next.is_some()
    } else {
        false
    };

    /* 3. Centered bottom action row: [ White | Black ] + Restore default */
    let bar_h = 36.0_f32;
    let switch_w = 148.0_f32;
    let restore_w = 136.0_f32;
    let row_gap = 12.0_f32;
    let total_bar_w = switch_w + row_gap + restore_w;
    let bar_left = (center.x - total_bar_w * 0.5).floor();
    let bar_top = (center.y + 266.0 - bar_h * 0.5).floor();

    let color_bar_rect = Rect::from_min_size(
        Pos2::new(bar_left, bar_top),
        Vec2::new(switch_w, bar_h),
    );
    painter.rect(
        color_bar_rect,
        Rounding::same(10.0),
        COLOR_INPUT_BG,
        Stroke::new(1.0_f32, COLOR_BORDER),
    );

    let bar_pad = 3.0_f32;
    let half_w = (color_bar_rect.width() - bar_pad * 2.0) * 0.5;
    let seg_h = color_bar_rect.height() - bar_pad * 2.0;
    let white_rect = Rect::from_min_size(
        Pos2::new(
            color_bar_rect.min.x + bar_pad,
            color_bar_rect.min.y + bar_pad,
        ),
        Vec2::new(half_w, seg_h),
    );
    let black_rect = Rect::from_min_size(
        Pos2::new(white_rect.max.x, white_rect.min.y),
        Vec2::new(half_w, seg_h),
    );

    let white_resp = ui.allocate_rect(white_rect, Sense::click());
    let black_resp = ui.allocate_rect(black_rect, Sense::click());

    let seg_active_fill = Color32::from_rgb(52, 57, 68);
    if is_white {
        painter.rect_filled(white_rect, Rounding::same(7.0), seg_active_fill);
    } else if white_resp.hovered() && !modal_open {
        painter.rect_filled(white_rect, Rounding::same(7.0), COLOR_ROW_BG);
    }
    if white_resp.hovered() && !modal_open {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    painter.text(
        white_rect.center(),
        Align2::CENTER_CENTER,
        "White",
        if is_white {
            font_semibold(13.0)
        } else {
            FontId::proportional(13.0)
        },
        if is_white {
            COLOR_TEXT_PRIMARY
        } else {
            COLOR_TEXT_MUTED
        },
    );

    if is_black {
        painter.rect_filled(black_rect, Rounding::same(7.0), seg_active_fill);
    } else if black_resp.hovered() && !modal_open {
        painter.rect_filled(black_rect, Rounding::same(7.0), COLOR_ROW_BG);
    }
    if black_resp.hovered() && !modal_open {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    painter.text(
        black_rect.center(),
        Align2::CENTER_CENTER,
        "Black",
        if is_black {
            font_semibold(13.0)
        } else {
            FontId::proportional(13.0)
        },
        if is_black {
            COLOR_TEXT_PRIMARY
        } else {
            COLOR_TEXT_MUTED
        },
    );

    if !modal_open && white_resp.clicked() {
        app.set_active_mouse_color(MouseColor::White);
    }
    if !modal_open && black_resp.clicked() {
        app.set_active_mouse_color(MouseColor::Black);
    }

    let btn_rect = Rect::from_min_size(
        Pos2::new(bar_left + switch_w + row_gap, bar_top),
        Vec2::new(restore_w, bar_h),
    );
    let btn_resp = ui.allocate_rect(btn_rect, Sense::click());
    let btn_hover = btn_resp.hovered() && !modal_open;
    if btn_hover {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    painter.rect(
        btn_rect,
        Rounding::same(10.0),
        if btn_hover {
            COLOR_ROW_BG
        } else {
            COLOR_INPUT_BG
        },
        Stroke::new(1.0_f32, COLOR_BORDER),
    );
    painter.text(
        btn_rect.center(),
        Align2::CENTER_CENTER,
        "Restore default",
        font_semibold(13.0),
        COLOR_TEXT_PRIMARY,
    );

    if !modal_open && btn_resp.clicked() {
        app.restore_defaults();
    }

    /* 5. Render Button Remap Modal if an allowed button is selected (rendered LAST so backdrop covers canvas) */
    if let Some(selected_id) = app.selected_button_idx {
        if selected_id != 0 {
            render_button_remap_modal(ui, app, selected_id, opened_this_frame);
        } else {
            app.selected_button_idx = None;
        }
    }
}

/* Draws a monochrome concentric hotspot that adapts to the White or Black mouse chassis */
fn draw_hotspot_marker(
    painter: &egui::Painter,
    pos: Pos2,
    is_white_mouse: bool,
    is_highlighted: bool,
) {
    let (r, g, b) = if is_white_mouse {
        (20_u8, 22_u8, 26_u8) /* #14161A on white mouse */
    } else {
        (230_u8, 231_u8, 234_u8) /* #E6E7EA on black mouse */
    };
    let (halo_r, halo_alpha, core_r) = if is_highlighted {
        (12.0_f32, 89_u8, 6.0_f32) /* 0.35 opacity halo */
    } else {
        (11.0_f32, 41_u8, 5.0_f32) /* 0.16 opacity halo */
    };

    painter.circle_filled(
        pos,
        halo_r,
        Color32::from_rgba_unmultiplied(r, g, b, halo_alpha),
    );
    painter.circle_filled(pos, core_r, Color32::from_rgb(r, g, b));
}

/* Draws an interactive callout badge matching the monochrome dark-grey design system */
fn draw_callout_badge(
    painter: &egui::Painter,
    rect: Rect,
    title: &str,
    subtitle: &str,
    is_selected: bool,
    is_hovered: bool,
) {
    let bg = if is_selected {
        COLOR_ACCENT_TILE_ACTIVE
    } else if is_hovered {
        Color32::from_rgb(38, 43, 52)
    } else {
        COLOR_ROW_BG
    };

    painter.rect_filled(rect, Rounding::same(7.0), bg);

    let stroke = if is_selected {
        Stroke::new(1.3_f32, COLOR_ACCENT)
    } else if is_hovered {
        Stroke::new(1.0_f32, Color32::from_rgb(76, 84, 98))
    } else {
        Stroke::new(1.0_f32, COLOR_BORDER)
    };
    painter.rect_stroke(rect, Rounding::same(7.0), stroke);

    /* Top title line (muted gray label) */
    painter.text(
        Pos2::new(rect.center().x, rect.min.y + 14.5),
        Align2::CENTER_CENTER,
        title,
        FontId::proportional(11.0),
        COLOR_TEXT_MUTED,
    );

    /* Bottom action line (SemiBold primary action text) */
    painter.text(
        Pos2::new(rect.center().x, rect.min.y + 32.5),
        Align2::CENTER_CENTER,
        subtitle,
        font_semibold(12.5),
        COLOR_TEXT_PRIMARY,
    );
}

/* Renders the monochrome dark-grey button remapping modal centered inside the viewport */
fn render_button_remap_modal(
    ui: &mut Ui,
    app: &mut AtkControlApp,
    selected_id: usize,
    opened_this_frame: bool,
) {
    let avail = ui.clip_rect();
    let modal_w = 500.0_f32.min((avail.width() - 32.0).max(320.0));
    let modal_h = 490.0_f32.min((avail.height() - 32.0).max(340.0));
    let modal_rect = Rect::from_center_size(avail.center(), Vec2::new(modal_w, modal_h));

    let painter = ui.painter();

    /* Semi-transparent backdrop across the active viewport */
    let screen_rect = ui.ctx().screen_rect();
    painter.rect_filled(
        screen_rect,
        Rounding::ZERO,
        Color32::from_rgba_unmultiplied(8, 9, 12, 165),
    );

    /* Modal surface shadow + card + subtle monochrome border */
    painter.rect_filled(
        modal_rect.expand(4.0),
        Rounding::same(18.0),
        Color32::from_rgba_unmultiplied(0, 0, 0, 75),
    );
    painter.rect_filled(modal_rect, Rounding::same(14.0), COLOR_CARD_BG);
    painter.rect_stroke(
        modal_rect,
        Rounding::same(14.0),
        Stroke::new(1.0_f32, COLOR_BORDER),
    );

    let (btn_title, current_action) = app
        .mouse
        .buttons
        .get(selected_id)
        .map(|b| (b.title, b.action.as_str()))
        .unwrap_or(("Button", "Disabled"));

    let mut new_action = None;
    if app.capturing_shortcut_key {
        let events = ui.input(|i| i.events.clone());
        for ev in events {
            if let egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } = ev
            {
                if key == egui::Key::Escape {
                    app.capturing_shortcut_key = false;
                } else if let Some(name) = format_egui_key_for_hid(key) {
                    let mut mods = 0u8;
                    if modifiers.ctrl {
                        mods |= MOD_LCTRL;
                    }
                    if modifiers.shift {
                        mods |= MOD_LSHIFT;
                    }
                    if modifiers.alt {
                        mods |= MOD_LALT;
                    }
                    if modifiers.mac_cmd || modifiers.command && !modifiers.ctrl {
                        mods |= MOD_LWIN;
                    }
                    app.shortcut_mods = mods;
                    app.shortcut_key = name;
                    app.capturing_shortcut_key = false;
                }
                break;
            }
        }
    }
    let mut close_modal =
        !app.capturing_shortcut_key && ui.input(|i| i.key_pressed(egui::Key::Escape));
    if !opened_this_frame
        && ui.input(|i| i.pointer.primary_clicked())
        && ui
            .input(|i| i.pointer.interact_pos())
            .is_some_and(|p| !modal_rect.contains(p))
    {
        close_modal = true;
    }

    let content_rect = modal_rect.shrink(20.0);
    let inner_w = content_rect.width();

    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(content_rect), |child_ui| {
        child_ui.horizontal_top(|ui| {
            ui.set_min_width(inner_w);
            ui.set_max_width(inner_w);
            let title_w = (inner_w - 36.0).max(160.0);

            ui.allocate_ui_with_layout(
                Vec2::new(title_w, 0.0),
                Layout::top_down(Align::LEFT),
                |ui| {
                    ui.set_min_width(title_w);
                    ui.set_max_width(title_w);
                    ui.spacing_mut().item_spacing.y = 3.0;
                    ui.label(
                        RichText::new(format!("Remap {}", btn_title))
                            .font(font_semibold(17.5))
                            .color(COLOR_TEXT_PRIMARY),
                    );
                    ui.add(
                        egui::Label::new(
                            RichText::new(format!("Current binding: {}", current_action))
                                .size(12.5)
                                .color(COLOR_TEXT_MUTED),
                        )
                        .wrap(),
                    );
                },
            );

            ui.allocate_ui_with_layout(
                Vec2::new(28.0, 0.0),
                Layout::top_down(Align::RIGHT),
                |ui| {
                    ui.set_min_width(28.0);
                    ui.set_max_width(28.0);
                    if square_button(ui, Glyph::Close, 28.0).clicked() {
                        close_modal = true;
                    }
                },
            );
        });

        child_ui.add_space(12.0);
        hairline_divider(child_ui, inner_w);
        child_ui.add_space(12.0);

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(child_ui, |scroll_ui| {
                section_label(scroll_ui, "Mouse actions");
                scroll_ui.add_space(6.0);
                scroll_ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                    for &act in &[
                        "Left Button",
                        "Right Click",
                        "Middle Key",
                        "Advance",
                        "Back",
                    ] {
                        if option_pill(ui, act, current_action == act).clicked() {
                            new_action = Some(act.to_string());
                        }
                    }
                });

                scroll_ui.add_space(12.0);
                hairline_divider(scroll_ui, inner_w);
                scroll_ui.add_space(12.0);

                section_label(scroll_ui, "DPI controls");
                scroll_ui.add_space(6.0);
                scroll_ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                    for &act in &["DPI Cycle", "DPI Up", "DPI Down", "Stage 1", "Stage 2"] {
                        if option_pill(ui, act, current_action == act).clicked() {
                            new_action = Some(act.to_string());
                        }
                    }
                });

                scroll_ui.add_space(12.0);
                hairline_divider(scroll_ui, inner_w);
                scroll_ui.add_space(12.0);

                section_label(scroll_ui, "Custom macros");
                scroll_ui.add_space(6.0);
                if app.macros.is_empty() {
                    scroll_ui.label(
                        RichText::new("No macros yet — create one in Macro Settings.")
                            .size(12.5)
                            .color(COLOR_TEXT_MUTED),
                    );
                } else {
                    scroll_ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                        for m in &app.macros {
                            let full_action = format!("Macro: {}", m.name);
                            if option_pill(ui, &m.name, current_action == full_action).clicked() {
                                new_action = Some(full_action);
                            }
                        }
                    });
                }

                scroll_ui.add_space(12.0);
                hairline_divider(scroll_ui, inner_w);
                scroll_ui.add_space(12.0);

                section_label(scroll_ui, "Keyboard key & shortcut");
                scroll_ui.add_space(6.0);
                scroll_ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                    for (bit, label) in [
                        (MOD_LCTRL, "Ctrl"),
                        (MOD_LSHIFT, "Shift"),
                        (MOD_LALT, "Alt"),
                        (MOD_LWIN, "Win"),
                    ] {
                        let on = (app.shortcut_mods & bit) != 0;
                        if option_pill(ui, label, on).clicked() {
                            app.shortcut_mods ^= bit;
                        }
                    }
                    let cap_label = if app.capturing_shortcut_key {
                        "Press key..."
                    } else {
                        "Capture key"
                    };
                    if option_pill(ui, cap_label, app.capturing_shortcut_key).clicked() {
                        app.capturing_shortcut_key = !app.capturing_shortcut_key;
                    }
                });

                let keycode = hid_keycode_from_name(&app.shortcut_key).unwrap_or(0);
                if app.shortcut_mods != 0 || keycode != 0 {
                    let preview = format_shortcut_combo(ShortcutSpec {
                        modifiers: app.shortcut_mods,
                        keycode,
                    });
                    scroll_ui.add_space(8.0);
                    scroll_ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        ui.label(
                            RichText::new(format!("Shortcut: {preview}"))
                                .size(12.5)
                                .color(COLOR_TEXT_PRIMARY),
                        );
                        if button_ex(
                            ui,
                            "Bind shortcut",
                            ButtonKind::Primary,
                            true,
                            None,
                            None,
                        )
                        .clicked()
                        {
                            new_action = Some(format!("Key: {preview}"));
                        }
                    });
                }

                scroll_ui.add_space(8.0);
                scroll_ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                    for &combo in &[
                        "Space", "Enter", "Tab", "Esc", "F13", "Ctrl+C", "Ctrl+V", "Alt+Tab",
                        "Win+D",
                    ] {
                        let full = format!("Key: {combo}");
                        if option_pill(ui, combo, current_action == full).clicked() {
                            new_action = Some(full);
                        }
                    }
                });

                scroll_ui.add_space(12.0);
                hairline_divider(scroll_ui, inner_w);
                scroll_ui.add_space(12.0);

                section_label(scroll_ui, "Media & utility");
                scroll_ui.add_space(6.0);
                scroll_ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                    for &act in &[
                        "Vol +",
                        "Vol -",
                        "Mute",
                        "Play/Pause",
                        "Next Track",
                        "Prev Track",
                        "Disabled",
                    ] {
                        if option_pill(ui, act, current_action == act).clicked() {
                            new_action = Some(act.to_string());
                        }
                    }
                });
            });
    });

    if let Some(act) = new_action {
        /* Real hardware write and flash commit! */
        app.apply_button_mapping(selected_id, &act);
        app.selected_button_idx = None;
        app.capturing_shortcut_key = false;
    }

    if close_modal {
        app.selected_button_idx = None;
        app.capturing_shortcut_key = false;
    }
}

fn format_egui_key_for_hid(key: egui::Key) -> Option<String> {
    let label = match key {
        egui::Key::Space => "Space",
        egui::Key::Enter => "Enter",
        egui::Key::Tab => "Tab",
        egui::Key::Backspace => "Backspace",
        egui::Key::Delete => "Delete",
        egui::Key::Insert => "Insert",
        egui::Key::Home => "Home",
        egui::Key::End => "End",
        egui::Key::PageUp => "PageUp",
        egui::Key::PageDown => "PageDown",
        egui::Key::ArrowUp => "Up",
        egui::Key::ArrowDown => "Down",
        egui::Key::ArrowLeft => "Left",
        egui::Key::ArrowRight => "Right",
        egui::Key::Minus => "-",
        egui::Key::Equals => "=",
        egui::Key::OpenBracket => "[",
        egui::Key::CloseBracket => "]",
        egui::Key::Backslash => "\\",
        egui::Key::Semicolon => ";",
        egui::Key::Quote => "'",
        egui::Key::Backtick => "`",
        egui::Key::Comma => ",",
        egui::Key::Period => ".",
        egui::Key::Slash => "/",
        egui::Key::Num0 => "0",
        egui::Key::Num1 => "1",
        egui::Key::Num2 => "2",
        egui::Key::Num3 => "3",
        egui::Key::Num4 => "4",
        egui::Key::Num5 => "5",
        egui::Key::Num6 => "6",
        egui::Key::Num7 => "7",
        egui::Key::Num8 => "8",
        egui::Key::Num9 => "9",
        egui::Key::A => "A",
        egui::Key::B => "B",
        egui::Key::C => "C",
        egui::Key::D => "D",
        egui::Key::E => "E",
        egui::Key::F => "F",
        egui::Key::G => "G",
        egui::Key::H => "H",
        egui::Key::I => "I",
        egui::Key::J => "J",
        egui::Key::K => "K",
        egui::Key::L => "L",
        egui::Key::M => "M",
        egui::Key::N => "N",
        egui::Key::O => "O",
        egui::Key::P => "P",
        egui::Key::Q => "Q",
        egui::Key::R => "R",
        egui::Key::S => "S",
        egui::Key::T => "T",
        egui::Key::U => "U",
        egui::Key::V => "V",
        egui::Key::W => "W",
        egui::Key::X => "X",
        egui::Key::Y => "Y",
        egui::Key::Z => "Z",
        egui::Key::F1 => "F1",
        egui::Key::F2 => "F2",
        egui::Key::F3 => "F3",
        egui::Key::F4 => "F4",
        egui::Key::F5 => "F5",
        egui::Key::F6 => "F6",
        egui::Key::F7 => "F7",
        egui::Key::F8 => "F8",
        egui::Key::F9 => "F9",
        egui::Key::F10 => "F10",
        egui::Key::F11 => "F11",
        egui::Key::F12 => "F12",
        egui::Key::F13 => "F13",
        egui::Key::F14 => "F14",
        egui::Key::F15 => "F15",
        egui::Key::F16 => "F16",
        egui::Key::F17 => "F17",
        egui::Key::F18 => "F18",
        egui::Key::F19 => "F19",
        egui::Key::F20 => "F20",
        egui::Key::F21 => "F21",
        egui::Key::F22 => "F22",
        egui::Key::F23 => "F23",
        egui::Key::F24 => "F24",
        _ => return None,
    };
    Some(label.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui_kit::test_support::content_overflow;

    const WIDTHS: [f32; 3] = [852.0, 1008.0, 1670.0];

    #[test]
    fn test_key_change_view_and_modal_fit() {
        for &w in &WIDTHS {
            let mut app = AtkControlApp::new();
            let overflow = content_overflow(w, 780.0, |ui| render_key_change_view(ui, &mut app));
            assert!(
                overflow <= 1.0,
                "Key change view overflows by {overflow}pt at {w}pt wide"
            );

            app.selected_button_idx = Some(4);
            let modal_overflow =
                content_overflow(w, 780.0, |ui| render_key_change_view(ui, &mut app));
            assert!(
                modal_overflow <= 1.0,
                "Key change modal overflows by {modal_overflow}pt at {w}pt wide"
            );
        }
    }
}
