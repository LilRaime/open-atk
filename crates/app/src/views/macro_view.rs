/* Macro Settings View: macro library on the left, visual sequence editor on the right */

use crate::state::{AtkControlApp, MacroItem, MacroStep, MacroTriggerMode};
use crate::theme::{
    font_semibold, COLOR_ACCENT, COLOR_ACCENT_TINT, COLOR_BORDER, COLOR_CARD_BG, COLOR_DANGER,
    COLOR_INFO, COLOR_ROW_BG, COLOR_SUCCESS, COLOR_TEXT_DIM, COLOR_TEXT_MUTED, COLOR_TEXT_PRIMARY,
};
use crate::ui_kit::{
    badge_tinted, button_ex, card, chip, draw_glyph, page_header, section_label, segmented,
    slim_slider_u32, text_input, value_box, ButtonKind, Glyph,
};
use eframe::egui::{
    Align, Align2, Color32, CursorIcon, FontId, Layout, Pos2, Rect, RichText, Rounding, Sense, Stroke, Ui,
    Vec2,
};

const LIST_COL_W: f32 = 236.0;
const COL_GAP: f32 = 18.0;

pub fn render_macro_view(ui: &mut Ui, app: &mut AtkControlApp) {
    /* 1. Handle real-time keyboard, modifier, and mouse sequence recording */
    let mut macros_dirty = false;
    if app.recording_key_mode {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(16));

        let mut stop_recording = false;
        let mut new_steps: Vec<MacroStep> = Vec::new();
        let stop_rect = app.recording_stop_rect;

        let push_delay = |last: &mut Option<std::time::Instant>, steps: &mut Vec<MacroStep>| {
            let now = std::time::Instant::now();
            if let Some(prev) = *last {
                let ms = prev.elapsed().as_millis() as u32;
                if ms >= 5 {
                    steps.push(MacroStep::DelayMs(ms.min(5000)));
                }
            }
            *last = Some(now);
        };

        let events = ui.input(|i| i.events.clone());
        let cur_mods = ui.input(|i| i.modifiers);
        let prev_mods = app.recording_prev_mods;

        for (label, prev_on, cur_on) in [
            ("Ctrl", prev_mods.ctrl, cur_mods.ctrl),
            ("Shift", prev_mods.shift, cur_mods.shift),
            ("Alt", prev_mods.alt, cur_mods.alt),
        ] {
            if cur_on != prev_on {
                push_delay(&mut app.recording_last_event, &mut new_steps);
                if cur_on {
                    app.recording_held_keys.insert(label.to_string());
                    new_steps.push(MacroStep::KeyDown(label.to_string()));
                } else {
                    app.recording_held_keys.remove(label);
                    new_steps.push(MacroStep::KeyUp(label.to_string()));
                }
            }
        }
        app.recording_prev_mods = cur_mods;

        for event in events {
            match event {
                eframe::egui::Event::Key {
                    key,
                    pressed,
                    repeat,
                    ..
                } => {
                    if key == eframe::egui::Key::Escape && pressed {
                        stop_recording = true;
                        break;
                    }
                    if repeat {
                        continue;
                    }
                    let key_name = format_egui_key(key);
                    if pressed {
                        if app.recording_held_keys.insert(key_name.clone()) {
                            push_delay(&mut app.recording_last_event, &mut new_steps);
                            new_steps.push(MacroStep::KeyDown(key_name));
                        }
                    } else if app.recording_held_keys.remove(&key_name) {
                        push_delay(&mut app.recording_last_event, &mut new_steps);
                        new_steps.push(MacroStep::KeyUp(key_name));
                    }
                }
                eframe::egui::Event::PointerButton {
                    pos,
                    button,
                    pressed,
                    ..
                } => {
                    if stop_rect.is_some_and(|r| r.contains(pos)) {
                        continue;
                    }
                    let btn_name = match button {
                        eframe::egui::PointerButton::Primary => Some("Left"),
                        eframe::egui::PointerButton::Secondary => Some("Right"),
                        eframe::egui::PointerButton::Middle => Some("Middle"),
                        _ => None,
                    };
                    if let Some(name) = btn_name {
                        push_delay(&mut app.recording_last_event, &mut new_steps);
                        if pressed {
                            new_steps.push(MacroStep::MouseDown(name.to_string()));
                        } else {
                            new_steps.push(MacroStep::MouseUp(name.to_string()));
                        }
                    }
                }
                _ => {}
            }
        }

        if !new_steps.is_empty() {
            if let Some(sel_idx) = app.selected_macro_idx {
                if let Some(m) = app.macros.get_mut(sel_idx) {
                    m.steps.extend(new_steps);
                    macros_dirty = true;
                }
            }
        }

        if stop_recording {
            let held: Vec<String> = app.recording_held_keys.drain().collect();
            let mut total_steps = 0usize;
            if let Some(sel_idx) = app.selected_macro_idx {
                if let Some(m) = app.macros.get_mut(sel_idx) {
                    for k in held {
                        m.steps.push(MacroStep::KeyUp(k));
                    }
                    total_steps = m.steps.len();
                }
            }
            app.recording_key_mode = false;
            app.recording_last_event = None;
            app.recording_prev_mods = eframe::egui::Modifiers::NONE;
            app.recording_stop_rect = None;
            macros_dirty = true;
            app.set_info(format!("Recording stopped ({total_steps} steps)"));
        }
    }

    page_header(
        ui,
        "Macro Settings",
        "Record, edit and bind custom keyboard and mouse sequences.",
        |_ui| {},
    );

    let total_w = ui.available_width();

    /* Narrow windows: stack the macro list above the editor instead of squeezing both */
    if total_w < 680.0 {
        macros_dirty |= render_macro_list(ui, app, total_w);
        ui.add_space(14.0);
        macros_dirty |= render_macro_editor(ui, app);
        if macros_dirty {
            app.sync_and_save_macros();
        }
        return;
    }

    let right_w = (total_w - LIST_COL_W - COL_GAP).max(300.0);

    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(COL_GAP, 0.0);
        ui.allocate_ui_with_layout(Vec2::new(LIST_COL_W, 0.0), Layout::top_down(Align::LEFT), |ui| {
            ui.set_width(LIST_COL_W);
            macros_dirty |= render_macro_list(ui, app, LIST_COL_W);
        });
        ui.allocate_ui_with_layout(Vec2::new(right_w, 0.0), Layout::top_down(Align::LEFT), |ui| {
            ui.set_width(right_w);
            macros_dirty |= render_macro_editor(ui, app);
        });
    });

    if macros_dirty {
        app.sync_and_save_macros();
    }
}

fn trigger_label(mode: MacroTriggerMode) -> &'static str {
    match mode {
        MacroTriggerMode::Once => "Single run",
        MacroTriggerMode::HoldToRepeat => "Hold to repeat",
        MacroTriggerMode::Toggle => "Toggle loop",
    }
}

/* Left column: "+ New macro", macro cards, and JSON import/export */
fn render_macro_list(ui: &mut Ui, app: &mut AtkControlApp, width: f32) -> bool {
    let mut dirty = false;
    ui.spacing_mut().item_spacing.y = 8.0;

    if button_ex(ui, "New macro", ButtonKind::Primary, true, Some(width), Some(Glyph::Plus)).clicked() {
        let new_id = format!("macro_{}", app.macros.len() + 1);
        let new_name = format!("Macro {}", app.macros.len() + 1);
        app.macros.push(MacroItem {
            id: new_id,
            name: new_name,
            repeat_count: 1,
            trigger_mode: MacroTriggerMode::Once,
            steps: vec![
                MacroStep::KeyDown("Space".to_string()),
                MacroStep::DelayMs(20),
                MacroStep::KeyUp("Space".to_string()),
            ],
        });
        app.selected_macro_idx = Some(app.macros.len() - 1);
        app.set_status("Created new macro", false);
        dirty = true;
    }

    let mut delete_idx = None;
    let mut select_idx = None;

    for (idx, m) in app.macros.iter().enumerate() {
        let is_selected = app.selected_macro_idx == Some(idx);
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 56.0), Sense::click());
        let hovered = resp.hovered();

        let (fill, stroke) = if is_selected {
            (COLOR_ACCENT_TINT, Stroke::new(1.2_f32, COLOR_ACCENT))
        } else if hovered {
            (COLOR_ROW_BG, Stroke::new(1.0_f32, Color32::from_rgb(68, 75, 90)))
        } else {
            (COLOR_CARD_BG, Stroke::new(1.0_f32, COLOR_BORDER))
        };
        ui.painter().rect(rect, Rounding::same(12.0), fill, stroke);

        ui.painter().text(
            Pos2::new(rect.left() + 14.0, rect.top() + 21.0),
            Align2::LEFT_CENTER,
            &m.name,
            if is_selected {
                font_semibold(14.0)
            } else {
                FontId::proportional(14.0)
            },
            if is_selected { COLOR_TEXT_PRIMARY } else { Color32::from_gray(208) },
        );
        ui.painter().text(
            Pos2::new(rect.left() + 14.0, rect.top() + 39.0),
            Align2::LEFT_CENTER,
            format!("{} steps · {}", m.steps.len(), trigger_label(m.trigger_mode)),
            FontId::proportional(11.5),
            COLOR_TEXT_MUTED,
        );

        /* Trash button on the right */
        let del_rect = Rect::from_center_size(Pos2::new(rect.right() - 22.0, rect.center().y), Vec2::splat(26.0));
        let del_resp = ui.interact(del_rect, ui.id().with(("macro_delete", idx)), Sense::click());
        let del_color = if del_resp.hovered() { COLOR_DANGER } else { Color32::from_gray(128) };
        draw_glyph(ui.painter(), del_rect, Glyph::Trash, del_color);
        let del_resp = del_resp.on_hover_text("Delete macro");

        if del_resp.hovered() || hovered {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if del_resp.clicked() {
            delete_idx = Some(idx);
        } else if resp.clicked() {
            select_idx = Some(idx);
        }
    }

    if let Some(idx) = select_idx {
        app.selected_macro_idx = Some(idx);
    }
    if let Some(idx) = delete_idx {
        if idx < app.macros.len() {
            app.macros.remove(idx);
            app.selected_macro_idx = if app.macros.is_empty() {
                None
            } else {
                Some(idx.min(app.macros.len() - 1))
            };
            app.recording_key_mode = false;
            app.recording_last_event = None;
            app.recording_held_keys.clear();
            app.recording_stop_rect = None;
            app.set_status("Macro deleted", false);
            dirty = true;
        }
    }

    ui.add_space(4.0);
    let half = ((width - 8.0) / 2.0).floor();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
        if button_ex(ui, "Export JSON", ButtonKind::Ghost, true, Some(half), None).clicked() {
            app.open_export_macros_dialog();
        }
        if button_ex(ui, "Import JSON", ButtonKind::Ghost, true, Some(half), None).clicked() {
            app.open_import_macros_dialog();
        }
    });
    dirty
}

/* Badge label, detail text, background fill, and foreground color for each step kind */
fn step_visual(step: &MacroStep) -> (&'static str, String, Color32, Color32) {
    let mouse_bg = Color32::from_rgb(46, 56, 65);
    let wait_bg = Color32::from_rgb(48, 58, 58);
    let key_bg = Color32::from_rgb(50, 48, 60);
    let key_fg = Color32::from_rgb(176, 166, 212);
    match step {
        MacroStep::MouseDown(b) => ("MOUSE DOWN", format!("{} button", b), mouse_bg, COLOR_INFO),
        MacroStep::MouseUp(b) => ("MOUSE UP", format!("{} button", b), mouse_bg, COLOR_INFO),
        MacroStep::KeyDown(k) => ("KEY DOWN", k.clone(), key_bg, key_fg),
        MacroStep::KeyUp(k) => ("KEY UP", k.clone(), key_bg, key_fg),
        MacroStep::KeyPress(k) => ("KEY PRESS", k.clone(), key_bg, key_fg),
        MacroStep::DelayMs(ms) => ("WAIT", format!("{} ms", ms), wait_bg, COLOR_SUCCESS),
    }
}

#[derive(Clone, Copy)]
enum StepAction {
    Up,
    Down,
    Remove,
}

/* One sequence row: index, kind badge, detail (inline editable for WAIT), and reorder / remove controls */
fn render_step_row(ui: &mut Ui, idx: usize, total: usize, step: &mut MacroStep, width: f32) -> (Option<StepAction>, bool) {
    let mut edited = false;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 42.0), Sense::hover());
    ui.painter().rect(
        rect,
        Rounding::same(10.0),
        COLOR_ROW_BG,
        Stroke::new(1.0_f32, COLOR_BORDER),
    );

    let (kind, detail, badge_bg, badge_fg) = step_visual(step);

    ui.painter().text(
        Pos2::new(rect.left() + 16.0, rect.center().y),
        Align2::LEFT_CENTER,
        (idx + 1).to_string(),
        FontId::proportional(12.5),
        COLOR_TEXT_DIM,
    );

    let badge_rect = Rect::from_min_size(
        Pos2::new(rect.left() + 38.0, rect.center().y - 10.5),
        Vec2::new(88.0, 21.0),
    );
    badge_tinted(ui.painter(), badge_rect, kind, badge_bg, badge_fg);

    if let MacroStep::DelayMs(ms) = step {
        let edit_rect = Rect::from_min_size(
            Pos2::new(badge_rect.right() + 12.0, rect.center().y - 13.0),
            Vec2::new(86.0, 26.0),
        );
        ui.allocate_new_ui(eframe::egui::UiBuilder::new().max_rect(edit_rect), |child_ui| {
            crate::ui_kit::with_input_style(child_ui, |ui| {
                let resp = ui.add_sized(
                    Vec2::new(86.0, 26.0),
                    eframe::egui::DragValue::new(ms)
                        .range(1..=5000)
                        .suffix(" ms"),
                );
                if resp.changed() {
                    edited = true;
                }
            });
        });
    } else {
        ui.painter().text(
            Pos2::new(badge_rect.right() + 14.0, rect.center().y),
            Align2::LEFT_CENTER,
            detail,
            FontId::proportional(13.5),
            COLOR_TEXT_PRIMARY,
        );
    }

    /* Controls: [up] [down] [trash] with fixed slots so rows stay aligned */
    let mut action = None;
    let slot = |n: f32| Rect::from_center_size(Pos2::new(rect.right() - 22.0 - n * 28.0, rect.center().y), Vec2::splat(24.0));
    let base_id = ui.id().with(("macro_step", idx));

    let trash_rect = slot(0.0);
    let trash = ui.interact(trash_rect, base_id.with("trash"), Sense::click());
    draw_glyph(
        ui.painter(),
        trash_rect,
        Glyph::Trash,
        if trash.hovered() { COLOR_DANGER } else { Color32::from_rgb(175, 112, 118) },
    );
    if trash.clicked() {
        action = Some(StepAction::Remove);
    }

    if idx + 1 < total {
        let down_rect = slot(1.0);
        let down = ui.interact(down_rect, base_id.with("down"), Sense::click());
        draw_glyph(
            ui.painter(),
            down_rect,
            Glyph::ChevronDown,
            if down.hovered() { Color32::WHITE } else { Color32::from_gray(128) },
        );
        if down.clicked() {
            action = Some(StepAction::Down);
        }
        if down.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
    }

    if idx > 0 {
        let up_rect = slot(2.0);
        let up = ui.interact(up_rect, base_id.with("up"), Sense::click());
        draw_glyph(
            ui.painter(),
            up_rect,
            Glyph::ChevronUp,
            if up.hovered() { Color32::WHITE } else { Color32::from_gray(128) },
        );
        if up.clicked() {
            action = Some(StepAction::Up);
        }
        if up.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
    }

    if trash.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    (action, edited)
}

/* Right column: name, trigger mode, sequence and the add-step toolbox */
fn render_macro_editor(ui: &mut Ui, app: &mut AtkControlApp) -> bool {
    let mut dirty = false;
    let sel_idx = match app.selected_macro_idx {
        Some(i) if i < app.macros.len() => i,
        _ => {
            card(ui, |ui| {
                ui.label(
                    RichText::new("No macro selected. Create or select a macro from the list on the left.")
                        .size(13.5)
                        .color(COLOR_TEXT_MUTED),
                );
            });
            return false;
        }
    };

    card(ui, |ui| {
        let w = ui.available_width();
        let m = &mut app.macros[sel_idx];

        /* Name */
        section_label(ui, "Macro name");
        ui.add_space(4.0);
        if text_input(ui, &mut m.name, "Macro name", w).changed() {
            dirty = true;
        }
        ui.add_space(16.0);

        /* Trigger mode + repeat count */
        let mut repeat_changed = false;
        let mut repeat_block = |ui: &mut Ui, m: &mut MacroItem| {
            section_label(ui, "Repeat count");
            ui.add_space(4.0);
            ui.add_enabled_ui(m.trigger_mode == MacroTriggerMode::Once, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(10.0, 0.0);
                    repeat_changed |= slim_slider_u32(ui, 110.0, &mut m.repeat_count, 1, 50);
                    repeat_changed |= value_box(ui, &mut m.repeat_count, 1, 50, 52.0);
                });
            });
        };

        let trigger_options = [
            (MacroTriggerMode::Once, "Single run"),
            (MacroTriggerMode::HoldToRepeat, "Hold to repeat"),
            (MacroTriggerMode::Toggle, "Toggle loop"),
        ];

        if w >= 520.0 {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(24.0, 0.0);
                ui.vertical(|ui| {
                    section_label(ui, "Trigger mode");
                    ui.add_space(4.0);
                    if segmented(ui, "macro_trigger", &trigger_options, &mut m.trigger_mode) {
                        dirty = true;
                    }
                });
                ui.vertical(|ui| {
                    repeat_block(ui, m);
                });
            });
        } else {
            section_label(ui, "Trigger mode");
            ui.add_space(4.0);
            if segmented(ui, "macro_trigger", &trigger_options, &mut m.trigger_mode) {
                dirty = true;
            }
            ui.add_space(12.0);
            repeat_block(ui, m);
        }
        dirty |= repeat_changed;

        ui.add_space(18.0);

        /* Sequence header */
        let total_delay: u32 = m
            .steps
            .iter()
            .map(|s| if let MacroStep::DelayMs(ms) = s { *ms } else { 0 })
            .sum();
        let mut clear_all = false;
        ui.horizontal(|ui| {
            section_label(ui, "Sequence");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if !m.steps.is_empty() && chip(ui, "Clear", false, true).clicked() {
                    clear_all = true;
                }
                ui.label(
                    RichText::new(format!("{} steps · about {} ms per run", m.steps.len(), total_delay))
                        .size(12.0)
                        .color(COLOR_TEXT_MUTED),
                );
            });
        });
        ui.add_space(6.0);

        if m.steps.is_empty() {
            ui.label(
                RichText::new("Sequence is empty. Record or add actions below.")
                    .size(12.5)
                    .italics()
                    .color(COLOR_TEXT_MUTED),
            );
        }

        let total_steps = m.steps.len();
        let mut pending: Option<(usize, StepAction)> = None;
        ui.spacing_mut().item_spacing.y = 6.0;
        for (i, step) in m.steps.iter_mut().enumerate() {
            let (act, edited) = render_step_row(ui, i, total_steps, step, w);
            dirty |= edited;
            if let Some(a) = act {
                pending = Some((i, a));
            }
        }
        if let Some((i, a)) = pending {
            match a {
                StepAction::Remove => {
                    m.steps.remove(i);
                }
                StepAction::Up if i > 0 => m.steps.swap(i, i - 1),
                StepAction::Down if i + 1 < m.steps.len() => m.steps.swap(i, i + 1),
                _ => {}
            }
            dirty = true;
        }
        if clear_all {
            m.steps.clear();
            dirty = true;
        }

        ui.add_space(12.0);
        let sep_rect = Rect::from_min_size(ui.cursor().min, Vec2::new(w, 1.0));
        ui.painter().rect_filled(sep_rect, Rounding::ZERO, COLOR_BORDER);
        ui.add_space(14.0);

        /* Add step toolbox */
        section_label(ui, "Add step");
        ui.add_space(6.0);
        ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);

        let record_w = 188.0_f32;
        let add_w = 64.0_f32;
        let input_w = (w - record_w - add_w - 16.0).max(90.0);
        let mut key_to_add: Option<String> = None;
        let mut key_down_only: Option<String> = None;
        let mut key_up_only: Option<String> = None;
        let step_count_now = m.steps.len();

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
            if app.recording_key_mode {
                let stop_btn = button_ex(ui, "Stop recording", ButtonKind::Danger, true, Some(record_w), Some(Glyph::Dot));
                app.recording_stop_rect = Some(stop_btn.rect);
                if stop_btn.clicked() {
                    let held: Vec<String> = app.recording_held_keys.drain().collect();
                    for k in held {
                        m.steps.push(MacroStep::KeyUp(k));
                    }
                    app.recording_key_mode = false;
                    app.recording_last_event = None;
                    app.recording_prev_mods = eframe::egui::Modifiers::NONE;
                    app.recording_stop_rect = None;
                    dirty = true;
                }
                ui.label(
                    RichText::new(format!("Recording · {step_count_now} steps · Esc to stop"))
                        .size(12.0)
                        .color(COLOR_TEXT_MUTED),
                );
            } else {
                app.recording_stop_rect = None;
                if button_ex(ui, "Record sequence", ButtonKind::Accent, true, Some(record_w), Some(Glyph::Dot)).clicked() {
                    app.recording_key_mode = true;
                    app.recording_last_event = None;
                    app.recording_held_keys.clear();
                    app.recording_prev_mods = ui.input(|i| i.modifiers);
                }
                text_input(ui, &mut app.new_macro_key_input, "Type a key: G, F1, Space, Enter…", input_w);
                let has_key = !app.new_macro_key_input.trim().is_empty();
                if button_ex(ui, "Add", ButtonKind::Ghost, has_key, Some(add_w), None).clicked() {
                    key_to_add = Some(app.new_macro_key_input.trim().to_string());
                }
            }
        });

        let typed = app.new_macro_key_input.trim().to_string();
        if !typed.is_empty() && !app.recording_key_mode {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
                ui.label(RichText::new("Only one event:").size(12.0).color(COLOR_TEXT_MUTED));
                if chip(ui, &format!("+ {} down", typed), false, true).clicked() {
                    key_down_only = Some(typed.clone());
                }
                if chip(ui, &format!("+ {} up", typed), false, true).clicked() {
                    key_up_only = Some(typed.clone());
                }
            });
        }

        if let Some(k) = key_to_add {
            m.steps.push(MacroStep::KeyDown(k.clone()));
            m.steps.push(MacroStep::DelayMs(20));
            m.steps.push(MacroStep::KeyUp(k));
            dirty = true;
        }
        if let Some(k) = key_down_only {
            m.steps.push(MacroStep::KeyDown(k));
            dirty = true;
        }
        if let Some(k) = key_up_only {
            m.steps.push(MacroStep::KeyUp(k));
            dirty = true;
        }

        /* Quick keys */
        ui.add_space(4.0);
        ui.label(RichText::new("Quick keys").size(12.0).color(COLOR_TEXT_MUTED));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
            for &k in &[
                "W", "A", "S", "D", "Q", "E", "R", "F", "G", "C", "V", "1", "2", "3", "4", "Space", "Shift", "Ctrl",
                "Alt", "Tab", "Enter",
            ] {
                if chip(ui, k, false, false).clicked() {
                    m.steps.push(MacroStep::KeyDown(k.to_string()));
                    m.steps.push(MacroStep::DelayMs(20));
                    m.steps.push(MacroStep::KeyUp(k.to_string()));
                    dirty = true;
                }
            }
        });

        /* Mouse clicks */
        ui.add_space(4.0);
        ui.label(RichText::new("Mouse").size(12.0).color(COLOR_TEXT_MUTED));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
            for button_name in ["Left", "Right", "Middle"] {
                if chip(ui, &format!("+ {} click", button_name), false, true).clicked() {
                    m.steps.push(MacroStep::MouseDown(button_name.to_string()));
                    m.steps.push(MacroStep::DelayMs(20));
                    m.steps.push(MacroStep::MouseUp(button_name.to_string()));
                    dirty = true;
                }
            }
        });

        /* Delays */
        ui.add_space(4.0);
        ui.label(RichText::new("Wait").size(12.0).color(COLOR_TEXT_MUTED));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
            for ms in [15_u32, 30, 50, 100, 250] {
                if chip(ui, &format!("+ {} ms", ms), false, true).clicked() {
                    m.steps.push(MacroStep::DelayMs(ms));
                    dirty = true;
                }
            }
        });
    });
    dirty
}

fn format_egui_key(key: eframe::egui::Key) -> String {
    use eframe::egui::Key;
    match key {
        Key::Space => "Space".to_string(),
        Key::Enter => "Enter".to_string(),
        Key::Tab => "Tab".to_string(),
        Key::Backspace => "Backspace".to_string(),
        Key::Delete => "Delete".to_string(),
        Key::Insert => "Insert".to_string(),
        Key::Home => "Home".to_string(),
        Key::End => "End".to_string(),
        Key::PageUp => "PageUp".to_string(),
        Key::PageDown => "PageDown".to_string(),
        Key::ArrowUp => "Up".to_string(),
        Key::ArrowDown => "Down".to_string(),
        Key::ArrowLeft => "Left".to_string(),
        Key::ArrowRight => "Right".to_string(),
        Key::Num0 => "0".to_string(),
        Key::Num1 => "1".to_string(),
        Key::Num2 => "2".to_string(),
        Key::Num3 => "3".to_string(),
        Key::Num4 => "4".to_string(),
        Key::Num5 => "5".to_string(),
        Key::Num6 => "6".to_string(),
        Key::Num7 => "7".to_string(),
        Key::Num8 => "8".to_string(),
        Key::Num9 => "9".to_string(),
        Key::A => "A".to_string(),
        Key::B => "B".to_string(),
        Key::C => "C".to_string(),
        Key::D => "D".to_string(),
        Key::E => "E".to_string(),
        Key::F => "F".to_string(),
        Key::G => "G".to_string(),
        Key::H => "H".to_string(),
        Key::I => "I".to_string(),
        Key::J => "J".to_string(),
        Key::K => "K".to_string(),
        Key::L => "L".to_string(),
        Key::M => "M".to_string(),
        Key::N => "N".to_string(),
        Key::O => "O".to_string(),
        Key::P => "P".to_string(),
        Key::Q => "Q".to_string(),
        Key::R => "R".to_string(),
        Key::S => "S".to_string(),
        Key::T => "T".to_string(),
        Key::U => "U".to_string(),
        Key::V => "V".to_string(),
        Key::W => "W".to_string(),
        Key::X => "X".to_string(),
        Key::Y => "Y".to_string(),
        Key::Z => "Z".to_string(),
        Key::F1 => "F1".to_string(),
        Key::F2 => "F2".to_string(),
        Key::F3 => "F3".to_string(),
        Key::F4 => "F4".to_string(),
        Key::F5 => "F5".to_string(),
        Key::F6 => "F6".to_string(),
        Key::F7 => "F7".to_string(),
        Key::F8 => "F8".to_string(),
        Key::F9 => "F9".to_string(),
        Key::F10 => "F10".to_string(),
        Key::F11 => "F11".to_string(),
        Key::F12 => "F12".to_string(),
        _ => format!("{:?}", key),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui_kit::test_support::content_overflow;

    const WIDTHS: [f32; 3] = [852.0, 1008.0, 1670.0];

    fn sample_macro() -> MacroItem {
        MacroItem {
            id: "rapid".to_string(),
            name: "Rapid Fire (LMB Spam)".to_string(),
            repeat_count: 5,
            trigger_mode: MacroTriggerMode::Once,
            steps: vec![
                MacroStep::MouseDown("Left".to_string()),
                MacroStep::DelayMs(20),
                MacroStep::MouseUp("Left".to_string()),
                MacroStep::DelayMs(30),
                MacroStep::KeyPress("Space".to_string()),
            ],
        }
    }

    #[test]
    fn test_macro_view_fits_at_all_widths() {
        let mut failures = Vec::new();
        for &w in &WIDTHS {
            let mut app = AtkControlApp::new();
            app.macros = vec![sample_macro(), sample_macro()];
            app.selected_macro_idx = Some(0);
            let overflow = content_overflow(w, 780.0, |ui| render_macro_view(ui, &mut app));
            if overflow > 1.0 {
                failures.push(format!("{w}pt wide: overflow {overflow}pt"));
            }
        }
        assert!(failures.is_empty(), "Macro view overflows: {failures:?}");
    }

    #[test]
    fn test_macro_view_handles_empty_state() {
        let mut app = AtkControlApp::new();
        app.macros.clear();
        app.selected_macro_idx = None;
        let overflow = content_overflow(1008.0, 780.0, |ui| render_macro_view(ui, &mut app));
        assert!(overflow <= 1.0, "Empty macro view overflows by {overflow}pt");
    }
}
