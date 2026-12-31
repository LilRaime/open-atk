/* Persistence, portable JSON profile/macro import-export, and native file dialog handlers. */

use crate::file_dialog::{spawn_file_dialog, FileDialogKind};
use crate::models::{DeviceAction, MacroItem, PersistedMacros};
use crate::preferences::app_data_dir;
use crate::state::AtkControlApp;
use atk_profile::{ExportedProfile, StageDpiEntry};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/* Loads persisted macros and macro-to-button bindings from a JSON file */
pub fn load_persisted_macros(path: &Path) -> Option<PersistedMacros> {
    let content = std::fs::read_to_string(path).ok()?;
    serde_json::from_str::<PersistedMacros>(&content).ok()
}

/* Saves macros and macro-to-button bindings to a JSON file */
pub fn save_persisted_macros(path: &Path, data: &PersistedMacros) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let json = serde_json::to_string_pretty(data)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    std::fs::write(path, json)
}

pub fn macros_file_path() -> PathBuf {
    app_data_dir().join("macros.json")
}

pub fn sanitize_profile_filename(name: &str) -> String {
    let mut out = String::new();
    for ch in name.trim().chars() {
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' || ch == ' ' {
            out.push(ch);
        }
    }
    let cleaned = out.trim().replace(' ', "_");
    if cleaned.is_empty() {
        "profile".to_string()
    } else {
        cleaned.chars().take(48).collect()
    }
}

impl AtkControlApp {
    /* Syncs edited macros into the active global hook and persists them to app_data_dir */
    pub fn sync_and_save_macros(&self) {
        let mut button_bindings = HashMap::new();
        let bindings = crate::macro_player::get_global_macro_bindings();
        if let Ok(mut guard) = bindings.write() {
            for (idx, btn) in self.mouse.buttons.iter().enumerate() {
                if let Some(name) = btn.action.strip_prefix("Macro:") {
                    let trimmed = name.trim();
                    button_bindings.insert(idx, trimmed.to_string());
                    if let Some(item) = self.macros.iter().find(|m| m.name == trimmed).cloned() {
                        guard.insert(idx, item);
                    }
                }
            }
        }
        if !cfg!(test) {
            let data = PersistedMacros {
                macros: self.macros.clone(),
                button_bindings,
            };
            let _ = save_persisted_macros(&macros_file_path(), &data);
        }
    }

    pub fn open_export_profile_dialog(&mut self) {
        if let Some(tx) = &self.file_dialog_tx {
            let default_name = format!(
                "{}_profile.json",
                sanitize_profile_filename(&self.mouse.model_name)
            );
            spawn_file_dialog(FileDialogKind::ExportProfile, &default_name, tx.clone());
        }
    }

    pub fn open_import_profile_dialog(&mut self) {
        if let Some(tx) = &self.file_dialog_tx {
            spawn_file_dialog(
                FileDialogKind::ImportProfile,
                "open_atk_profile.json",
                tx.clone(),
            );
        }
    }

    pub fn open_export_macros_dialog(&mut self) {
        if let Some(tx) = &self.file_dialog_tx {
            spawn_file_dialog(
                FileDialogKind::ExportMacros,
                "open_atk_macros.json",
                tx.clone(),
            );
        }
    }

    pub fn open_import_macros_dialog(&mut self) {
        if let Some(tx) = &self.file_dialog_tx {
            spawn_file_dialog(
                FileDialogKind::ImportMacros,
                "open_atk_macros.json",
                tx.clone(),
            );
        }
    }

    pub fn drain_file_dialog_results(&mut self) {
        let mut results = Vec::new();
        if let Some(rx) = &self.file_dialog_rx {
            while let Ok(res) = rx.try_recv() {
                results.push(res);
            }
        }
        for res in results {
            if let Some(path) = res.path {
                match res.kind {
                    FileDialogKind::ExportProfile => self.export_profile_to_path(&path),
                    FileDialogKind::ImportProfile => self.import_profile_from_path(&path),
                    FileDialogKind::ExportMacros => self.export_macros_to_path(&path),
                    FileDialogKind::ImportMacros => self.import_macros_from_path(&path),
                }
            }
        }
    }

    pub fn build_exported_profile(&self, name: &str) -> ExportedProfile {
        let count = self.mouse.stage_count.clamp(1, 6) as usize;
        let mut stages_dpi = Vec::with_capacity(count);
        for idx in 0..count {
            let (x, y) = self.mouse.stages_dpi.get(idx).copied().unwrap_or((800, 800));
            let (r, g, b) = self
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
        ExportedProfile {
            model: self.mouse.model_name.clone(),
            profile_name: name.to_string(),
            polling_rate_hz: self.mouse.polling_rate,
            active_stage: self.mouse.active_stage + 1,
            stage_count: self.mouse.stage_count,
            stages_dpi,
            lod_mm: match self.mouse.lod_code {
                3 => 0.7,
                2 => 2.0,
                _ => 1.0,
            },
            debounce_ms: self.mouse.debounce_ms,
            motion_sync: self.mouse.motion_sync,
            straight_line_correction: self.mouse.straight_line_correction,
            ripple_control: self.mouse.ripple_control,
            ultra_long_range: self.mouse.ultra_long_range,
            sleep_time_idx: self.mouse.sleep_time_idx,
            dpi_light_mode: self.mouse.dpi_light_mode,
            dpi_light_brightness: self.mouse.dpi_light_brightness,
            dpi_light_speed: self.mouse.dpi_light_speed,
            button_mappings: self.mouse.buttons.iter().map(|b| b.action.clone()).collect(),
        }
    }

    pub fn apply_exported_profile(&mut self, profile: &ExportedProfile) {
        let target_count = profile.stage_count.clamp(1, 6);
        self.mouse.stage_count = target_count;
        if let Some(tx) = &self.action_tx {
            let _ = tx.send(DeviceAction::SetStageCount(target_count));
        }
        for entry in &profile.stages_dpi {
            if entry.stage >= 1 && entry.stage <= target_count {
                let idx = entry.stage - 1;
                self.apply_dpi(idx, entry.x, entry.y);
                self.apply_stage_color(
                    idx,
                    entry.color_rgb[0],
                    entry.color_rgb[1],
                    entry.color_rgb[2],
                );
            }
        }
        let active_zero_based = profile.active_stage.saturating_sub(1).min(target_count - 1);
        self.apply_active_stage(active_zero_based);
        self.apply_polling(profile.polling_rate_hz);

        let lod_code = if profile.lod_mm <= 0.85 {
            3
        } else if profile.lod_mm >= 1.5 {
            2
        } else {
            1
        };
        self.apply_lod(lod_code);
        self.apply_debounce(profile.debounce_ms);
        self.apply_motion_sync(profile.motion_sync);
        self.apply_straight_line(profile.straight_line_correction);
        self.apply_ripple_control(profile.ripple_control);
        self.apply_ultra_long_range(profile.ultra_long_range);
        self.apply_sleep_time(profile.sleep_time_idx);
        self.apply_dpi_light(
            profile.dpi_light_mode,
            profile.dpi_light_brightness,
            profile.dpi_light_speed,
        );
        for (idx, act) in profile.button_mappings.iter().enumerate() {
            if idx < self.mouse.buttons.len() {
                self.apply_button_mapping(idx, act);
            }
        }
    }

    pub fn export_profile_to_path(&mut self, path: &Path) {
        let profile = self.build_exported_profile("OpenATK Profile");
        if let Ok(json_str) = serde_json::to_string_pretty(&profile) {
            if std::fs::write(path, json_str).is_ok() {
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("profile.json");
                self.set_info(format!("Profile saved to {name}"));
            } else {
                self.set_status("Failed to save profile", true);
            }
        }
    }

    pub fn import_profile_from_path(&mut self, path: &Path) {
        match std::fs::read_to_string(path) {
            Ok(json_str) => match serde_json::from_str::<ExportedProfile>(&json_str) {
                Ok(profile) => {
                    self.apply_exported_profile(&profile);
                    self.set_status("Profile imported", false);
                }
                Err(e) => self.set_status(format!("Invalid profile JSON format: {e}"), true),
            },
            Err(_) => self.set_status("Profile file not found", true),
        }
    }

    /* Export user macros to a specific JSON file */
    pub fn export_macros_to_path(&mut self, path: &Path) {
        if let Ok(json) = serde_json::to_string_pretty(&self.macros) {
            match std::fs::write(path, json) {
                Ok(_) => {
                    let name = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("macros.json");
                    self.set_status(
                        format!("Exported {} macros to {name}", self.macros.len()),
                        false,
                    );
                }
                Err(e) => self.set_status(format!("Failed to export macros: {e}"), true),
            }
        }
    }

    /* Import user macros from a specific JSON file */
    pub fn import_macros_from_path(&mut self, path: &Path) {
        match std::fs::read_to_string(path) {
            Ok(json) => match serde_json::from_str::<Vec<MacroItem>>(&json) {
                Ok(imported) => {
                    let mut count = 0;
                    for item in imported {
                        if !self.macros.iter().any(|m| m.id == item.id) {
                            self.macros.push(item);
                            count += 1;
                        }
                    }
                    self.sync_and_save_macros();
                    let name = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("macros.json");
                    self.set_status(format!("Imported {count} new macro(s) from {name}"), false);
                }
                Err(e) => self.set_status(format!("Failed to parse macros JSON: {e}"), true),
            },
            Err(_) => self.set_status("Macros file not found", true),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{MacroStep, MacroTriggerMode};

    #[test]
    fn test_persisted_macros_roundtrip() {
        let dir = std::env::temp_dir().join(format!(
            "open_atk_macros_test_{}",
            std::process::id()
        ));
        let path = dir.join("macros.json");
        let mut bindings = HashMap::new();
        bindings.insert(3usize, "Quick Buy".to_string());
        let data = PersistedMacros {
            macros: vec![MacroItem {
                id: "quick_buy".to_string(),
                name: "Quick Buy".to_string(),
                repeat_count: 1,
                trigger_mode: MacroTriggerMode::Once,
                steps: vec![
                    MacroStep::KeyDown("B".to_string()),
                    MacroStep::DelayMs(35),
                    MacroStep::KeyUp("B".to_string()),
                ],
            }],
            button_bindings: bindings,
        };
        save_persisted_macros(&path, &data).expect("save macros");
        let loaded = load_persisted_macros(&path).expect("load macros");
        assert_eq!(loaded.macros.len(), 1);
        assert_eq!(loaded.macros[0].name, "Quick Buy");
        assert_eq!(
            loaded.button_bindings.get(&3).map(String::as_str),
            Some("Quick Buy")
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_sanitize_profile_filename() {
        assert_eq!(
            sanitize_profile_filename("CS2 / Aim: 400!"),
            "CS2__Aim_400"
        );
        assert_eq!(sanitize_profile_filename("   "), "profile");
    }
}
