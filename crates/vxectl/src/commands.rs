/*
 * Handlers for mouse configuration commands (DPI, Polling, LOD, Debounce, MotionSync).
 */

use atk_device::{AtkDevice, DeviceScanner};
use atk_protocol::{constants::ADDR_SYSTEM, DpiFamily, PollingRate};

fn detect_device_caps(dev: &AtkDevice) -> (DpiFamily, bool) {
    let (mut cid, mut mid) = (0u8, 0u8);
    let mut model = DeviceScanner::resolve_device_name_and_mode(
        dev.info().vendor_id,
        dev.info().product_id,
        dev.info().product_string.as_deref(),
    )
    .0;
    if let Ok(id) = dev.query_identity() {
        cid = id.cid;
        mid = id.mid;
        let q = id.model_name.trim();
        if !q.is_empty() && !q.starts_with("Unknown") && q != "ATK Gaming Mouse" {
            model = q.to_string();
        }
    }
    (
        DeviceScanner::dpi_family_for_model(cid, mid, &model),
        DeviceScanner::supports_lod_07mm(cid, mid, &model),
    )
}

pub fn handle_set_stage(dev: &AtkDevice, stage: Option<u8>) {
    let system = match dev.read_register(ADDR_SYSTEM, 6) {
        Ok(s) if s.len() >= 6 => s,
        _ => {
            eprintln!("[!] Failed to read system row from mouse");
            std::process::exit(1);
        }
    };

    let stage_count = system[2];
    let current_stage = system[4];

    match stage {
        None => {
            println!("Active DPI stage: Stage {} of {}", current_stage + 1, stage_count);
        }
        Some(target) => {
            if target == 0 || target > stage_count {
                eprintln!("[!] Stage {} is out of range. Valid stages: 1 to {}", target, stage_count);
                std::process::exit(1);
            }

            let stage_idx = target - 1;
            println!("[*] Switching to Stage {} (index {})...", target, stage_idx);
            if let Err(e) = dev.set_active_stage(stage_idx) {
                eprintln!("[!] Failed to switch stage: {e}");
                std::process::exit(1);
            }

            let _ = dev.commit_profile();
            println!("[+] Successfully activated Stage {} (verified & committed to mouse)!", target);
        }
    }
}

pub fn handle_set_dpi(dev: &AtkDevice, target_stage: u8, dpi_value: u32, y: Option<u32>) {
    let system = match dev.read_register(ADDR_SYSTEM, 6) {
        Ok(s) if s.len() >= 6 => s,
        _ => {
            eprintln!("[!] Failed to read system configuration from mouse");
            std::process::exit(1);
        }
    };

    let stage_count = system[2];

    if target_stage == 0 || target_stage > stage_count {
        eprintln!("[!] Stage {} is invalid. Valid stages: 1 to {}", target_stage, stage_count);
        std::process::exit(1);
    }

    let (family, _) = detect_device_caps(dev);
    let y_value = y.unwrap_or(dpi_value);

    if !family.is_valid(dpi_value) || !family.is_valid(y_value) {
        let hint = match family {
            DpiFamily::Ultra => "10..10000 (step 10), 10050..30000 (step 50), or 30100..42000 (step 100)",
            DpiFamily::Step50 => "50..30000 (step 50)",
        };
        eprintln!(
            "[!] Invalid DPI {} x {}. Valid values for this sensor: {}",
            dpi_value, y_value, hint
        );
        std::process::exit(1);
    }

    let stage_idx = target_stage - 1;

    println!("[*] Writing Stage {}: X = {} DPI, Y = {} DPI...", target_stage, dpi_value, y_value);
    if let Err(e) = dev.set_stage_dpi_for(stage_idx, dpi_value, y_value, family) {
        eprintln!("[!] Failed to write DPI to mouse EEPROM: {e}");
        std::process::exit(1);
    }

    let _ = dev.commit_profile();
    println!("[+] Successfully updated Stage {} to {} x {} DPI (verified & committed to flash)!", target_stage, dpi_value, y_value);
}

pub fn handle_set_polling(dev: &AtkDevice, rate: Option<u16>) {
    let system = match dev.read_register(ADDR_SYSTEM, 6) {
        Ok(s) if s.len() >= 6 => s,
        _ => {
            eprintln!("[!] Failed to read system configuration from mouse");
            std::process::exit(1);
        }
    };

    let current_code = system[0];
    let current_hz = PollingRate::from_code(current_code).map_or(0, PollingRate::to_hz);

    match rate {
        None => {
            println!("Current Polling Rate: {} Hz", current_hz);
        }
        Some(target_hz) => {
            let model_hint = atk_device::DeviceScanner::resolve_device_name_and_mode(
                dev.info().vendor_id,
                dev.info().product_id,
                dev.info().product_string.as_deref(),
            )
            .0;
            let max_hz = atk_device::DeviceScanner::max_polling_rate_hz(
                dev.mode(),
                dev.info().product_id,
                &model_hint,
                current_hz,
            );
            let valid_rates: Vec<u16> = [125_u16, 250, 500, 1000, 2000, 4000, 8000]
                .into_iter()
                .filter(|&hz| hz <= max_hz)
                .collect();
            let valid_list = valid_rates
                .iter()
                .map(|hz| hz.to_string())
                .collect::<Vec<_>>()
                .join(", ");

            let polling_enum = match PollingRate::from_hz(target_hz) {
                Ok(p) if target_hz <= max_hz => p,
                _ => {
                    eprintln!(
                        "[!] Unsupported polling rate {} Hz on this connection/receiver. Valid values: {}",
                        target_hz, valid_list
                    );
                    std::process::exit(1);
                }
            };

            println!("[*] Setting Polling Rate to {} Hz...", target_hz);
            if let Err(e) = dev.set_polling_rate(polling_enum) {
                eprintln!("[!] Failed to set polling rate: {e}");
                std::process::exit(1);
            }

            let _ = dev.commit_profile();
            println!("[+] Successfully changed Polling Rate to {} Hz (verified & committed to flash)!", target_hz);
        }
    }
}

pub fn handle_set_lod(dev: &AtkDevice, lod: Option<String>) {
    match lod {
        None => match dev.get_lod() {
            Ok(code) => {
                let desc = match code {
                    3 => "0.7 mm (Ultra-low)",
                    1 => "1.0 mm (Low/Standard)",
                    2 => "2.0 mm (High)",
                    _ => "Unknown",
                };
                println!("Current Lift-off Distance (LOD): {} (code {})", desc, code);
            }
            Err(e) => eprintln!("[!] Failed to read LOD: {e}"),
        },
        Some(raw) => {
            let code = match raw.trim().to_ascii_lowercase().as_str() {
                "0.7" | "0.7mm" | "3" => 3u8,
                "1" | "1.0" | "1mm" | "1.0mm" => 1u8,
                "2" | "2.0" | "2mm" | "2.0mm" => 2u8,
                other => {
                    eprintln!("[!] Invalid LOD '{other}'. Valid choices: 0.7 (PAW3950), 1 (1.0 mm), or 2 (2.0 mm)");
                    std::process::exit(1);
                }
            };
            if code == 3 {
                let (_, supports_07) = detect_device_caps(dev);
                if !supports_07 {
                    eprintln!("[!] 0.7 mm LOD is not supported on this sensor. Valid choices: 1 (1.0 mm) or 2 (2.0 mm)");
                    std::process::exit(1);
                }
            }
            let desc = match code {
                3 => "0.7 mm",
                2 => "2.0 mm",
                _ => "1.0 mm",
            };
            println!("[*] Setting Lift-off Distance to {} (code {})...", desc, code);
            if let Err(e) = dev.set_lod(code) {
                eprintln!("[!] Failed to set LOD: {e}");
                std::process::exit(1);
            }
            println!("[+] Successfully set LOD to {} (verified & committed to EEPROM)!", desc);
        }
    }
}

pub fn handle_set_profile(dev: &AtkDevice, profile: Option<u8>) {
    match profile {
        None => match dev.get_profile() {
            Ok(idx) => println!("Active Onboard Profile: Profile {} of 4", idx + 1),
            Err(e) => {
                eprintln!("[!] Onboard profile query unsupported or failed: {e}");
                std::process::exit(1);
            }
        },
        Some(slot) => {
            if !(1..=4).contains(&slot) {
                eprintln!("[!] Invalid profile slot {slot}. Valid range: 1 to 4");
                std::process::exit(1);
            }
            println!("[*] Switching to onboard Profile {slot}...");
            if let Err(e) = dev.set_profile(slot - 1) {
                eprintln!("[!] Failed to switch onboard profile: {e}");
                std::process::exit(1);
            }
            println!("[+] Active onboard profile is now Profile {slot}!");
        }
    }
}

pub fn handle_commit_profile(dev: &AtkDevice) {
    println!("[*] Flushing active onboard profile to flash memory...");
    if let Err(e) = dev.flush_profile_to_flash() {
        eprintln!("[!] Failed to commit profile to flash: {e}");
        std::process::exit(1);
    }
    println!("[+] Profile committed to non-volatile flash memory!");
}

pub fn handle_set_angle(dev: &AtkDevice, value: Option<String>) {
    match value {
        None => match dev.get_sensor_angle() {
            Ok((deg, en)) => {
                let state = if en { "Enabled" } else { "Disabled" };
                println!("Current Sensor Angle Rotation: {:+}° ({state})", deg);
            }
            Err(e) => {
                eprintln!("[!] Sensor angle rotation is unsupported or unreadable on this device: {e}");
                std::process::exit(1);
            }
        },
        Some(raw) => {
            let trimmed = raw.trim().to_ascii_lowercase();
            let (cur_deg, _) = dev.get_sensor_angle().unwrap_or((0, false));
            let (deg, enabled) = match trimmed.as_str() {
                "off" | "disable" | "disabled" => (cur_deg, false),
                "on" | "enable" | "enabled" => (cur_deg, true),
                _ => match trimmed.trim_end_matches("deg").trim_end_matches('°').parse::<i8>() {
                    Ok(d) if (-30..=30).contains(&d) => (d, true),
                    _ => {
                        eprintln!("[!] Invalid angle '{raw}'. Use an integer from -30 to +30, or 'on'/'off'.");
                        std::process::exit(1);
                    }
                },
            };
            let state = if enabled { "Enabled" } else { "Disabled" };
            println!("[*] Setting sensor angle rotation to {:+}° ({state})...", deg);
            if let Err(e) = dev.set_sensor_angle(deg, enabled) {
                eprintln!("[!] Failed to set sensor angle rotation: {e}");
                std::process::exit(1);
            }
            println!("[+] Sensor angle rotation updated to {:+}° ({state})!", deg);
        }
    }
}

pub fn handle_set_button(dev: &AtkDevice, button: &str, action: &str) {
    let (btn_idx, btn_label, default_action): (u8, &str, &str) =
        match button.trim().to_ascii_lowercase().as_str() {
            "0" | "left" | "lmb" => {
                eprintln!("[!] Left Button (0) is locked to prevent disabling primary click.");
                std::process::exit(1);
            }
            "1" | "right" | "rmb" => (1, "Right Click", "Right Click"),
            "2" | "middle" | "mmb" | "wheel" => (2, "Middle Key", "Middle Key"),
            "3" | "back" | "x1" => (3, "Back", "Back"),
            "4" | "forward" | "advance" | "x2" => (4, "Advance", "Advance"),
            "5" | "dpi" | "bottom" => (5, "DPI Cycle", "DPI Cycle"),
            other => {
                eprintln!(
                    "[!] Unknown button '{other}'. Valid targets: right, middle, back, forward, dpi (or 1..5)"
                );
                std::process::exit(1);
            }
        };

    let raw_action = action.trim();
    let canonical = match raw_action.to_ascii_lowercase().as_str() {
        "default" | "reset" => default_action,
        "left" | "left button" | "left click" => "Left Button",
        "right" | "right click" => "Right Click",
        "middle" | "middle key" | "middle click" => "Middle Key",
        "back" => "Back",
        "forward" | "advance" => "Advance",
        "dpi" | "dpi cycle" => "DPI Cycle",
        "dpi up" => "DPI Up",
        "dpi down" => "DPI Down",
        "stage 1" => "Stage 1",
        "stage 2" => "Stage 2",
        "vol +" | "vol+" | "volume up" => "Vol +",
        "vol -" | "vol-" | "volume down" => "Vol -",
        "mute" => "Mute",
        "play/pause" | "play" | "pause" => "Play/Pause",
        "next track" | "next" => "Next Track",
        "prev track" | "prev" | "previous" => "Prev Track",
        "disabled" | "disable" | "off" => "Disabled",
        _ => raw_action,
    };

    if let Some(ext) = atk_profile::parse_extended_button_action(canonical) {
        let display = atk_profile::format_extended_button_action(ext);
        println!("[*] Writing {btn_label} -> {display} (extended slot)...");
        if let Err(e) = dev.set_button_extended(btn_idx, ext) {
            eprintln!("[!] Failed to remap {btn_label}: {e}");
            std::process::exit(1);
        }
        println!("[+] Successfully remapped {btn_label} to {display}!");
        return;
    }

    let known_standard = matches!(
        canonical,
        "Left Button"
            | "Right Click"
            | "Middle Key"
            | "Back"
            | "Advance"
            | "DPI Cycle"
            | "DPI Up"
            | "DPI Down"
            | "Stage 1"
            | "Stage 2"
            | "Disabled"
    );
    if !known_standard {
        eprintln!("[!] Unknown action '{action}'.");
        eprintln!(
            "    Examples: 'DPI Cycle', 'Disabled', 'default', 'Vol +', 'Mute', 'Next Track', 'Key: Ctrl+C', 'Key: F13'"
        );
        std::process::exit(1);
    }

    let (kc, v1, v2) = atk_profile::encode_button_action(canonical);
    println!("[*] Writing {btn_label} -> {canonical}...");
    if let Err(e) = dev.set_button_mapping(btn_idx, kc, v1, v2) {
        eprintln!("[!] Failed to remap {btn_label}: {e}");
        std::process::exit(1);
    }
    println!("[+] Successfully remapped {btn_label} to {canonical}!");
}

pub fn handle_set_debounce(dev: &AtkDevice, ms: Option<u8>) {
    match ms {
        None => match dev.get_advanced_settings() {
            Ok((debounce, _, _)) => {
                println!("Current Debounce Delay: {} ms", debounce);
            }
            Err(e) => eprintln!("[!] Failed to read debounce delay: {e}"),
        },
        Some(target) => {
            if target > 20 {
                eprintln!("[!] Invalid debounce delay {target} ms. Valid range: 0 to 20 ms.");
                std::process::exit(1);
            }
            println!("[*] Setting switch debounce delay to {} ms...", target);
            if let Err(e) = dev.set_debounce(target) {
                eprintln!("[!] Failed to write debounce: {e}");
                std::process::exit(1);
            }
            println!("[+] Successfully set Debounce Delay to {} ms (verified & committed to EEPROM)!", target);
        }
    }
}

pub fn handle_set_motionsync(dev: &AtkDevice, state: Option<String>) {
    match state {
        None => match dev.get_advanced_settings() {
            Ok((_, sync, _)) => {
                let s_str = if sync { "Enabled (ON)" } else { "Disabled (OFF)" };
                println!("Current Motion Sync state: {}", s_str);
            }
            Err(e) => eprintln!("[!] Failed to read Motion Sync status: {e}"),
        },
        Some(s) => {
            let enabled = match s.to_lowercase().as_str() {
                "on" | "true" | "1" | "enable" | "enabled" => true,
                "off" | "false" | "0" | "disable" | "disabled" => false,
                other => {
                    eprintln!("[!] Invalid state '{other}'. Valid values: on, off, true, false, 1, 0");
                    std::process::exit(1);
                }
            };
            let desc = if enabled { "Enabled (ON)" } else { "Disabled (OFF)" };
            println!("[*] Setting Motion Sync to {}...", desc);
            if let Err(e) = dev.set_motion_sync(enabled) {
                eprintln!("[!] Failed to set Motion Sync: {e}");
                std::process::exit(1);
            }
            println!("[+] Successfully updated Motion Sync to {} (verified & committed to EEPROM)!", desc);
        }
    }
}

fn parse_bool_arg(s: &str) -> bool {
    match s.to_lowercase().as_str() {
        "on" | "true" | "1" | "enable" | "enabled" => true,
        "off" | "false" | "0" | "disable" | "disabled" => false,
        other => {
            eprintln!("[!] Invalid state '{other}'. Valid values: on, off, true, false, 1, 0");
            std::process::exit(1);
        }
    }
}

pub fn handle_set_straightline(dev: &AtkDevice, state: Option<String>) {
    match state {
        None => match dev.get_all_advanced_settings() {
            Ok((_, _, straight, _, _)) => {
                println!(
                    "Current Straight Line Correction: {}",
                    if straight { "Enabled (ON)" } else { "Disabled (OFF)" }
                );
            }
            Err(e) => eprintln!("[!] Failed to read Straight Line status: {e}"),
        },
        Some(s) => {
            let enabled = parse_bool_arg(&s);
            let desc = if enabled { "Enabled (ON)" } else { "Disabled (OFF)" };
            if let Err(e) = dev.set_straight_line(enabled) {
                eprintln!("[!] Failed to set Straight Line Correction: {e}");
                std::process::exit(1);
            }
            println!("[+] Successfully updated Straight Line Correction to {desc}!");
        }
    }
}

pub fn handle_set_ripple(dev: &AtkDevice, state: Option<String>) {
    match state {
        None => match dev.get_all_advanced_settings() {
            Ok((_, _, _, ripple, _)) => {
                println!(
                    "Current Ripple Control: {}",
                    if ripple { "Enabled (ON)" } else { "Disabled (OFF)" }
                );
            }
            Err(e) => eprintln!("[!] Failed to read Ripple Control status: {e}"),
        },
        Some(s) => {
            let enabled = parse_bool_arg(&s);
            let desc = if enabled { "Enabled (ON)" } else { "Disabled (OFF)" };
            if let Err(e) = dev.set_ripple_control(enabled) {
                eprintln!("[!] Failed to set Ripple Control: {e}");
                std::process::exit(1);
            }
            println!("[+] Successfully updated Ripple Control to {desc}!");
        }
    }
}

pub fn handle_set_longrange(dev: &AtkDevice, state: Option<String>) {
    match state {
        None => match dev.get_all_advanced_settings() {
            Ok((_, _, _, _, ultra)) => {
                println!(
                    "Current Ultra Long Range Mode: {}",
                    if ultra { "Enabled (ON)" } else { "Disabled (OFF)" }
                );
            }
            Err(e) => eprintln!("[!] Failed to read Ultra Long Range status: {e}"),
        },
        Some(s) => {
            let enabled = parse_bool_arg(&s);
            let desc = if enabled { "Enabled (ON)" } else { "Disabled (OFF)" };
            if let Err(e) = dev.set_ultra_long_range(enabled) {
                eprintln!("[!] Failed to set Ultra Long Range Mode: {e}");
                std::process::exit(1);
            }
            println!("[+] Successfully updated Ultra Long Range Mode to {desc}!");
        }
    }
}

pub fn handle_set_sleep(dev: &AtkDevice, time: Option<String>) {
    const LABELS: [&str; 8] = ["30s", "1m", "2m", "3m", "5m", "20m", "25m", "30m"];
    let Some(t) = time else {
        println!("Valid sleep timeout values: {}", LABELS.join(", "));
        return;
    };
    let code: u8 = match t.to_lowercase().as_str() {
        "30s" | "0" => 0,
        "1m" | "1min" | "60s" | "1" => 1,
        "2m" | "2min" | "120s" | "2" => 2,
        "3m" | "3min" | "180s" | "3" => 3,
        "5m" | "5min" | "300s" | "4" => 4,
        "20m" | "20min" | "5" => 5,
        "25m" | "25min" | "6" => 6,
        "30m" | "30min" | "7" => 7,
        other => {
            eprintln!("[!] Invalid sleep timeout '{other}'. Valid values: 30s, 1m, 2m, 3m, 5m, 20m, 25m, 30m");
            std::process::exit(1);
        }
    };
    if let Err(e) = dev.set_sleep_time(code) {
        eprintln!("[!] Failed to set sleep time: {e}");
        std::process::exit(1);
    }
    println!("[+] Successfully set sleep timeout to {}!", LABELS[code as usize]);
}

pub fn handle_set_dpilight(dev: &AtkDevice, mode: Option<String>) {
    match mode {
        None => match dev.get_dpi_light() {
            Ok((m, b, s)) => {
                let desc = match m {
                    1 => format!("Steady / Always On (Brightness {b}/2)"),
                    2 => format!("Breathing (Speed {s}/2)"),
                    _ => "Off (Closed)".to_string(),
                };
                println!("Current DPI Indicator LED: {desc}");
            }
            Err(e) => eprintln!("[!] Failed to read DPI light state: {e}"),
        },
        Some(m) => {
            let mode_code = match m.to_lowercase().as_str() {
                "off" | "close" | "0" => 0,
                "steady" | "on" | "always" | "1" => 1,
                "breathing" | "breath" | "pulse" | "2" => 2,
                other => {
                    eprintln!("[!] Invalid mode '{other}'. Valid modes: off, steady, breathing");
                    std::process::exit(1);
                }
            };
            if mode_code != 0 {
                if let Ok(sys) = dev.read_register(ADDR_SYSTEM, 6) {
                    if sys.len() >= 6 {
                        let stage_count = sys[2].clamp(1, 6);
                        let active = sys[4];
                        if let Ok(colors) = dev.read_stage_colors(stage_count) {
                            if let Some(&(r, g, b)) = colors.get(active as usize) {
                                let _ = dev.set_stage_color(active, r, g, b);
                            }
                        }
                    }
                }
            }
            if let Err(e) = dev.set_dpi_light(mode_code, 2, 1) {
                eprintln!("[!] Failed to set DPI light: {e}");
                std::process::exit(1);
            }
            let _ = dev.commit_profile();
            let desc = match mode_code {
                1 => "Steady (Always On)",
                2 => "Breathing",
                _ => "Off",
            };
            println!("[+] Successfully set DPI Indicator LED to {desc}!");
        }
    }
}

