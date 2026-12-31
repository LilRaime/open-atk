/* High-level device discovery, connection management, and communication. */

pub mod scanner;
pub use scanner::{ConnectionMode, DeviceScanner, DiscoveredDevice};

use atk_hid::{HidDeviceHandle, HidDeviceInfo, HidError, HidManager};
use atk_protocol::{
    constants::{
        ADDR_ADVANCED, ADDR_ANGLE, ADDR_BUTTON_BASE, ADDR_DPI_BASE, ADDR_DPI_LIGHT,
        ADDR_EXTENDED_BUTTON_BASE, ADDR_LIFT_OFF, ADDR_SENSOR_MODE, ADDR_STAGE_COLOR_BASE,
        ADDR_SYSTEM, CMD_WRITE_EEPROM, EXTENDED_BUTTON_STRIDE,
    },
    pack_extended_action, unpack_extended_action, BatteryStatus, Command, DpiFamily,
    ExtendedAction, IdentityInfo, Packet, ParseError, Parser, PollingRate, ReceiverInfo, Response,
};
use thiserror::Error;
use tracing::{info, warn};

#[derive(Error, Debug)]
pub enum DeviceError {
    #[error("HID transport error: {0}")]
    Hid(#[from] HidError),
    #[error("Protocol parse error: {0}")]
    Protocol(#[from] ParseError),
    #[error("No compatible ATK device found")]
    DeviceNotFound,
    #[error("Device is not connected")]
    NotConnected,
    #[error("Unexpected response from device")]
    UnexpectedResponse,
}

pub type ButtonActionRecord = (u8, u8, u8, Option<ExtendedAction>);

/* Converts a sleep timeout option index (0..=7) into hardware 10-second units */
pub fn sleep_index_to_units(code: u8) -> u8 {
    match code {
        0 => 3,   /* 30s */
        1 => 6,   /* 1min (60s) */
        2 => 12,  /* 2min (120s) */
        3 => 18,  /* 3min (180s) */
        4 => 30,  /* 5min (300s) */
        5 => 120, /* 20min (1200s) */
        6 => 150, /* 25min (1500s) */
        7 => 180, /* 30min (1800s) */
        u => u,
    }
}

/* Converts hardware 10-second sleep units back into the nearest UI option index (0..=7) */
pub fn sleep_units_to_index(units: u8) -> usize {
    match units {
        0..=4 => 0,
        5..=9 => 1,
        10..=15 => 2,
        16..=24 => 3,
        25..=90 => 4,
        91..=135 => 5,
        136..=165 => 6,
        _ => 7,
    }
}

pub struct AtkDevice {
    handle: HidDeviceHandle,
    mode: ConnectionMode,
}

impl AtkDevice {
    pub fn open(hid_mgr: &HidManager, device_path: &str, mode: ConnectionMode) -> Result<Self, DeviceError> {
        let handle = hid_mgr.open_path(device_path)?;
        info!(
            path = %device_path,
            mode = ?mode,
            product = ?handle.info().product_string,
            "Successfully opened ATK device"
        );
        Ok(Self { handle, mode })
    }

    pub fn open_with_info(hid_mgr: &HidManager, info: HidDeviceInfo, mode: ConnectionMode) -> Result<Self, DeviceError> {
        let mut handle = hid_mgr.open_path(&info.path)?;
        handle.info = info;
        info!(
            path = %handle.info().path,
            mode = ?mode,
            product = ?handle.info().product_string,
            "Successfully opened ATK device with info"
        );
        Ok(Self { handle, mode })
    }

    pub fn mode(&self) -> ConnectionMode {
        self.mode
    }

    pub fn info(&self) -> &HidDeviceInfo {
        self.handle.info()
    }

    /* Send a command to the mouse and await response with a timeout */
    pub fn send_command(&self, cmd: Command, timeout_ms: i32) -> Result<Response, DeviceError> {
        /* Non-blocking drain of any stale packets before sending */
        let mut drain_buf = [0u8; 65];
        while self.handle.read_timeout(&mut drain_buf, 0).unwrap_or(0) > 0 {}

        let pkt = cmd.build_packet();
        let wire_buffer = pkt.to_hid_buffer();

        self.handle.write(&wire_buffer)?;

        let start = std::time::Instant::now();
        let timeout = std::time::Duration::from_millis(timeout_ms.max(50) as u64);

        while start.elapsed() < timeout {
            let mut read_buf = [0u8; 65];
            let remaining_ms = (timeout.saturating_sub(start.elapsed()).as_millis() as i32).max(1);
            let bytes_read = match self.handle.read_timeout(&mut read_buf, remaining_ms) {
                Ok(n) if n > 0 => n,
                Ok(_) => continue,
                Err(e) => return Err(DeviceError::Hid(e)),
            };

            if let Ok(resp_pkt) = Packet::from_wire_bytes(&read_buf[..bytes_read]) {
                if let Ok(resp) = Parser::parse_packet(&resp_pkt) {
                    /* Match response strictly to the requested command type and register address */
                    match (&cmd, &resp) {
                        (
                            Command::ReadRegister { addr: req_addr, .. },
                            Response::RegisterData { addr: resp_addr, .. },
                        ) => {
                            if req_addr == resp_addr {
                                return Ok(resp);
                            }
                            continue;
                        }
                        (Command::ReadRegister { .. }, _) => continue,
                        (Command::GetBattery, Response::Battery { .. }) => return Ok(resp),
                        (Command::GetBattery, _) => continue,
                        (Command::GetIdentity, Response::Identity(_)) => return Ok(resp),
                        (Command::GetIdentity, _) => continue,
                        (Command::GetFirmware, Response::Firmware(_)) => return Ok(resp),
                        (Command::GetFirmware, _) => continue,
                        (Command::GetReceiverStatus, Response::Receiver(_)) => return Ok(resp),
                        (Command::GetReceiverStatus, _) => continue,
                        (Command::GetProfile, Response::Profile(_)) => return Ok(resp),
                        (Command::GetProfile, _) => continue,
                        (Command::SetProfile(_), Response::Ack) => return Ok(resp),
                        (Command::SetProfile(_), _) => continue,
                        _ => return Ok(resp),
                    }
                }
            }
        }

        Err(DeviceError::UnexpectedResponse)
    }

    /* Safe read-only: Query battery status and voltage (with fast retry if dongle returns 0% on initial wake) */
    pub fn query_battery(&self) -> Result<(BatteryStatus, u16), DeviceError> {
        let mut last_ok = None;
        let mut last_err = DeviceError::UnexpectedResponse;
        for attempt in 0..3 {
            match self.send_command(Command::GetBattery, 250) {
                Ok(Response::Battery { status, voltage_mv }) => {
                    if status.percentage > 0 && status.percentage <= 100 {
                        return Ok((status, voltage_mv));
                    }
                    last_ok = Some((status, voltage_mv));
                }
                Ok(_) => {
                    last_err = DeviceError::UnexpectedResponse;
                }
                Err(e) => {
                    last_err = e;
                }
            }
            if attempt < 2 {
                std::thread::sleep(std::time::Duration::from_millis(25));
            }
        }
        if let Some(res) = last_ok {
            Ok(res)
        } else {
            warn!("Failed to query battery: {last_err}");
            Err(last_err)
        }
    }

    /* Safe read-only: Query device Model/Client Identity (CID, MID) */
    pub fn query_identity(&self) -> Result<IdentityInfo, DeviceError> {
        match self.send_command(Command::GetIdentity, 600) {
            Ok(Response::Identity(info)) => Ok(info),
            Ok(_) => Err(DeviceError::UnexpectedResponse),
            Err(e) => {
                warn!("Failed to query identity: {e}");
                Err(e)
            }
        }
    }

    /* Safe read-only: Query device firmware version */
    pub fn query_firmware(&self) -> Result<String, DeviceError> {
        match self.send_command(Command::GetFirmware, 600) {
            Ok(Response::Firmware(ver)) => Ok(ver),
            Ok(_) => Err(DeviceError::UnexpectedResponse),
            Err(e) => {
                warn!("Failed to query firmware: {e}");
                Err(e)
            }
        }
    }

    /* Safe read-only: Query receiver online status */
    pub fn query_receiver(&self) -> Result<ReceiverInfo, DeviceError> {
        match self.send_command(Command::GetReceiverStatus, 600) {
            Ok(Response::Receiver(info)) => Ok(info),
            Ok(_) => Err(DeviceError::UnexpectedResponse),
            Err(e) => {
                warn!("Failed to query receiver: {e}");
                Err(e)
            }
        }
    }

    /* Read EEPROM register chunk (up to 10 bytes) */
    pub fn read_register(&self, addr: u16, len: u8) -> Result<Vec<u8>, DeviceError> {
        match self.send_command(Command::ReadRegister { addr, len: len.min(10) }, 600) {
            Ok(Response::RegisterData { addr: resp_addr, data }) => {
                if resp_addr == addr {
                    Ok(data)
                } else {
                    Err(DeviceError::UnexpectedResponse)
                }
            }
            Ok(_) => Err(DeviceError::UnexpectedResponse),
            Err(e) => Err(e),
        }
    }

    /* Write EEPROM register chunk (up to 10 bytes) and drain matching ACK echo */
    pub fn write_register(&self, addr: u16, data: &[u8]) -> Result<(), DeviceError> {
        /* Non-blocking drain of any stale packets before sending */
        let mut drain_buf = [0u8; 65];
        while self.handle.read_timeout(&mut drain_buf, 0).unwrap_or(0) > 0 {}

        let pkt = Command::WriteRegister {
            addr,
            data: data.to_vec(),
        }
        .build_packet();
        self.handle.write(&pkt.to_hid_buffer())?;

        /* Wait up to 80ms for the matching write echo/ACK so the bus stays synchronized */
        let start = std::time::Instant::now();
        let wait_limit = std::time::Duration::from_millis(80);
        while start.elapsed() < wait_limit {
            let remaining = (wait_limit.saturating_sub(start.elapsed()).as_millis() as i32).max(1);
            let mut ack_buf = [0u8; 65];
            let n = match self.handle.read_timeout(&mut ack_buf, remaining) {
                Ok(n) if n > 0 => n,
                _ => break,
            };
            if let Ok(resp_pkt) = Packet::from_wire_bytes(&ack_buf[..n]) {
                let echo_addr = u16::from_be_bytes([resp_pkt.payload[2], resp_pkt.payload[3]]);
                if resp_pkt.payload[0] == CMD_WRITE_EEPROM && echo_addr == addr {
                    break;
                }
            }
        }
        Ok(())
    }

    /* Update a 2-byte [val, 0x55 - val] pair inside the 6-byte ADDR_SYSTEM row with readback verification */
    fn write_system_pair(&self, offset: usize, val: u8, settle_ms: u64) -> Result<(), DeviceError> {
        if offset + 2 > 6 {
            return Err(DeviceError::UnexpectedResponse);
        }
        let pair = [val, 0x55u8.wrapping_sub(val)];
        for _attempt in 0..2 {
            if let Ok(mut row) = self.read_register(ADDR_SYSTEM, 6) {
                if row.len() >= 6 {
                    row[offset..offset + 2].copy_from_slice(&pair);
                    self.write_register(ADDR_SYSTEM, &row[..6])?;
                } else {
                    self.write_register(ADDR_SYSTEM + (offset as u16), &pair)?;
                }
            } else {
                self.write_register(ADDR_SYSTEM + (offset as u16), &pair)?;
            }

            std::thread::sleep(std::time::Duration::from_millis(settle_ms));
            if let Ok(rb) = self.read_register(ADDR_SYSTEM, 6) {
                if rb.len() >= 6 && rb[offset] == pair[0] && rb[offset + 1] == pair[1] {
                    return Ok(());
                }
            }
        }
        Err(DeviceError::UnexpectedResponse)
    }

    /* Set active DPI stage (0-indexed) */
    pub fn set_active_stage(&self, stage_idx: u8) -> Result<(), DeviceError> {
        self.write_system_pair(4, stage_idx, 35)
    }

    /* Set total active DPI stage count (1 to 6) */
    pub fn set_stage_count(&self, count: u8) -> Result<(), DeviceError> {
        let count_clamped = count.clamp(1, 6);
        self.write_system_pair(2, count_clamped, 35)
    }

    /* Set DPI for a specific stage (0-indexed) using the given sensor family with readback verification */
    pub fn set_stage_dpi_for(
        &self,
        stage_idx: u8,
        x: u32,
        y: u32,
        family: DpiFamily,
    ) -> Result<(), DeviceError> {
        let packed = atk_protocol::pack_dpi_stage_for(x, y, family);
        let addr = ADDR_DPI_BASE + (stage_idx as u16) * 4;
        for _attempt in 0..2 {
            self.write_register(addr, &packed)?;
            std::thread::sleep(std::time::Duration::from_millis(25));
            if let Ok(rb) = self.read_register(addr, 4) {
                if rb.len() >= 4 && rb[..4] == packed {
                    return Ok(());
                }
            }
        }
        Err(DeviceError::UnexpectedResponse)
    }

    /* Set DPI for a specific stage (0-indexed, Step50 encoding) with readback verification */
    pub fn set_stage_dpi(&self, stage_idx: u8, x: u32, y: u32) -> Result<(), DeviceError> {
        self.set_stage_dpi_for(stage_idx, x, y, DpiFamily::Step50)
    }

    /* Set RGB color for a DPI stage (0-indexed, 4-byte EEPROM record inside an 8-byte two-stage group at 0x002C) */
    pub fn set_stage_color(&self, stage_idx: u8, r: u8, g: u8, b: u8) -> Result<(), DeviceError> {
        let sum = r.wrapping_add(g).wrapping_add(b);
        let check = 0x55u8.wrapping_sub(sum);
        let record = [r, g, b, check];
        let group_addr = ADDR_STAGE_COLOR_BASE + ((stage_idx as u16) / 2) * 8;
        let slot_offset = ((stage_idx as usize) % 2) * 4;
        let fallback_addr = ADDR_STAGE_COLOR_BASE + (stage_idx as u16) * 4;

        for _attempt in 0..2 {
            let mut wrote_group = false;
            if let Ok(mut group) = self.read_register(group_addr, 8) {
                if group.len() >= 8 {
                    group[slot_offset..slot_offset + 4].copy_from_slice(&record);
                    self.write_register(group_addr, &group[..8])?;
                    wrote_group = true;
                }
            }
            if !wrote_group {
                self.write_register(fallback_addr, &record)?;
            }

            std::thread::sleep(std::time::Duration::from_millis(25));
            if let Ok(rb) = self.read_register(group_addr, 8) {
                if rb.len() >= slot_offset + 4 && rb[slot_offset..slot_offset + 4] == record {
                    return Ok(());
                }
            } else if !wrote_group {
                if let Ok(rb) = self.read_register(fallback_addr, 4) {
                    if rb.len() >= 4 && rb[..4] == record {
                        return Ok(());
                    }
                }
            }
        }
        Err(DeviceError::UnexpectedResponse)
    }

    /* Read stage RGB colors from EEPROM (stored in 8-byte groups of two 4-byte records at 0x002C) */
    pub fn read_stage_colors(&self, count: u8) -> Result<Vec<(u8, u8, u8)>, DeviceError> {
        let default_colors = [
            (155, 93, 229),  /* Stage 1: Purple */
            (255, 255, 255), /* Stage 2: White */
            (0, 180, 255),   /* Stage 3: Cyan/Blue */
            (255, 0, 128),   /* Stage 4: Magenta/Pink */
            (0, 230, 118),   /* Stage 5: Green */
            (255, 214, 0),   /* Stage 6: Yellow */
        ];
        let total = count.clamp(1, 6) as usize;
        let mut colors = Vec::with_capacity(total);
        let groups = total.div_ceil(2);
        for g in 0..groups {
            let group_addr = ADDR_STAGE_COLOR_BASE + (g as u16) * 8;
            let raw_group = self.read_register(group_addr, 8).ok();
            for slot in 0..2 {
                let idx = g * 2 + slot;
                if idx >= total {
                    break;
                }
                let mut found = None;
                if let Some(ref grp) = raw_group {
                    let offset = slot * 4;
                    if grp.len() >= offset + 4 {
                        let rec = &grp[offset..offset + 4];
                        let valid = rec[0]
                            .wrapping_add(rec[1])
                            .wrapping_add(rec[2])
                            .wrapping_add(rec[3])
                            == 0x55;
                        if valid {
                            found = Some((rec[0], rec[1], rec[2]));
                        }
                    }
                }
                if let Some(rgb) = found {
                    colors.push(rgb);
                } else {
                    let def = default_colors.get(idx).copied().unwrap_or((255, 255, 255));
                    colors.push(def);
                }
            }
        }
        Ok(colors)
    }

    /* Set polling rate with readback verification */
    pub fn set_polling_rate(&self, rate: PollingRate) -> Result<(), DeviceError> {
        self.write_system_pair(0, rate.to_code(), 100)
    }

    /* Set Lift-off Distance (LOD): 1 for 1.0 mm (Low/Standard), 2 for 2.0 mm (High) */
    pub fn set_lod(&self, lod_code: u8) -> Result<(), DeviceError> {
        let pair = [lod_code, 0x55u8.wrapping_sub(lod_code)];
        for _attempt in 0..2 {
            self.write_register(ADDR_LIFT_OFF, &pair)?;
            std::thread::sleep(std::time::Duration::from_millis(25));
            if let Ok(rb) = self.read_register(ADDR_LIFT_OFF, 2) {
                if rb.len() >= 2 && rb[..2] == pair {
                    return Ok(());
                }
            }
        }
        Err(DeviceError::UnexpectedResponse)
    }

    /* Read Lift-off Distance (LOD) code: 1 = 1.0 mm, 2 = 2.0 mm */
    pub fn get_lod(&self) -> Result<u8, DeviceError> {
        let data = self.read_register(ADDR_LIFT_OFF, 2)?;
        if data.len() >= 2 && data[0].wrapping_add(data[1]) == 0x55 {
            Ok(data[0])
        } else {
            Err(DeviceError::UnexpectedResponse)
        }
    }

    /* Update a 2-byte [val, 0x55 - val] pair inside the 10-byte ADDR_ADVANCED (0x00A9) block with readback verification */
    fn write_advanced_pair(&self, offset: usize, val: u8) -> Result<(), DeviceError> {
        let pair = [val, 0x55u8.wrapping_sub(val)];
        for _attempt in 0..2 {
            let mut wrote_full = false;
            if let Ok(mut block) = self.read_register(ADDR_ADVANCED, 10) {
                if block.len() >= 10 && offset + 2 <= 10 {
                    block[offset..offset + 2].copy_from_slice(&pair);
                    self.write_register(ADDR_ADVANCED, &block[..10])?;
                    wrote_full = true;
                }
            }
            if !wrote_full {
                self.write_register(ADDR_ADVANCED + (offset as u16), &pair)?;
            }

            std::thread::sleep(std::time::Duration::from_millis(30));
            if let Ok(rb) = self.read_register(ADDR_ADVANCED, 10) {
                if rb.len() >= offset + 2 && rb[offset..offset + 2] == pair {
                    return Ok(());
                }
            }
        }
        Err(DeviceError::UnexpectedResponse)
    }

    /* Set switch debounce stabilization delay (0 to 20 ms) at ADDR_ADVANCED offset 0 */
    pub fn set_debounce(&self, debounce_ms: u8) -> Result<(), DeviceError> {
        self.write_advanced_pair(0, debounce_ms)
    }

    /* Enable or disable sensor Motion Synchronization at ADDR_ADVANCED offset 2 */
    pub fn set_motion_sync(&self, enabled: bool) -> Result<(), DeviceError> {
        self.write_advanced_pair(2, if enabled { 1 } else { 0 })
    }

    /* Enable or disable Straight Line Correction (Angle Snapping) at ADDR_ADVANCED offset 6 */
    pub fn set_straight_line(&self, enabled: bool) -> Result<(), DeviceError> {
        self.write_advanced_pair(6, if enabled { 1 } else { 0 })
    }

    /* Enable or disable Ripple Correction (Anti-jitter smoothing) at ADDR_ADVANCED offset 8 */
    pub fn set_ripple_control(&self, enabled: bool) -> Result<(), DeviceError> {
        self.write_advanced_pair(8, if enabled { 1 } else { 0 })
    }

    /* Enable or disable Ultra Long Range / High Performance Sensor Mode at ADDR_SENSOR_MODE (0x00B5) */
    pub fn set_ultra_long_range(&self, enabled: bool) -> Result<(), DeviceError> {
        let mode = if enabled { 1u8 } else { 0u8 };
        let pair = [mode, 0x55u8.wrapping_sub(mode)];
        for _attempt in 0..2 {
            if let Ok(mut row) = self.read_register(ADDR_SENSOR_MODE, 6) {
                if row.len() >= 6 {
                    row[4..6].copy_from_slice(&pair);
                    self.write_register(ADDR_SENSOR_MODE, &row[..6])?;
                } else {
                    let fallback = [0x00, 0x55, 0x06, 0x4F, pair[0], pair[1]];
                    self.write_register(ADDR_SENSOR_MODE, &fallback)?;
                }
            } else {
                let fallback = [0x00, 0x55, 0x06, 0x4F, pair[0], pair[1]];
                self.write_register(ADDR_SENSOR_MODE, &fallback)?;
            }

            std::thread::sleep(std::time::Duration::from_millis(30));
            if let Ok(rb) = self.read_register(ADDR_SENSOR_MODE, 6) {
                if rb.len() >= 6 && rb[4..6] == pair {
                    return Ok(());
                }
            }
        }
        Err(DeviceError::UnexpectedResponse)
    }

    /* Set Sleep Time setting code (0: 30s, 1: 1m, 2: 2m, 3: 3m, 4: 5m, 5: 20m, 6: 25m, 7: 30m) at ADDR_ADVANCED offset 4 (10s units) */
    pub fn set_sleep_time(&self, code: u8) -> Result<(), DeviceError> {
        self.write_advanced_pair(4, sleep_index_to_units(code))
    }

    /* Set DPI indicator LED effect (mode: 0=Close, 1=Always On, 2=Breathing; brightness: 0..=2; speed: 0..=2) */
    pub fn set_dpi_light(&self, mode: u8, brightness: u8, speed: u8) -> Result<(), DeviceError> {
        let effect = match mode {
            0 => 0u8,
            2 => 2u8,
            _ => 1u8,
        };
        let bright_raw = if effect == 0 {
            0u8
        } else {
            match brightness {
                0 => 0x10u8,
                1 => 0x80u8,
                _ => 0xFFu8,
            }
        };
        let speed_raw = match speed {
            0 => 1u8,
            1 => 3u8,
            _ => 5u8,
        };
        let enabled = if effect == 0 { 0u8 } else { 1u8 };
        let block = [
            effect,
            0x55u8.wrapping_sub(effect),
            bright_raw,
            0x55u8.wrapping_sub(bright_raw),
            speed_raw,
            0x55u8.wrapping_sub(speed_raw),
            enabled,
            0x55u8.wrapping_sub(enabled),
        ];
        for _attempt in 0..2 {
            self.write_register(ADDR_DPI_LIGHT, &block)?;
            std::thread::sleep(std::time::Duration::from_millis(30));
            if let Ok((actual_mode, _, _)) = self.get_dpi_light() {
                if actual_mode == effect {
                    return Ok(());
                }
            }
        }
        Err(DeviceError::UnexpectedResponse)
    }

    /* Read DPI indicator LED settings from 0x004C (8-byte block of 4 value/checksum pairs) */
    pub fn get_dpi_light(&self) -> Result<(u8, u8, u8), DeviceError> {
        let raw = self.read_register(ADDR_DPI_LIGHT, 8)?;
        if raw.len() < 8 {
            return Err(DeviceError::UnexpectedResponse);
        }
        let decode_pair = |v: u8, c: u8| -> Option<u8> {
            if v == 0 && c == 0 {
                Some(0)
            } else if v.wrapping_add(c) == 0x55 {
                Some(v)
            } else {
                None
            }
        };
        let effect = decode_pair(raw[0], raw[1]).unwrap_or(0);
        let bright_raw = decode_pair(raw[2], raw[3]).unwrap_or(0xFF);
        let speed_raw = decode_pair(raw[4], raw[5]).unwrap_or(3);
        let enabled = decode_pair(raw[6], raw[7]).unwrap_or(0);

        let mode = if effect == 0 || enabled == 0 {
            0
        } else if effect == 2 {
            2
        } else {
            1
        };
        let brightness = if bright_raw == 0 {
            2
        } else if bright_raw <= 0x10 {
            0
        } else if bright_raw <= 0x80 {
            1
        } else {
            2
        };
        let speed = if speed_raw >= 5 {
            2
        } else if speed_raw >= 3 {
            1
        } else {
            0
        };
        Ok((mode, brightness, speed))
    }

    /* Read advanced hardware parameters: returns (debounce_ms, motion_sync, ripple_control) */
    pub fn get_advanced_settings(&self) -> Result<(u8, bool, bool), DeviceError> {
        let adv = self.read_register(ADDR_ADVANCED, 10)?;
        if adv.len() >= 10 {
            let debounce = adv[0];
            let motion_sync = adv[2] == 1;
            let ripple = adv[8] == 1;
            Ok((debounce, motion_sync, ripple))
        } else {
            Err(DeviceError::UnexpectedResponse)
        }
    }

    /* Read all advanced parameters: (debounce_ms, motion_sync, straight_line, ripple, ultra_long_range) */
    pub fn get_all_advanced_settings(&self) -> Result<(u8, bool, bool, bool, bool), DeviceError> {
        let adv = self.read_register(ADDR_ADVANCED, 10)?;
        if adv.len() >= 10 {
            let ultra = self
                .read_register(ADDR_SENSOR_MODE, 6)
                .ok()
                .and_then(|r| if r.len() >= 6 && r[4].wrapping_add(r[5]) == 0x55 { Some(r[4] != 0) } else { None })
                .unwrap_or(false);
            Ok((
                adv[0],
                adv[2] == 1,
                adv[6] == 1,
                adv[8] == 1,
                ultra,
            ))
        } else {
            Err(DeviceError::UnexpectedResponse)
        }
    }

    /* Read Sleep Time in seconds from ADDR_ADVANCED offset 4 (10s units) */
    pub fn get_sleep_time_seconds(&self) -> Result<u16, DeviceError> {
        let adv = self.read_register(ADDR_ADVANCED, 10)?;
        if adv.len() >= 6 {
            Ok((adv[4] as u16) * 10)
        } else {
            Err(DeviceError::UnexpectedResponse)
        }
    }

    /* Query active onboard profile slot (0..3) */
    pub fn get_profile(&self) -> Result<u8, DeviceError> {
        match self.send_command(Command::GetProfile, 400) {
            Ok(Response::Profile(idx)) if idx < 4 => Ok(idx),
            Ok(_) => Err(DeviceError::UnexpectedResponse),
            Err(e) => Err(e),
        }
    }

    /* Switch active onboard profile slot (0..3) with readback verification */
    pub fn set_profile(&self, profile_idx: u8) -> Result<(), DeviceError> {
        if profile_idx >= 4 {
            return Err(DeviceError::UnexpectedResponse);
        }
        for _attempt in 0..2 {
            self.send_command(Command::SetProfile(profile_idx), 400)?;
            std::thread::sleep(std::time::Duration::from_millis(80));
            if let Ok(actual) = self.get_profile() {
                if actual == profile_idx {
                    return Ok(());
                }
            }
        }
        Err(DeviceError::UnexpectedResponse)
    }

    /* Flush the active onboard profile to non-volatile flash by switching away and back */
    pub fn flush_profile_to_flash(&self) -> Result<(), DeviceError> {
        let current = self.get_profile()?;
        let other = if current == 0 { 1 } else { 0 };
        self.send_command(Command::SetProfile(other), 400)?;
        std::thread::sleep(std::time::Duration::from_millis(180));
        if let Err(e) = self.send_command(Command::SetProfile(current), 400) {
            let _ = self.send_command(Command::SetProfile(current), 400);
            return Err(e);
        }
        std::thread::sleep(std::time::Duration::from_millis(220));
        if matches!(self.get_profile(), Ok(p) if p == current) {
            Ok(())
        } else {
            let _ = self.set_profile(current);
            Err(DeviceError::UnexpectedResponse)
        }
    }

    /* Read sensor angle rotation (degrees -30..=+30, enabled) from ADDR_ANGLE (0x00BD) */
    pub fn get_sensor_angle(&self) -> Result<(i8, bool), DeviceError> {
        let raw = self.read_register(ADDR_ANGLE, 4)?;
        if raw.len() < 4 {
            return Err(DeviceError::UnexpectedResponse);
        }
        let deg_valid = raw[0].wrapping_add(raw[1]) == 0x55;
        let en_valid = raw[2].wrapping_add(raw[3]) == 0x55;
        let degrees = raw[0] as i8;
        if deg_valid && en_valid && raw[2] <= 1 && (-30..=30).contains(&degrees) {
            Ok((degrees, raw[2] != 0))
        } else {
            Err(DeviceError::UnexpectedResponse)
        }
    }

    /* Write sensor angle rotation (degrees -30..=+30, enabled) to ADDR_ANGLE (0x00BD) with readback verification */
    pub fn set_sensor_angle(&self, degrees: i8, enabled: bool) -> Result<(), DeviceError> {
        if !(-30..=30).contains(&degrees) {
            return Err(DeviceError::UnexpectedResponse);
        }
        let deg_u8 = degrees as u8;
        let en_u8 = if enabled { 1u8 } else { 0u8 };
        let block = [
            deg_u8,
            0x55u8.wrapping_sub(deg_u8),
            en_u8,
            0x55u8.wrapping_sub(en_u8),
        ];
        for _attempt in 0..2 {
            self.write_register(ADDR_ANGLE, &block)?;
            std::thread::sleep(std::time::Duration::from_millis(30));
            if let Ok((rb_deg, rb_en)) = self.get_sensor_angle() {
                if rb_deg == degrees && rb_en == enabled {
                    return Ok(());
                }
            }
        }
        Err(DeviceError::UnexpectedResponse)
    }

    /* Safe no-op: Compx Nordic MCU automatically commits register writes to flash memory */
    pub fn commit_profile(&self) -> Result<(), DeviceError> {
        Ok(())
    }

    /* Write a 4-byte button mapping record to EEPROM (ADDR_BUTTON_BASE + btn_idx * 4) with readback verification */
    pub fn set_button_mapping(&self, btn_index: u8, key_class: u8, val1: u8, val2: u8) -> Result<(), DeviceError> {
        let sum = key_class.wrapping_add(val1).wrapping_add(val2);
        let check = 0x55u8.wrapping_sub(sum);
        let record = [key_class, val1, val2, check];
        let addr = ADDR_BUTTON_BASE + (btn_index as u16) * 4;
        for _attempt in 0..2 {
            self.write_register(addr, &record)?;
            std::thread::sleep(std::time::Duration::from_millis(25));
            if let Ok(rb) = self.read_register(addr, 4) {
                if rb.len() >= 4 && rb[..4] == record {
                    return Ok(());
                }
            }
        }
        Err(DeviceError::UnexpectedResponse)
    }

    /* Write an arbitrary byte slice across sequential 10-byte EEPROM register chunks */
    pub fn write_eeprom_chunked(&self, base_addr: u16, data: &[u8]) -> Result<(), DeviceError> {
        let mut offset = 0usize;
        while offset < data.len() {
            let chunk_len = (data.len() - offset).min(10);
            self.write_register(base_addr + offset as u16, &data[offset..offset + chunk_len])?;
            offset += chunk_len;
            if offset < data.len() {
                std::thread::sleep(std::time::Duration::from_millis(15));
            }
        }
        Ok(())
    }

    /* Read an arbitrary byte slice across sequential 10-byte EEPROM register chunks */
    pub fn read_eeprom_chunked(&self, base_addr: u16, len: usize) -> Result<Vec<u8>, DeviceError> {
        let mut out = Vec::with_capacity(len);
        let mut offset = 0usize;
        while offset < len {
            let chunk_len = (len - offset).min(10) as u8;
            let chunk = self.read_register(base_addr + offset as u16, chunk_len)?;
            if chunk.len() < chunk_len as usize {
                return Err(DeviceError::UnexpectedResponse);
            }
            out.extend_from_slice(&chunk[..chunk_len as usize]);
            offset += chunk_len as usize;
        }
        Ok(out)
    }

    /* Write an extended keyboard shortcut or consumer media key into the button's 0x0100+ slot */
    pub fn set_button_extended(
        &self,
        btn_index: u8,
        action: ExtendedAction,
    ) -> Result<(), DeviceError> {
        let slot_addr = ADDR_EXTENDED_BUTTON_BASE + (btn_index as u16) * EXTENDED_BUTTON_STRIDE;
        let bytes = pack_extended_action(action);
        let mut verified = false;
        for _attempt in 0..2 {
            self.write_eeprom_chunked(slot_addr, &bytes)?;
            std::thread::sleep(std::time::Duration::from_millis(25));
            if let Ok(rb) = self.read_eeprom_chunked(slot_addr, bytes.len()) {
                if rb == bytes {
                    verified = true;
                    break;
                }
            }
        }
        if !verified {
            return Err(DeviceError::UnexpectedResponse);
        }
        self.set_button_mapping(btn_index, 0x05, 0x00, 0x00)
    }

    /* Read and decode an extended action from the button's 0x0100+ slot if present */
    pub fn read_button_extended(&self, btn_index: u8) -> Result<Option<ExtendedAction>, DeviceError> {
        let slot_addr = ADDR_EXTENDED_BUTTON_BASE + (btn_index as u16) * EXTENDED_BUTTON_STRIDE;
        let mut buf = self.read_register(slot_addr, 8)?;
        if buf.is_empty() || buf[0] == 0 || buf[0] > 8 {
            return Ok(None);
        }
        let total = 1 + (buf[0] as usize) * 3 + 1;
        if total > buf.len() {
            let remaining = total - buf.len();
            let tail = self.read_eeprom_chunked(slot_addr + buf.len() as u16, remaining)?;
            buf.extend_from_slice(&tail);
        }
        Ok(unpack_extended_action(&buf[..total]))
    }

    /* Read all 6 button mappings along with any decoded extended slot actions */
    pub fn read_button_actions(&self) -> Result<Vec<ButtonActionRecord>, DeviceError> {
        let base = self.read_button_mappings()?;
        let mut out = Vec::with_capacity(base.len());
        for (idx, (kc, v1, v2)) in base.into_iter().enumerate() {
            let ext = if kc == 0x05 {
                self.read_button_extended(idx as u8).ok().flatten()
            } else {
                None
            };
            out.push((kc, v1, v2, ext));
        }
        Ok(out)
    }

    /* Read all 6 button mappings from EEPROM */
    pub fn read_button_mappings(&self) -> Result<Vec<(u8, u8, u8)>, DeviceError> {
        let mut mappings = Vec::new();
        for i in 0..6 {
            let addr = ADDR_BUTTON_BASE + (i as u16) * 4;
            if let Ok(rec) = self.read_register(addr, 4) {
                if rec.len() >= 4 {
                    let valid = rec[0].wrapping_add(rec[1]).wrapping_add(rec[2]).wrapping_add(rec[3]) == 0x55;
                    if valid {
                        mappings.push((rec[0], rec[1], rec[2]));
                        continue;
                    }
                }
            }
            mappings.push((0x01, 1 << i, 0));
        }
        Ok(mappings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sleep_units_roundtrip() {
        for idx in 0..8_u8 {
            let units = sleep_index_to_units(idx);
            assert_eq!(sleep_units_to_index(units), idx as usize);
        }
    }
}
