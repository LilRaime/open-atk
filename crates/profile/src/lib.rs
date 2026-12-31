/* Profile definitions, sensor tuning, button mapping, and validation. */

use atk_protocol::{
    format_shortcut_combo, parse_shortcut_combo, ButtonAction, DpiConfig, ExtendedAction,
    MouseButton, PollingRate,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use thiserror::Error;

#[derive(Error, Debug, PartialEq, Eq)]
pub enum ProfileError {
    #[error("Profile name cannot be empty")]
    EmptyName,
    #[error("Debounce time {0} ms is out of valid range (0 - 30 ms)")]
    InvalidDebounce(u8),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SensorConfig {
    /* Lift-off distance in millimeters (e.g. 1mm or 2mm) */
    pub lod_mm: u8,
    /* Button debounce time in milliseconds (0 - 30 ms) */
    pub debounce_ms: u8,
    /* Motion sync enabled */
    pub motion_sync: bool,
    /* Angle snapping enabled */
    pub angle_snapping: bool,
    /* Ripple control enabled */
    pub ripple_control: bool,
}

impl Default for SensorConfig {
    fn default() -> Self {
        Self {
            lod_mm: 1,
            debounce_ms: 4,
            motion_sync: true,
            angle_snapping: false,
            ripple_control: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub dpi: DpiConfig,
    pub polling_rate: PollingRate,
    pub sensor: SensorConfig,
    pub buttons: HashMap<MouseButton, ButtonAction>,
}

impl Profile {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Result<Self, ProfileError> {
        let name_str = name.into();
        if name_str.trim().is_empty() {
            return Err(ProfileError::EmptyName);
        }

        let mut buttons = HashMap::new();
        buttons.insert(MouseButton::Left, ButtonAction::ClickLeft);
        buttons.insert(MouseButton::Right, ButtonAction::ClickRight);
        buttons.insert(MouseButton::Middle, ButtonAction::ClickMiddle);
        buttons.insert(MouseButton::Forward, ButtonAction::BrowserForward);
        buttons.insert(MouseButton::Back, ButtonAction::BrowserBack);
        buttons.insert(MouseButton::DpiSwitch, ButtonAction::DpiCycle);

        Ok(Self {
            id: id.into(),
            name: name_str,
            dpi: DpiConfig::default_r1_pro_max(),
            polling_rate: PollingRate::Hz1000,
            sensor: SensorConfig::default(),
            buttons,
        })
    }

    pub fn validate(&self) -> Result<(), ProfileError> {
        if self.name.trim().is_empty() {
            return Err(ProfileError::EmptyName);
        }
        if self.sensor.debounce_ms > 30 {
            return Err(ProfileError::InvalidDebounce(self.sensor.debounce_ms));
        }
        Ok(())
    }
}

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

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct StageDpiEntry {
    pub stage: u8,
    pub x: u32,
    pub y: u32,
    #[serde(default = "default_stage_color")]
    pub color_rgb: [u8; 3],
}

/* Unified portable JSON profile schema shared between open-atk GUI and vxectl CLI */
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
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

/* Parses an extended keyboard shortcut ("Key: Ctrl+C") or consumer media action label */
pub fn parse_extended_button_action(action: &str) -> Option<ExtendedAction> {
    if let Some(combo) = action.strip_prefix("Key:") {
        return parse_shortcut_combo(combo.trim()).map(ExtendedAction::Keyboard);
    }
    match action.trim() {
        "Vol +" => Some(ExtendedAction::Media(0x00E9)),
        "Vol -" => Some(ExtendedAction::Media(0x00EA)),
        "Mute" => Some(ExtendedAction::Media(0x00E2)),
        "Play/Pause" => Some(ExtendedAction::Media(0x00CD)),
        "Next Track" => Some(ExtendedAction::Media(0x00B5)),
        "Prev Track" => Some(ExtendedAction::Media(0x00B6)),
        _ => None,
    }
}

/* Formats a decoded Compx17 extended slot action back into its UI/JSON label */
pub fn format_extended_button_action(ext: ExtendedAction) -> String {
    match ext {
        ExtendedAction::Keyboard(spec) => format!("Key: {}", format_shortcut_combo(spec)),
        ExtendedAction::Media(0x00E9) => "Vol +".to_string(),
        ExtendedAction::Media(0x00EA) => "Vol -".to_string(),
        ExtendedAction::Media(0x00E2) => "Mute".to_string(),
        ExtendedAction::Media(0x00CD) => "Play/Pause".to_string(),
        ExtendedAction::Media(0x00B5) => "Next Track".to_string(),
        ExtendedAction::Media(0x00B6) => "Prev Track".to_string(),
        ExtendedAction::Media(usage) => format!("Media 0x{usage:04X}"),
    }
}

/* Encode a human-readable button action label into its (key_class, val1, val2) EEPROM tuple */
pub fn encode_button_action(action: &str) -> (u8, u8, u8) {
    if action.starts_with("Macro:") || action == "Custom Macro" {
        /* Macro action class on Compx Nordic firmware */
        return (0x05, 0x01, 0x00);
    }
    if action.starts_with("Key:") || action == "Next Track" || action == "Prev Track" {
        /* Extended slot action class (keyboard shortcut or extended media key) */
        return (0x05, 0x00, 0x00);
    }
    match action {
        "Left Button" => (0x01, 0x01, 0x00),
        "Right Click" => (0x01, 0x02, 0x00),
        "Middle Key" => (0x01, 0x04, 0x00),
        "Back" => (0x01, 0x08, 0x00),
        "Advance" => (0x01, 0x10, 0x00),
        "DPI Cycle" => (0x02, 0x01, 0x00),
        "DPI Up" => (0x02, 0x02, 0x00),
        "DPI Down" => (0x02, 0x03, 0x00),
        "Stage 1" => (0x02, 0x10, 0x00),
        "Stage 2" => (0x02, 0x20, 0x00),
        "Vol +" => (0x03, 0xE9, 0x00),
        "Vol -" => (0x03, 0xEA, 0x00),
        "Mute" => (0x03, 0xE2, 0x00),
        "Play/Pause" => (0x03, 0xCD, 0x00),
        "Disabled" => (0x00, 0x00, 0x00),
        _ => (0x01, 0x01, 0x00),
    }
}

/* Decode an EEPROM (key_class, val1, val2) tuple into its human-readable action label */
pub fn decode_button_action(key_class: u8, val1: u8, val2: u8) -> String {
    match (key_class, val1, val2) {
        (0x05, 0x01, _) => "Custom Macro".to_string(),
        (0x05, _, _) => "Shortcut".to_string(),
        (0x01, 0x01, 0x00) => "Left Button".to_string(),
        (0x01, 0x02, 0x00) => "Right Click".to_string(),
        (0x01, 0x04, 0x00) => "Middle Key".to_string(),
        (0x01, 0x08, 0x00) => "Back".to_string(),
        (0x01, 0x10, 0x00) => "Advance".to_string(),
        (0x02, 0x01, 0x00) => "DPI Cycle".to_string(),
        (0x02, 0x02, 0x00) => "DPI Up".to_string(),
        (0x02, 0x03, 0x00) => "DPI Down".to_string(),
        (0x02, 0x10, 0x00) => "Stage 1".to_string(),
        (0x02, 0x20, 0x00) => "Stage 2".to_string(),
        (0x03, 0xE9, 0x00) => "Vol +".to_string(),
        (0x03, 0xEA, 0x00) => "Vol -".to_string(),
        (0x03, 0xE2, 0x00) => "Mute".to_string(),
        (0x03, 0xCD, 0x00) => "Play/Pause".to_string(),
        (0x00, 0x00, 0x00) => "Disabled".to_string(),
        _ => "Custom".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exported_profile_json_roundtrip() {
        let profile = ExportedProfile {
            model: "VXE R1 Pro Max".to_string(),
            profile_name: "CS2".to_string(),
            polling_rate_hz: 1000,
            active_stage: 2,
            stage_count: 2,
            stages_dpi: vec![
                StageDpiEntry {
                    stage: 1,
                    x: 400,
                    y: 400,
                    color_rgb: [255, 0, 0],
                },
                StageDpiEntry {
                    stage: 2,
                    x: 800,
                    y: 1200,
                    color_rgb: [0, 128, 255],
                },
            ],
            lod_mm: 1.0,
            debounce_ms: 4,
            motion_sync: true,
            straight_line_correction: false,
            ripple_control: false,
            ultra_long_range: true,
            sleep_time_idx: 2,
            dpi_light_mode: 1,
            dpi_light_brightness: 2,
            dpi_light_speed: 1,
            button_mappings: vec!["Left Button".to_string(), "Right Click".to_string()],
        };

        let json = serde_json::to_string_pretty(&profile).expect("serialize profile");
        let decoded: ExportedProfile = serde_json::from_str(&json).expect("deserialize profile");
        assert_eq!(decoded, profile);
    }

    #[test]
    fn test_exported_profile_legacy_defaults() {
        let legacy_json = r#"{
            "model": "VXE R1SE+",
            "polling_rate_hz": 1000,
            "active_stage": 1,
            "stage_count": 1,
            "stages_dpi": [{ "stage": 1, "x": 800, "y": 800 }],
            "lod_mm": 1.0,
            "debounce_ms": 8,
            "motion_sync": true
        }"#;

        let decoded: ExportedProfile = serde_json::from_str(legacy_json).expect("parse legacy json");
        assert_eq!(decoded.profile_name, "OpenATK Profile");
        assert_eq!(decoded.stages_dpi[0].color_rgb, [255, 255, 255]);
        assert_eq!(decoded.sleep_time_idx, 1);
        assert_eq!(decoded.dpi_light_mode, 0);
        assert_eq!(decoded.dpi_light_brightness, 2);
        assert_eq!(decoded.dpi_light_speed, 1);
        assert!(decoded.button_mappings.is_empty());
    }

    #[test]
    fn test_button_action_codec_roundtrip() {
        let actions = [
            "Left Button",
            "Right Click",
            "Middle Key",
            "Back",
            "Advance",
            "DPI Cycle",
            "DPI Up",
            "DPI Down",
            "Stage 1",
            "Stage 2",
            "Vol +",
            "Vol -",
            "Mute",
            "Play/Pause",
            "Disabled",
            "Custom Macro",
        ];
        for action in actions {
            let (kc, v1, v2) = encode_button_action(action);
            assert_eq!(decode_button_action(kc, v1, v2), action);
        }
        assert_eq!(encode_button_action("Macro: Rapid Fire"), (0x05, 0x01, 0x00));
    }

    #[test]
    fn test_extended_button_action_label_roundtrip() {
        for label in ["Key: Ctrl+C", "Key: F13", "Vol +", "Next Track", "Prev Track"] {
            let ext = parse_extended_button_action(label)
                .unwrap_or_else(|| panic!("expected extended action for {label}"));
            assert_eq!(format_extended_button_action(ext), label);
        }
        assert_eq!(encode_button_action("Key: Ctrl+C"), (0x05, 0x00, 0x00));
        assert_eq!(encode_button_action("Next Track"), (0x05, 0x00, 0x00));
        assert_eq!(decode_button_action(0x05, 0x00, 0x00), "Shortcut");
    }
}

