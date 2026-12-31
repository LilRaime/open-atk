/* Device discovery and model/connection mode resolution for ATK / VXE hardware. */

use atk_hid::{HidDeviceInfo, HidManager};
use atk_protocol::{
    constants::{
        ATK_USAGE_CONFIG, ATK_USAGE_PAGE_CONFIG, PRODUCT_ID_R1_PRO_MAX_WIRED,
        PRODUCT_ID_R1_PRO_MAX_WIRELESS, VENDOR_ID_ATK, VENDOR_ID_ATK_ALT,
    },
    DpiFamily,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionMode {
    Wired,
    WirelessDongle,
    Bluetooth,
    Unknown,
}

#[derive(Debug, Clone)]
pub struct DiscoveredDevice {
    pub info: HidDeviceInfo,
    pub mode: ConnectionMode,
}

pub struct DeviceScanner;

impl DeviceScanner {
    /* Returns true if the USB PID corresponds to a known wired ATK / VXE / VGN mouse mode */
    pub fn is_known_wired_pid(pid: u16) -> bool {
        matches!(
            pid,
            PRODUCT_ID_R1_PRO_MAX_WIRED
                | 0xF58F
                | 0xF589
                | 0xF585
                | 0xF581
                | 0x102E
                | 0x11B6
        )
    }

    /* Discovers all ATK / VXE devices, filtering specifically for the configuration collection (UsagePage 0xFF02, Usage 0x0002) */
    pub fn scan_config_channels(hid_mgr: &HidManager) -> Vec<DiscoveredDevice> {
        let mut found = Vec::new();

        for dev in hid_mgr.list_devices() {
            let is_atk_vid = dev.vendor_id == VENDOR_ID_ATK || dev.vendor_id == VENDOR_ID_ATK_ALT;
            let is_config_channel = dev.usage_page == ATK_USAGE_PAGE_CONFIG
                && (dev.usage == ATK_USAGE_CONFIG || dev.usage == 0);

            if is_atk_vid && is_config_channel {
                let path_lower = dev.path.to_lowercase();
                let is_bluetooth = path_lower.contains("bth") || path_lower.contains("bthenum");
                let is_wired_pid = Self::is_known_wired_pid(dev.product_id);

                let mode = if is_bluetooth {
                    ConnectionMode::Bluetooth
                } else if is_wired_pid {
                    ConnectionMode::Wired
                } else {
                    ConnectionMode::WirelessDongle
                };
                found.push(DiscoveredDevice { info: dev, mode });
            }
        }

        found
    }

    /* Resolves model name and connection mode from USB VID, PID, and product string */
    pub fn resolve_device_name_and_mode(
        _vid: u16,
        pid: u16,
        product_string: Option<&str>,
    ) -> (String, ConnectionMode) {
        let is_wired = Self::is_known_wired_pid(pid);

        let mode = if is_wired {
            ConnectionMode::Wired
        } else {
            ConnectionMode::WirelessDongle
        };

        /* If product string has a clear model name, use it (skip generic receiver / dongle names) */
        if let Some(prod) = product_string {
            let trimmed = prod.trim();
            let lower = trimmed.to_lowercase();
            let is_dongle_or_generic = lower == "usb device"
                || lower == "hid device"
                || lower.contains("dongle")
                || lower.contains("receiver")
                || lower.contains("wireless mouse")
                || lower.contains("2.4g")
                || lower.contains("nordicmouse")
                || lower.contains("compx");

            if !trimmed.is_empty() && !is_dongle_or_generic {
                return (trimmed.to_string(), mode);
            }
        }

        let name = match pid {
            0xF58E | 0xF58F => "VXE R1SE+".to_string(),
            0xF588 | 0xF589 => "VXE R1 PRO".to_string(),
            0xF584 | 0xF585 => "VXE R1".to_string(),
            0xF580 | 0xF581 => "VXE R1 SE".to_string(),
            0xF58C => "VXE R1 PRO MAX".to_string(),
            0xF58A | 0x1085 => "VXE Gaming Mouse".to_string(),
            0x102E => "ATK Blazing Sky F1".to_string(),
            0x101A => "ATK Blazing Sky X1".to_string(),
            0x11B6 => "ATK Dragonfly A9 Ultimate".to_string(),
            _ => "ATK Gaming Mouse".to_string(),
        };

        (name, mode)
    }

    /* Formats a USB VID/PID pair with a human-readable ATK/VXE/VGN/MAD hardware label */
    pub fn format_usb_vid_pid(vid: u16, pid: u16) -> String {
        match pid {
            0xF58A => format!("0x{vid:04X} / 0x{pid:04X} (Compx Nordic 1K)"),
            0xF58C => format!("0x{vid:04X} / 0x{pid:04X} (VXE R1 Pro Max Wired)"),
            0xF58D => format!("0x{vid:04X} / 0x{pid:04X} (VXE 4K Dongle)"),
            0x11A9 => format!("0x{vid:04X} / 0x{pid:04X} (ATK / VXE 4K Dongle)"),
            0xF505 => format!("0x{vid:04X} / 0x{pid:04X} (VGN / VXE 4K Dongle)"),
            0x1040 => format!("0x{vid:04X} / 0x{pid:04X} (ATK MAD 8K Dongle)"),
            0x101A => format!("0x{vid:04X} / 0x{pid:04X} (ATK 1K Dongle)"),
            0x101B => format!("0x{vid:04X} / 0x{pid:04X} (ATK 8K Dongle)"),
            0x102E => format!("0x{vid:04X} / 0x{pid:04X} (ATK Blazing Sky F1 Wired)"),
            0x1031 => format!("0x{vid:04X} / 0x{pid:04X} (ATK 8K Dongle Light)"),
            0x11B6 => format!("0x{vid:04X} / 0x{pid:04X} (ATK A9 Ultimate Wired)"),
            0x11D9 => format!("0x{vid:04X} / 0x{pid:04X} (ATK 8K Dongle)"),
            0xF58E => format!("0x{vid:04X} / 0x{pid:04X} (VXE R1SE+ Wireless)"),
            0xF58F => format!("0x{vid:04X} / 0x{pid:04X} (VXE R1SE+ Wired)"),
            0xF588 => format!("0x{vid:04X} / 0x{pid:04X} (VXE R1 Pro Wireless)"),
            0xF589 => format!("0x{vid:04X} / 0x{pid:04X} (VXE R1 Pro Wired)"),
            0xF580 => format!("0x{vid:04X} / 0x{pid:04X} (VXE R1 SE Wireless)"),
            0xF581 => format!("0x{vid:04X} / 0x{pid:04X} (VXE R1 SE Wired)"),
            0x1085 => format!("0x{vid:04X} / 0x{pid:04X} (VXE Wireless Dongle)"),
            _ => format!("0x{vid:04X} / 0x{pid:04X}"),
        }
    }

    /* Disambiguates Compx v3.xx firmware mice (R1 SE/SE+) when the receiver reports a generic or R1 Pro Max string */
    pub fn disambiguate_model_name(current: &str, firmware: &str) -> String {
        let name_upper = current.to_uppercase();
        let is_generic_or_wrong = name_upper.contains("GAMING MOUSE")
            || name_upper.contains("PRO MAX")
            || name_upper.contains("DONGLE")
            || name_upper.contains("RECEIVER");
        if (firmware.starts_with("3.") || firmware.starts_with("v3.")) && is_generic_or_wrong {
            "VXE R1SE+".to_string()
        } else {
            current.to_string()
        }
    }

    /* Returns true if the resolved device name is a generic receiver or dongle placeholder */
    pub fn is_generic_device_name(name: &str) -> bool {
        let upper = name.to_uppercase();
        upper.contains("GAMING MOUSE") || upper.contains("DONGLE") || upper.contains("RECEIVER")
    }

    /* Suppresses an offline wireless dongle when a wired mouse is connected, while keeping active second wireless mice */
    pub fn should_suppress_idle_dongle(
        has_wired: bool,
        wired_names: &[String],
        dongle_name: &str,
        dongle_online: bool,
    ) -> bool {
        if !has_wired || dongle_online {
            return false;
        }
        Self::is_generic_device_name(dongle_name)
            || wired_names.iter().any(|w| w.eq_ignore_ascii_case(dongle_name))
    }

    /* Returns the maximum supported polling rate (Hz) for the active link, receiver PID, and model */
    pub fn max_polling_rate_hz(
        mode: ConnectionMode,
        product_id: u16,
        model_name: &str,
        current_hz: u16,
    ) -> u16 {
        let link_ceiling = if mode == ConnectionMode::WirelessDongle {
            match product_id {
                0x1040 | 0x101B | 0x1031 | 0x111A | 0x111B | 0x1159 | 0x115E | 0x11A7 | 0x11C8
                | 0x11CD | 0x11CE | 0x11D8 | 0x11D9 | 0x11F4 | 0x11FD | 0x11FE | 0x1278
                | 0x1279 | 0x127A | 0x127B | 0x12CC | 0x12E9 | 0x1303 => 8000,
                0x11A9 | 0xF505 | 0xF58D => 4000,
                _ => 1000,
            }
        } else {
            1000
        };

        let upper = model_name.to_uppercase();
        let model_cap = if upper.contains("R1 SE")
            || upper.contains("R1SE")
            || upper.contains("A9 PLUS")
        {
            1000
        } else {
            8000
        };

        link_ceiling.min(model_cap).max(current_hz)
    }

    /* Determines whether the hardware uses standard 50-DPI encoding or PAW3950Ultra 10-DPI encoding */
    pub fn dpi_family_for_model(cid: u8, mid: u8, model_name: &str) -> DpiFamily {
        let upper = model_name.to_uppercase();
        if (cid == 2 && matches!(mid, 125 | 126 | 127 | 133))
            || upper.contains("PAW3950ULTRA")
            || upper.contains("3950 ULTRA")
        {
            DpiFamily::Ultra
        } else {
            DpiFamily::Step50
        }
    }

    /* Returns true if the sensor hardware supports ultra-low 0.7 mm Lift-off Distance (code 3) */
    pub fn supports_lod_07mm(cid: u8, mid: u8, model_name: &str) -> bool {
        let upper = model_name.to_uppercase();
        (cid == 2 && matches!(mid, 39 | 47 | 55 | 125 | 126 | 127 | 133))
            || upper.contains("3950")
            || upper.contains("MAJOR")
            || upper.contains("X1 PRO")
            || upper.contains("X1 ULTRA")
            || upper.contains("X1 ULTIMATE")
            || upper.contains("F1 PRO")
            || upper.contains("F1 ULTIMATE")
            || upper.contains("F1 EXTREME")
            || upper.contains("A9 ULTIMATE")
            || upper.contains("A9 ULTRA")
    }

    /* Discovers all candidate ATK VXE interfaces connected to the system */
    pub fn scan_all(hid_mgr: &HidManager) -> Vec<DiscoveredDevice> {
        let mut found = Vec::new();

        for dev in hid_mgr.list_devices() {
            if dev.vendor_id == VENDOR_ID_ATK || dev.vendor_id == VENDOR_ID_ATK_ALT {
                let mode = match dev.product_id {
                    PRODUCT_ID_R1_PRO_MAX_WIRED => ConnectionMode::Wired,
                    PRODUCT_ID_R1_PRO_MAX_WIRELESS => ConnectionMode::WirelessDongle,
                    _ => ConnectionMode::Unknown,
                };
                found.push(DiscoveredDevice { info: dev, mode });
            }
        }

        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_filter_generic_dongle_string() {
        /* When Windows reports generic dongle name, scanner must reject it and use fallback PID name */
        let (name, mode) = DeviceScanner::resolve_device_name_and_mode(
            0x3554,
            0xF58A,
            Some("Wireless mouse -1k dongle"),
        );
        assert_eq!(mode, ConnectionMode::WirelessDongle);
        assert_eq!(name, "VXE Gaming Mouse");
    }

    #[test]
    fn test_wired_se_plus_resolution() {
        let (name, mode) = DeviceScanner::resolve_device_name_and_mode(
            0x3554,
            0xF58F,
            Some("USB Device"),
        );
        assert_eq!(mode, ConnectionMode::Wired);
        assert_eq!(name, "VXE R1SE+");
    }

    #[test]
    fn test_suppress_idle_generic_dongle_when_wired_r1se_plus_connected() {
        let wired_names = vec!["VXE R1SE+".to_string()];
        assert!(DeviceScanner::should_suppress_idle_dongle(
            true,
            &wired_names,
            "VXE Gaming Mouse",
            false
        ));
    }

    #[test]
    fn test_keep_active_second_wireless_mouse_when_wired_connected() {
        let wired_names = vec!["VXE R1SE+".to_string()];
        assert!(!DeviceScanner::should_suppress_idle_dongle(
            true,
            &wired_names,
            "VXE Gaming Mouse",
            true
        ));
    }

    #[test]
    fn test_keep_sleeping_dongle_when_no_wired_connected() {
        assert!(!DeviceScanner::should_suppress_idle_dongle(
            false,
            &[],
            "VXE Gaming Mouse",
            false
        ));
    }

    #[test]
    fn test_suppress_same_model_idle_dongle_when_wired() {
        let wired_names = vec!["VXE R1 PRO MAX".to_string()];
        assert!(DeviceScanner::should_suppress_idle_dongle(
            true,
            &wired_names,
            "VXE R1 PRO MAX",
            false
        ));
    }

    #[test]
    fn test_polling_ceiling_1k_dongle_and_wired() {
        assert_eq!(
            DeviceScanner::max_polling_rate_hz(
                ConnectionMode::WirelessDongle,
                0xF58A,
                "VXE R1 Pro Max",
                1000
            ),
            1000
        );
        assert_eq!(
            DeviceScanner::max_polling_rate_hz(
                ConnectionMode::Wired,
                0xF58C,
                "VXE R1 Pro Max",
                1000
            ),
            1000
        );
    }

    #[test]
    fn test_polling_ceiling_4k_dongle() {
        for pid in [0xF58D, 0x11A9, 0xF505] {
            assert_eq!(
                DeviceScanner::max_polling_rate_hz(
                    ConnectionMode::WirelessDongle,
                    pid,
                    "VXE R1 Pro Max",
                    1000
                ),
                4000
            );
        }
    }

    #[test]
    fn test_polling_ceiling_8k_dongle() {
        for pid in [0x1040, 0x101B] {
            assert_eq!(
                DeviceScanner::max_polling_rate_hz(
                    ConnectionMode::WirelessDongle,
                    pid,
                    "ATK MAD R MAJOR",
                    1000
                ),
                8000
            );
        }
    }

    #[test]
    fn test_polling_ceiling_model_cap_and_current_hz_fallback() {
        assert_eq!(
            DeviceScanner::max_polling_rate_hz(
                ConnectionMode::WirelessDongle,
                0xF58D,
                "VXE R1SE+",
                1000
            ),
            1000
        );
        assert_eq!(
            DeviceScanner::max_polling_rate_hz(
                ConnectionMode::WirelessDongle,
                0x9999,
                "ATK X1 Ultra",
                4000
            ),
            4000
        );
    }

    #[test]
    fn test_dpi_family_and_lod_07mm_capabilities() {
        assert_eq!(
            DeviceScanner::dpi_family_for_model(2, 27, "VXE R1 Pro Max"),
            DpiFamily::Step50
        );
        assert!(!DeviceScanner::supports_lod_07mm(2, 27, "VXE R1 Pro Max"));

        assert_eq!(
            DeviceScanner::dpi_family_for_model(2, 32, "VXE R1SE+"),
            DpiFamily::Step50
        );
        assert!(!DeviceScanner::supports_lod_07mm(2, 32, "VXE R1SE+"));

        assert_eq!(
            DeviceScanner::dpi_family_for_model(2, 47, "ATK MAD R MAJOR"),
            DpiFamily::Step50
        );
        assert!(DeviceScanner::supports_lod_07mm(2, 47, "ATK MAD R MAJOR"));

        assert_eq!(
            DeviceScanner::dpi_family_for_model(2, 126, "VXE R1 Pro Max (PAW3950Ultra)"),
            DpiFamily::Ultra
        );
        assert!(DeviceScanner::supports_lod_07mm(
            2,
            126,
            "VXE R1 Pro Max (PAW3950Ultra)"
        ));
    }

    #[test]
    fn test_format_usb_vid_pid_and_disambiguate() {
        assert_eq!(
            DeviceScanner::format_usb_vid_pid(0x3554, 0xF58A),
            "0x3554 / 0xF58A (Compx Nordic 1K)"
        );
        assert_eq!(
            DeviceScanner::format_usb_vid_pid(0x3554, 0xF58C),
            "0x3554 / 0xF58C (VXE R1 Pro Max Wired)"
        );
        assert_eq!(
            DeviceScanner::format_usb_vid_pid(0x3554, 0x9999),
            "0x3554 / 0x9999"
        );

        assert_eq!(
            DeviceScanner::disambiguate_model_name("VXE Gaming Mouse", "v3.15"),
            "VXE R1SE+"
        );
        assert_eq!(
            DeviceScanner::disambiguate_model_name("VXE R1 PRO MAX", "3.15"),
            "VXE R1SE+"
        );
        assert_eq!(
            DeviceScanner::disambiguate_model_name("VXE R1 PRO MAX", "v1.21"),
            "VXE R1 PRO MAX"
        );
    }

    #[test]
    fn test_experimental_atk_pids_and_capabilities() {
        let (f1_name, f1_mode) = DeviceScanner::resolve_device_name_and_mode(0x373B, 0x102E, None);
        assert_eq!(f1_name, "ATK Blazing Sky F1");
        assert_eq!(f1_mode, ConnectionMode::Wired);

        let (x1_name, x1_mode) = DeviceScanner::resolve_device_name_and_mode(0x373B, 0x101A, None);
        assert_eq!(x1_name, "ATK Blazing Sky X1");
        assert_eq!(x1_mode, ConnectionMode::WirelessDongle);

        let (a9_name, a9_mode) = DeviceScanner::resolve_device_name_and_mode(0x373B, 0x11B6, None);
        assert_eq!(a9_name, "ATK Dragonfly A9 Ultimate");
        assert_eq!(a9_mode, ConnectionMode::Wired);

        assert!(DeviceScanner::is_known_wired_pid(0x102E));
        assert!(DeviceScanner::is_known_wired_pid(0x11B6));
        assert!(!DeviceScanner::is_known_wired_pid(0x101A));
        assert!(!DeviceScanner::is_known_wired_pid(0x11D9));

        assert_eq!(
            DeviceScanner::format_usb_vid_pid(0x373B, 0x102E),
            "0x373B / 0x102E (ATK Blazing Sky F1 Wired)"
        );
        assert_eq!(
            DeviceScanner::format_usb_vid_pid(0x373B, 0x101A),
            "0x373B / 0x101A (ATK 1K Dongle)"
        );
        assert_eq!(
            DeviceScanner::format_usb_vid_pid(0x373B, 0x11B6),
            "0x373B / 0x11B6 (ATK A9 Ultimate Wired)"
        );
        assert_eq!(
            DeviceScanner::format_usb_vid_pid(0x373B, 0x11D9),
            "0x373B / 0x11D9 (ATK 8K Dongle)"
        );

        assert_eq!(
            DeviceScanner::max_polling_rate_hz(
                ConnectionMode::WirelessDongle,
                0x11D9,
                "ATK Dragonfly A9 Ultimate",
                1000
            ),
            8000
        );

        assert!(DeviceScanner::supports_lod_07mm(0, 0, "ATK Blazing Sky F1 Pro"));
        assert!(DeviceScanner::supports_lod_07mm(0, 0, "ATK Blazing Sky F1 Extreme"));
        assert!(DeviceScanner::supports_lod_07mm(0, 0, "ATK Blazing Sky X1 Ultimate"));
        assert!(DeviceScanner::supports_lod_07mm(0, 0, "ATK Dragonfly A9 Ultimate"));
        assert!(DeviceScanner::supports_lod_07mm(0, 0, "ATK Dragonfly A9 Ultra"));
        assert_eq!(
            DeviceScanner::dpi_family_for_model(0, 0, "ATK Dragonfly A9 Ultimate"),
            DpiFamily::Step50
        );
    }
}

