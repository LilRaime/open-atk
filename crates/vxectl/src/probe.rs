/*
 * Read-only USB HID descriptor & protocol diagnostic probe for ATK / VXE / VGN mice.
 * Inspects both Compx V1 (0xFF02) and Protocol V2 (0xFF05) interfaces without writing
 * any bytes to device EEPROM or switching profiles.
 */

use atk_device::{AtkDevice, ConnectionMode, DeviceScanner};
use atk_hid::{HidDeviceInfo, HidManager};
use atk_protocol::{
    constants::{
        ADDR_ADVANCED, ADDR_DPI_BASE, ADDR_LIFT_OFF, ADDR_SENSOR_MODE, ADDR_SYSTEM,
        ATK_USAGE_CONFIG, ATK_USAGE_PAGE_CONFIG, VENDOR_ID_ATK, VENDOR_ID_ATK_ALT,
    },
    decode_dpi_axis_for, DpiFamily, PollingRate,
};
use crate::theme::{Card, Theme};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize, Debug, Clone)]
pub struct ProbeInterfaceJson {
    pub interface_number: i32,
    pub usage_page: String,
    pub usage: String,
    pub role: String,
    pub transport: String,
    pub is_v1_config: bool,
    pub is_v2_candidate: bool,
}

#[derive(Serialize, Debug, Clone)]
pub struct Stage1ProbeJson {
    pub raw_hex: String,
    pub checksum_valid: bool,
    pub decoded_step50: [u32; 2],
    pub decoded_ultra: [u32; 2],
}

#[derive(Serialize, Debug, Clone)]
pub struct V1ProbeTelemetryJson {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver_online: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver_rf_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cid: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mid: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolved_model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub firmware: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub battery_pct: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub charging: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voltage_mv: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub onboard_profile: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_reg_hex: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub polling_hz: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage_count: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_stage: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage1_dpi: Option<Stage1ProbeJson>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lod_reg_hex: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub angle_deg: Option<i8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub angle_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub advanced_reg_hex: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sensor_mode_reg_hex: Option<String>,
}

#[derive(Serialize, Debug, Clone)]
pub struct ProbeDeviceReportJson {
    pub usb_vid: String,
    pub usb_pid: String,
    pub usb_label: String,
    pub release_number: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manufacturer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    pub inferred_mode: String,
    pub protocol_status: String,
    pub interfaces: Vec<ProbeInterfaceJson>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub v1_probe: Option<V1ProbeTelemetryJson>,
}

#[derive(Serialize, Debug, Clone)]
pub struct ProbeReportJson {
    pub vxectl_version: String,
    pub os: String,
    pub arch: String,
    pub devices: Vec<ProbeDeviceReportJson>,
}

/* Classifies an enumerated HID collection by Usage Page, Usage, and V1 presence */
pub fn classify_interface(usage_page: u16, usage: u16, has_v1: bool) -> String {
    match (usage_page, usage) {
        (0xFF02, 0x0002) | (0xFF02, 0x0000) => {
            "Compx V1 Config (0xFF02, 17B Report 0x08)".to_string()
        }
        (0xFF05, 0x0000) if has_v1 => "Vendor HID (aux / OTA)".to_string(),
        (0xFF05, _) => "ATK Protocol V2 Candidate (0xFF05, 64B - unsupported)".to_string(),
        (0x0001, 0x0002) => "Standard HID Mouse".to_string(),
        (0x0001, 0x0006) => "Standard HID Keyboard".to_string(),
        (0x0001, 0x0080) => "System Control".to_string(),
        (0x000C, _) => "Consumer Control".to_string(),
        (p, _) if p >= 0xFF00 => "Vendor Collection (unsupported)".to_string(),
        _ => "HID Interface".to_string(),
    }
}

fn format_hex_bytes(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/* Decodes a raw 4-byte Stage 1 DPI register under both Step50 and PAW3950Ultra encodings */
pub fn decode_stage1_probe(raw: &[u8]) -> Option<Stage1ProbeJson> {
    if raw.len() < 4 {
        return None;
    }
    let b = &raw[..4];
    let checksum_valid = b[0]
        .wrapping_add(b[1])
        .wrapping_add(b[2])
        .wrapping_add(b[3])
        == 0x55;
    let mode = b[2];
    let s50_x = decode_dpi_axis_for(b[0], mode & 0x0F, DpiFamily::Step50);
    let s50_y = decode_dpi_axis_for(b[1], (mode >> 4) & 0x0F, DpiFamily::Step50);
    let u_x = decode_dpi_axis_for(b[0], mode & 0x0F, DpiFamily::Ultra);
    let u_y = decode_dpi_axis_for(b[1], (mode >> 4) & 0x0F, DpiFamily::Ultra);
    Some(Stage1ProbeJson {
        raw_hex: format_hex_bytes(b),
        checksum_valid,
        decoded_step50: [s50_x, s50_y],
        decoded_ultra: [u_x, u_y],
    })
}

fn infer_mode_label(mode: ConnectionMode) -> &'static str {
    match mode {
        ConnectionMode::Wired => "Wired USB-C",
        ConnectionMode::WirelessDongle => "2.4 GHz Wireless",
        ConnectionMode::Bluetooth => "Bluetooth",
        ConnectionMode::Unknown => "Unknown",
    }
}

fn infer_mode_for_info(info: &HidDeviceInfo) -> ConnectionMode {
    let path_lower = info.path.to_lowercase();
    if path_lower.contains("bth") || path_lower.contains("bthenum") {
        ConnectionMode::Bluetooth
    } else if DeviceScanner::is_known_wired_pid(info.product_id) {
        ConnectionMode::Wired
    } else {
        ConnectionMode::WirelessDongle
    }
}

fn protocol_status_label(has_v1: bool, has_v2: bool) -> String {
    match (has_v1, has_v2) {
        (true, true) => "Compx V1 + V2 (0xFF02 & 0xFF05)".to_string(),
        (true, false) => "Compx V1 (0xFF02)".to_string(),
        (false, true) => "Protocol V2 / Unsupported (0xFF05)".to_string(),
        (false, false) => "Unknown Vendor HID".to_string(),
    }
}

fn compact_role_label(usage_page: u16, usage: u16, has_v1: bool) -> &'static str {
    match (usage_page, usage) {
        (0xFF02, 0x0002) | (0xFF02, 0x0000) => "Compx V1 Config (17B)",
        (0xFF05, 0x0000) if has_v1 => "Vendor HID (aux / OTA)",
        (0xFF05, _) => "Protocol V2 (64B, unsupp.)",
        (0x0001, 0x0002) => "HID Mouse",
        (0x0001, 0x0006) => "HID Keyboard",
        (0x0001, 0x0080) => "System Control",
        (0x000C, _) => "Consumer Control",
        (p, _) if p >= 0xFF00 => "Vendor HID (unsupp.)",
        _ => "HID Interface",
    }
}

/* Executes strictly read-only V1 probes on an open 0xFF02:0x0002 channel */
fn probe_v1_channel(hid_mgr: &HidManager, info: &HidDeviceInfo, mode: ConnectionMode) -> V1ProbeTelemetryJson {
    let dev = match AtkDevice::open_with_info(hid_mgr, info.clone(), mode) {
        Ok(d) => d,
        Err(e) => {
            return V1ProbeTelemetryJson {
                open_error: Some(e.to_string()),
                receiver_online: None,
                receiver_rf_id: None,
                cid: None,
                mid: None,
                resolved_model: None,
                firmware: None,
                battery_pct: None,
                charging: None,
                voltage_mv: None,
                onboard_profile: None,
                system_reg_hex: None,
                polling_hz: None,
                stage_count: None,
                active_stage: None,
                stage1_dpi: None,
                lod_reg_hex: None,
                angle_deg: None,
                angle_enabled: None,
                advanced_reg_hex: None,
                sensor_mode_reg_hex: None,
            };
        }
    };

    let receiver = dev.query_receiver().ok();
    let mut identity = dev.query_identity().ok();
    let mut firmware = dev.query_firmware().ok();
    if identity.is_none() && firmware.is_none() && mode == ConnectionMode::WirelessDongle {
        std::thread::sleep(std::time::Duration::from_millis(60));
        identity = dev.query_identity().ok();
        firmware = dev.query_firmware().ok();
    }

    let battery = dev.query_battery().ok();
    let onboard_profile = dev.get_profile().ok();
    let system_raw = dev.read_register(ADDR_SYSTEM, 6).ok();
    let stage1_raw = dev.read_register(ADDR_DPI_BASE, 4).ok();
    let lod_raw = dev.read_register(ADDR_LIFT_OFF, 2).ok();
    let angle = dev.get_sensor_angle().ok();
    let adv_raw = dev.read_register(ADDR_ADVANCED, 10).ok();
    let sensor_mode_raw = dev.read_register(ADDR_SENSOR_MODE, 6).ok();

    let (polling_hz, stage_count, active_stage) = if let Some(ref sys) = system_raw {
        if sys.len() >= 6 {
            (
                PollingRate::from_code(sys[0]).map(PollingRate::to_hz),
                Some(sys[2]),
                Some(sys[4]),
            )
        } else {
            (None, None, None)
        }
    } else {
        (None, None, None)
    };

    V1ProbeTelemetryJson {
        open_error: None,
        receiver_online: receiver.as_ref().map(|r| r.online),
        receiver_rf_id: receiver.map(|r| r.rf_id),
        cid: identity.as_ref().map(|i| i.cid),
        mid: identity.as_ref().map(|i| i.mid),
        resolved_model: identity.map(|i| i.model_name),
        firmware: firmware.map(|f| format!("v{f}")),
        battery_pct: battery.as_ref().map(|(b, _)| b.percentage),
        charging: battery.as_ref().map(|(b, _)| b.is_charging || mode == ConnectionMode::Wired),
        voltage_mv: battery.map(|(_, mv)| mv),
        onboard_profile,
        system_reg_hex: system_raw.as_deref().map(format_hex_bytes),
        polling_hz,
        stage_count,
        active_stage,
        stage1_dpi: stage1_raw.as_deref().and_then(decode_stage1_probe),
        lod_reg_hex: lod_raw.as_deref().map(format_hex_bytes),
        angle_deg: angle.map(|(d, _)| d),
        angle_enabled: angle.map(|(_, e)| e),
        advanced_reg_hex: adv_raw.as_deref().map(format_hex_bytes),
        sensor_mode_reg_hex: sensor_mode_raw.as_deref().map(format_hex_bytes),
    }
}

/* Scans all 0x3554 / 0x373B HID interfaces and collects a deterministic read-only probe report */
pub fn collect_probe_report(hid_mgr: &HidManager) -> ProbeReportJson {
    let mut groups: BTreeMap<(u16, u16, u16, Option<String>), Vec<HidDeviceInfo>> = BTreeMap::new();

    for info in hid_mgr.list_devices() {
        if info.vendor_id == VENDOR_ID_ATK || info.vendor_id == VENDOR_ID_ATK_ALT {
            let key = (
                info.vendor_id,
                info.product_id,
                info.release_number,
                info.product_string.clone(),
            );
            groups.entry(key).or_default().push(info);
        }
    }

    let mut devices = Vec::new();
    for ((vid, pid, rel, prod), mut raw_list) in groups {
        raw_list.sort_by_key(|d| (d.interface_number, d.usage_page, d.usage));

        let mut seen = Vec::new();
        let mut interfaces = Vec::new();
        let v1_info: Option<HidDeviceInfo> = raw_list
            .iter()
            .find(|info| {
                info.usage_page == ATK_USAGE_PAGE_CONFIG
                    && (info.usage == ATK_USAGE_CONFIG || info.usage == 0)
            })
            .cloned();
        let has_v1 = v1_info.is_some();
        let mut has_v2 = false;

        for info in &raw_list {
            let is_v1 = info.usage_page == ATK_USAGE_PAGE_CONFIG
                && (info.usage == ATK_USAGE_CONFIG || info.usage == 0);
            let is_v2 = info.usage_page == 0xFF05 && (info.usage != 0x0000 || !has_v1);
            if is_v2 {
                has_v2 = true;
            }

            let sig = (info.interface_number, info.usage_page, info.usage);
            if !seen.contains(&sig) {
                seen.push(sig);
                let path_lower = info.path.to_lowercase();
                let transport = if path_lower.contains("bth") || path_lower.contains("bthenum") {
                    "Bluetooth".to_string()
                } else {
                    "USB".to_string()
                };
                interfaces.push(ProbeInterfaceJson {
                    interface_number: info.interface_number,
                    usage_page: format!("0x{:04X}", info.usage_page),
                    usage: format!("0x{:04X}", info.usage),
                    role: classify_interface(info.usage_page, info.usage, has_v1),
                    transport,
                    is_v1_config: is_v1,
                    is_v2_candidate: is_v2,
                });
            }
        }

        let mode = v1_info
            .as_ref()
            .or_else(|| raw_list.first())
            .map(infer_mode_for_info)
            .unwrap_or(ConnectionMode::Unknown);
        let manufacturer = raw_list.iter().find_map(|d| d.manufacturer_string.clone());
        let v1_probe = v1_info.as_ref().map(|info| probe_v1_channel(hid_mgr, info, mode));

        devices.push(ProbeDeviceReportJson {
            usb_vid: format!("0x{vid:04X}"),
            usb_pid: format!("0x{pid:04X}"),
            usb_label: DeviceScanner::format_usb_vid_pid(vid, pid),
            release_number: format!("0x{rel:04X}"),
            manufacturer,
            product: prod,
            inferred_mode: infer_mode_label(mode).to_string(),
            protocol_status: protocol_status_label(has_v1, has_v2),
            interfaces,
            v1_probe,
        });
    }

    ProbeReportJson {
        vxectl_version: env!("CARGO_PKG_VERSION").to_string(),
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        devices,
    }
}

/* Renders one or more strictly 70-column Unicode diagnostic cards */
pub fn render_probe_cards(report: &ProbeReportJson, theme: Theme) -> String {
    if report.devices.is_empty() {
        let card = Card::new(theme, 70, "Hardware & HID Protocol Probe")
            .badge(theme.red("[-] No Devices"))
            .blank()
            .raw(theme.dim("No ATK / VXE / VGN (0x3554 / 0x373B) HID devices found."))
            .raw(theme.dim("Check USB-C / 2.4 GHz receiver connection."))
            .raw(theme.dim("On Linux, run: sudo vxectl install-udev"))
            .blank()
            .footer(concat!("vxectl v", env!("CARGO_PKG_VERSION"), "  •  Read-Only Probe"));
        return card.render();
    }

    let mut out = String::new();
    for (idx, dev) in report.devices.iter().enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        let has_v1 = dev.interfaces.iter().any(|i| i.is_v1_config);
        let has_v2 = dev.interfaces.iter().any(|i| i.is_v2_candidate);
        let v1_responded = dev
            .v1_probe
            .as_ref()
            .is_some_and(|p| p.cid.is_some() || p.firmware.is_some());

        let badge = if v1_responded {
            format!("{} {}", theme.green("●"), theme.bold("Compx V1 (0xFF02)"))
        } else if has_v1 {
            format!("{} {}", theme.yellow("●"), theme.bold("V1 Asleep / Unresp."))
        } else if has_v2 {
            format!("{} {}", theme.red("!"), theme.bold("Protocol V2 (0xFF05)"))
        } else {
            format!("{} {}", theme.yellow("●"), theme.dim("Unknown Vendor HID"))
        };

        let title = format!("Probe [{}] {} / {}", idx, dev.usb_vid, dev.usb_pid);
        let mut card = Card::new(theme, 70, title)
            .badge(badge)
            .blank()
            .section("USB Descriptors & HID Collections")
            .key_value("USB Device", theme.bold_white(&dev.usb_label))
            .key_value(
                "Product String",
                dev.product.as_deref().unwrap_or("(none)").to_string(),
            )
            .key_value(
                "Manufacturer",
                dev.manufacturer.as_deref().unwrap_or("(none)").to_string(),
            )
            .key_value("Protocol Status", dev.protocol_status.clone());

        for iface in &dev.interfaces {
            let up = u16::from_str_radix(iface.usage_page.trim_start_matches("0x"), 16).unwrap_or(0);
            let us = u16::from_str_radix(iface.usage.trim_start_matches("0x"), 16).unwrap_or(0);
            let line = format!(
                "MI {:02}  {}:{}  {}",
                iface.interface_number.max(0),
                iface.usage_page,
                iface.usage,
                compact_role_label(up, us, has_v1)
            );
            let colored = if iface.is_v1_config {
                theme.green(&line)
            } else if iface.is_v2_candidate {
                theme.yellow(&line)
            } else {
                theme.dim(&line)
            };
            card = card.raw(colored);
        }

        if let Some(ref v1) = dev.v1_probe {
            card = card.blank().section("Read-Only V1 Telemetry (Zero Writes)");
            if let Some(ref err) = v1.open_error {
                card = card.key_value("Open Error", theme.red(err));
            } else {
                let id_str = match (v1.cid, v1.mid) {
                    (Some(c), Some(m)) => format!("CID {c}, MID {m}"),
                    _ => "No response".to_string(),
                };
                card = card.key_value("CID / MID", id_str);
                if let Some(ref model) = v1.resolved_model {
                    card = card.key_value("Resolved Model", model.clone());
                }
                card = card.key_value(
                    "Firmware",
                    v1.firmware.as_deref().unwrap_or("No response").to_string(),
                );
                if let Some(online) = v1.receiver_online {
                    let rf = v1.receiver_rf_id.as_deref().unwrap_or("--");
                    card = card.key_value(
                        "Receiver Online",
                        format!("{}  (RF ID: {})", if online { "Yes" } else { "No" }, rf),
                    );
                }
                if let (Some(pct), Some(chg)) = (v1.battery_pct, v1.charging) {
                    let mv_part = v1
                        .voltage_mv
                        .map(|mv| format!(" ({:.2} V)", mv as f32 / 1000.0))
                        .unwrap_or_default();
                    let state = if chg { "Charging" } else { "Discharging" };
                    card = card.key_value("Battery", format!("{pct}% {state}{mv_part}"));
                }
                if let Some(prof) = v1.onboard_profile {
                    card = card.key_value("Onboard Profile", format!("Slot {} of 4", prof + 1));
                }
                if let Some(ref sys_hex) = v1.system_reg_hex {
                    let hz_note = v1
                        .polling_hz
                        .map(|hz| format!(" ({hz} Hz)"))
                        .unwrap_or_default();
                    card = card.key_value("System (0x0000)", format!("{sys_hex}{hz_note}"));
                }
                if let Some(ref s1) = v1.stage1_dpi {
                    let ok = if s1.checksum_valid { "OK" } else { "BAD" };
                    card = card.key_value("Stage 1 (0x000C)", format!("{} [{ok}]", s1.raw_hex));
                    card = card.key_value(
                        "Stage 1 Decode",
                        format!(
                            "{}x{} (Step50) | {}x{} (Ultra)",
                            s1.decoded_step50[0],
                            s1.decoded_step50[1],
                            s1.decoded_ultra[0],
                            s1.decoded_ultra[1]
                        ),
                    );
                }
                if v1.lod_reg_hex.is_some() || v1.angle_deg.is_some() {
                    let lod_str = v1.lod_reg_hex.as_deref().unwrap_or("--");
                    let ang_str = match (v1.angle_deg, v1.angle_enabled) {
                        (Some(d), Some(en)) => {
                            format!("{d:+} deg ({})", if en { "ON" } else { "OFF" })
                        }
                        _ => "N/A".to_string(),
                    };
                    card = card.key_value("LOD / Angle", format!("{lod_str} | {ang_str}"));
                }
                if let Some(ref adv) = v1.advanced_reg_hex {
                    card = card.key_value("Advanced (0x00A9)", adv.clone());
                }
            }
        } else if has_v2 {
            card = card
                .blank()
                .raw(theme.yellow("Protocol V2 (0xFF05, 64B) is not yet supported."))
                .raw(theme.dim("Run `vxectl probe --json` and attach it to a GitHub"))
                .raw(theme.dim("issue to request support for this hardware revision."));
        }

        card = card
            .blank()
            .footer(concat!("vxectl v", env!("CARGO_PKG_VERSION"), "  •  Read-Only Probe"));
        out.push_str(&card.render());
    }

    out
}

/* Executes `vxectl probe` and prints JSON or styled 70-column cards */
pub fn run_probe(hid_mgr: &HidManager, theme: Theme, json: bool) {
    let report = collect_probe_report(hid_mgr);
    if json {
        println!("{}", serde_json::to_string_pretty(&report).unwrap());
    } else {
        print!("{}", render_probe_cards(&report, theme));
        println!(
            "\n{}",
            theme.dim("Share 'vxectl probe --json' in GitHub Issues when requesting new mouse support.")
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_all_lines_70(rendered: &str) {
        for (i, line) in rendered.lines().enumerate() {
            let vlen = Theme::visible_len(line);
            assert_eq!(vlen, 70, "Line {i} has width {vlen}: {line:?}");
        }
    }

    #[test]
    fn test_classify_interface_roles() {
        assert!(classify_interface(0xFF02, 0x0002, true).contains("Compx V1"));
        assert_eq!(
            classify_interface(0xFF05, 0x0000, true),
            "Vendor HID (aux / OTA)"
        );
        assert!(classify_interface(0xFF05, 0x0000, false).contains("Protocol V2"));
        assert!(classify_interface(0xFF05, 0x0001, true).contains("Protocol V2"));
        assert_eq!(
            classify_interface(0x0001, 0x0002, true),
            "Standard HID Mouse"
        );
        assert_eq!(classify_interface(0x0001, 0x0080, true), "System Control");
        assert!(classify_interface(0xFF10, 0x0001, true).contains("Vendor Collection"));
    }

    #[test]
    fn test_decode_stage1_probe_800() {
        let s1 = decode_stage1_probe(&[0x0F, 0x0F, 0x00, 0x37]).expect("decoded");
        assert_eq!(s1.raw_hex, "0F 0F 00 37");
        assert!(s1.checksum_valid);
        assert_eq!(s1.decoded_step50, [800, 800]);
        assert_eq!(s1.decoded_ultra, [160, 160]);
    }

    #[test]
    fn test_render_probe_cards_70_columns() {
        let theme = Theme { enabled: false };

        let empty = ProbeReportJson {
            vxectl_version: "0.2.0".to_string(),
            os: "windows".to_string(),
            arch: "x86_64".to_string(),
            devices: Vec::new(),
        };
        assert_all_lines_70(&render_probe_cards(&empty, theme));

        let v1_report = ProbeReportJson {
            vxectl_version: "0.2.0".to_string(),
            os: "windows".to_string(),
            arch: "x86_64".to_string(),
            devices: vec![ProbeDeviceReportJson {
                usb_vid: "0x3554".to_string(),
                usb_pid: "0xF58A".to_string(),
                usb_label: "0x3554 / 0xF58A (Compx Nordic 1K)".to_string(),
                release_number: "0x0121".to_string(),
                manufacturer: Some("Compx".to_string()),
                product: Some("Wireless mouse -1k dongle".to_string()),
                inferred_mode: "2.4 GHz Wireless".to_string(),
                protocol_status: "Compx V1 (0xFF02)".to_string(),
                interfaces: vec![
                    ProbeInterfaceJson {
                        interface_number: 0,
                        usage_page: "0x0001".to_string(),
                        usage: "0x0002".to_string(),
                        role: "Standard HID Mouse".to_string(),
                        transport: "USB".to_string(),
                        is_v1_config: false,
                        is_v2_candidate: false,
                    },
                    ProbeInterfaceJson {
                        interface_number: 1,
                        usage_page: "0xFF02".to_string(),
                        usage: "0x0002".to_string(),
                        role: "Compx V1 Config (0xFF02, 17B Report 0x08)".to_string(),
                        transport: "USB".to_string(),
                        is_v1_config: true,
                        is_v2_candidate: false,
                    },
                ],
                v1_probe: Some(V1ProbeTelemetryJson {
                    open_error: None,
                    receiver_online: Some(true),
                    receiver_rf_id: Some("01 0F 6B".to_string()),
                    cid: Some(2),
                    mid: Some(27),
                    resolved_model: Some("VXE R1 Pro Max".to_string()),
                    firmware: Some("v1.21".to_string()),
                    battery_pct: Some(85),
                    charging: Some(false),
                    voltage_mv: Some(4051),
                    onboard_profile: Some(0),
                    system_reg_hex: Some("01 54 04 51 02 53".to_string()),
                    polling_hz: Some(1000),
                    stage_count: Some(4),
                    active_stage: Some(2),
                    stage1_dpi: decode_stage1_probe(&[0x0F, 0x0F, 0x00, 0x37]),
                    lod_reg_hex: Some("01 54".to_string()),
                    angle_deg: Some(-10),
                    angle_enabled: Some(true),
                    advanced_reg_hex: Some("08 4D 01 54 06 4F 00 55 00 55".to_string()),
                    sensor_mode_reg_hex: Some("00 55 06 4F 00 55".to_string()),
                }),
            }],
        };
        assert_all_lines_70(&render_probe_cards(&v1_report, theme));

        let v2_report = ProbeReportJson {
            vxectl_version: "0.2.0".to_string(),
            os: "linux".to_string(),
            arch: "x86_64".to_string(),
            devices: vec![ProbeDeviceReportJson {
                usb_vid: "0x373B".to_string(),
                usb_pid: "0x11D9".to_string(),
                usb_label: "0x373B / 0x11D9 (ATK 8K Dongle)".to_string(),
                release_number: "0x0100".to_string(),
                manufacturer: Some("ATK".to_string()),
                product: Some("ATK A9 Ultimate 8K Dongle".to_string()),
                inferred_mode: "2.4 GHz Wireless".to_string(),
                protocol_status: "Protocol V2 / Unsupported (0xFF05)".to_string(),
                interfaces: vec![ProbeInterfaceJson {
                    interface_number: 2,
                    usage_page: "0xFF05".to_string(),
                    usage: "0x0001".to_string(),
                    role: "ATK Protocol V2 Candidate (0xFF05, 64B - unsupported)".to_string(),
                    transport: "USB".to_string(),
                    is_v1_config: false,
                    is_v2_candidate: true,
                }],
                v1_probe: None,
            }],
        };
        assert_all_lines_70(&render_probe_cards(&v2_report, theme));
    }
}
