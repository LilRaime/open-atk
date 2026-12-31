/* Mouse buttons, mappings, standard actions, and extended HID shortcuts. */

/* USB HID keyboard modifier bitmask constants */
pub const MOD_LCTRL: u8 = 0x01;
pub const MOD_LSHIFT: u8 = 0x02;
pub const MOD_LALT: u8 = 0x04;
pub const MOD_LWIN: u8 = 0x08;
pub const MOD_RCTRL: u8 = 0x10;
pub const MOD_RSHIFT: u8 = 0x20;
pub const MOD_RALT: u8 = 0x40;
pub const MOD_RWIN: u8 = 0x80;

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    Forward,
    Back,
    DpiSwitch,
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ButtonAction {
    Default,
    Disabled,
    ClickLeft,
    ClickRight,
    ClickMiddle,
    BrowserForward,
    BrowserBack,
    DpiCycle,
    DpiStage(usize),
    KeyboardKey(u16),
    MacroId(String),
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShortcutSpec {
    pub modifiers: u8,
    pub keycode: u8,
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtendedAction {
    Keyboard(ShortcutSpec),
    Media(u16),
}

/* Maps canonical key name (and common aliases) to USB HID Usage Page 0x07 code */
pub fn hid_keycode_from_name(name: &str) -> Option<u8> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.len() == 1 {
        let ch = trimmed.chars().next()?.to_ascii_uppercase();
        return match ch {
            'A'..='Z' => Some(0x04 + (ch as u8 - b'A')),
            '1'..='9' => Some(0x1E + (ch as u8 - b'1')),
            '0' => Some(0x27),
            '-' => Some(0x2D),
            '=' => Some(0x2E),
            '[' => Some(0x2F),
            ']' => Some(0x30),
            '\\' => Some(0x31),
            ';' => Some(0x33),
            '\'' => Some(0x34),
            '`' => Some(0x35),
            ',' => Some(0x36),
            '.' => Some(0x37),
            '/' => Some(0x38),
            _ => None,
        };
    }

    match trimmed.to_ascii_lowercase().as_str() {
        "enter" | "return" => Some(0x28),
        "esc" | "escape" => Some(0x29),
        "backspace" | "bksp" => Some(0x2A),
        "tab" => Some(0x2B),
        "space" => Some(0x2C),
        "minus" => Some(0x2D),
        "equal" | "equals" => Some(0x2E),
        "capslock" | "caps" => Some(0x39),
        "f1" => Some(0x3A),
        "f2" => Some(0x3B),
        "f3" => Some(0x3C),
        "f4" => Some(0x3D),
        "f5" => Some(0x3E),
        "f6" => Some(0x3F),
        "f7" => Some(0x40),
        "f8" => Some(0x41),
        "f9" => Some(0x42),
        "f10" => Some(0x43),
        "f11" => Some(0x44),
        "f12" => Some(0x45),
        "printscreen" | "prtsc" => Some(0x46),
        "scrolllock" => Some(0x47),
        "pause" => Some(0x48),
        "insert" | "ins" => Some(0x49),
        "home" => Some(0x4A),
        "pageup" | "pgup" => Some(0x4B),
        "delete" | "del" => Some(0x4C),
        "end" => Some(0x4D),
        "pagedown" | "pgdn" => Some(0x4E),
        "right" | "arrowright" => Some(0x4F),
        "left" | "arrowleft" => Some(0x50),
        "down" | "arrowdown" => Some(0x51),
        "up" | "arrowup" => Some(0x52),
        "f13" => Some(0x68),
        "f14" => Some(0x69),
        "f15" => Some(0x6A),
        "f16" => Some(0x6B),
        "f17" => Some(0x6C),
        "f18" => Some(0x6D),
        "f19" => Some(0x6E),
        "f20" => Some(0x6F),
        "f21" => Some(0x70),
        "f22" => Some(0x71),
        "f23" => Some(0x72),
        "f24" => Some(0x73),
        _ => None,
    }
}

/* Maps a USB HID Usage Page 0x07 keycode back to its canonical display name */
pub fn hid_keycode_to_name(code: u8) -> Option<&'static str> {
    match code {
        0x04 => Some("A"),
        0x05 => Some("B"),
        0x06 => Some("C"),
        0x07 => Some("D"),
        0x08 => Some("E"),
        0x09 => Some("F"),
        0x0A => Some("G"),
        0x0B => Some("H"),
        0x0C => Some("I"),
        0x0D => Some("J"),
        0x0E => Some("K"),
        0x0F => Some("L"),
        0x10 => Some("M"),
        0x11 => Some("N"),
        0x12 => Some("O"),
        0x13 => Some("P"),
        0x14 => Some("Q"),
        0x15 => Some("R"),
        0x16 => Some("S"),
        0x17 => Some("T"),
        0x18 => Some("U"),
        0x19 => Some("V"),
        0x1A => Some("W"),
        0x1B => Some("X"),
        0x1C => Some("Y"),
        0x1D => Some("Z"),
        0x1E => Some("1"),
        0x1F => Some("2"),
        0x20 => Some("3"),
        0x21 => Some("4"),
        0x22 => Some("5"),
        0x23 => Some("6"),
        0x24 => Some("7"),
        0x25 => Some("8"),
        0x26 => Some("9"),
        0x27 => Some("0"),
        0x28 => Some("Enter"),
        0x29 => Some("Esc"),
        0x2A => Some("Backspace"),
        0x2B => Some("Tab"),
        0x2C => Some("Space"),
        0x2D => Some("-"),
        0x2E => Some("="),
        0x2F => Some("["),
        0x30 => Some("]"),
        0x31 => Some("\\"),
        0x33 => Some(";"),
        0x34 => Some("'"),
        0x35 => Some("`"),
        0x36 => Some(","),
        0x37 => Some("."),
        0x38 => Some("/"),
        0x39 => Some("CapsLock"),
        0x3A => Some("F1"),
        0x3B => Some("F2"),
        0x3C => Some("F3"),
        0x3D => Some("F4"),
        0x3E => Some("F5"),
        0x3F => Some("F6"),
        0x40 => Some("F7"),
        0x41 => Some("F8"),
        0x42 => Some("F9"),
        0x43 => Some("F10"),
        0x44 => Some("F11"),
        0x45 => Some("F12"),
        0x46 => Some("PrintScreen"),
        0x47 => Some("ScrollLock"),
        0x48 => Some("Pause"),
        0x49 => Some("Insert"),
        0x4A => Some("Home"),
        0x4B => Some("PageUp"),
        0x4C => Some("Delete"),
        0x4D => Some("End"),
        0x4E => Some("PageDown"),
        0x4F => Some("Right"),
        0x50 => Some("Left"),
        0x51 => Some("Down"),
        0x52 => Some("Up"),
        0x68 => Some("F13"),
        0x69 => Some("F14"),
        0x6A => Some("F15"),
        0x6B => Some("F16"),
        0x6C => Some("F17"),
        0x6D => Some("F18"),
        0x6E => Some("F19"),
        0x6F => Some("F20"),
        0x70 => Some("F21"),
        0x71 => Some("F22"),
        0x72 => Some("F23"),
        0x73 => Some("F24"),
        _ => None,
    }
}

/* Parses a combo string like "Ctrl+Shift+C", "Space", or "Alt+Tab" into a ShortcutSpec */
pub fn parse_shortcut_combo(combo: &str) -> Option<ShortcutSpec> {
    let mut modifiers = 0u8;
    let mut keycode = 0u8;

    for raw in combo.split('+') {
        let part = raw.trim();
        if part.is_empty() {
            continue;
        }
        match part.to_ascii_lowercase().as_str() {
            "ctrl" | "control" | "lctrl" => modifiers |= MOD_LCTRL,
            "shift" | "lshift" => modifiers |= MOD_LSHIFT,
            "alt" | "lalt" => modifiers |= MOD_LALT,
            "win" | "super" | "meta" | "gui" | "lwin" => modifiers |= MOD_LWIN,
            "rctrl" => modifiers |= MOD_RCTRL,
            "rshift" => modifiers |= MOD_RSHIFT,
            "ralt" => modifiers |= MOD_RALT,
            "rwin" => modifiers |= MOD_RWIN,
            other => {
                if keycode != 0 {
                    return None;
                }
                keycode = hid_keycode_from_name(other)?;
            }
        }
    }

    if modifiers == 0 && keycode == 0 {
        return None;
    }

    Some(ShortcutSpec { modifiers, keycode })
}

/* Formats a ShortcutSpec into canonical order (Ctrl+Shift+Alt+Win+<Key>) */
pub fn format_shortcut_combo(spec: ShortcutSpec) -> String {
    let mut parts: Vec<String> = Vec::new();
    if spec.modifiers & MOD_LCTRL != 0 {
        parts.push("Ctrl".to_string());
    }
    if spec.modifiers & MOD_RCTRL != 0 {
        parts.push("RCtrl".to_string());
    }
    if spec.modifiers & MOD_LSHIFT != 0 {
        parts.push("Shift".to_string());
    }
    if spec.modifiers & MOD_RSHIFT != 0 {
        parts.push("RShift".to_string());
    }
    if spec.modifiers & MOD_LALT != 0 {
        parts.push("Alt".to_string());
    }
    if spec.modifiers & MOD_RALT != 0 {
        parts.push("RAlt".to_string());
    }
    if spec.modifiers & MOD_LWIN != 0 {
        parts.push("Win".to_string());
    }
    if spec.modifiers & MOD_RWIN != 0 {
        parts.push("RWin".to_string());
    }
    if spec.keycode != 0 {
        if let Some(name) = hid_keycode_to_name(spec.keycode) {
            parts.push(name.to_string());
        } else {
            parts.push(format!("0x{:02X}", spec.keycode));
        }
    }
    parts.join("+")
}

/* Encodes an extended button action into the Compx17 slot event-list format with 0x55 checksum */
pub fn pack_extended_action(action: ExtendedAction) -> Vec<u8> {
    let mut events: Vec<[u8; 3]> = Vec::new();
    match action {
        ExtendedAction::Keyboard(ShortcutSpec { modifiers, keycode }) => {
            if modifiers != 0 && keycode != 0 {
                events.push([0x80, modifiers, 0x00]);
                events.push([0x81, keycode, 0x00]);
                events.push([0x40, modifiers, 0x00]);
                events.push([0x41, keycode, 0x00]);
            } else if keycode != 0 {
                events.push([0x81, keycode, 0x00]);
                events.push([0x41, keycode, 0x00]);
            } else if modifiers != 0 {
                events.push([0x80, modifiers, 0x00]);
                events.push([0x40, modifiers, 0x00]);
            }
        }
        ExtendedAction::Media(usage) => {
            let lo = (usage & 0xFF) as u8;
            let hi = (usage >> 8) as u8;
            events.push([0x82, lo, hi]);
            events.push([0x42, lo, hi]);
        }
    }

    let mut buf = Vec::with_capacity(1 + events.len() * 3 + 1);
    buf.push(events.len() as u8);
    for ev in events {
        buf.extend_from_slice(&ev);
    }
    let sum = buf.iter().fold(0u8, |acc, &b| acc.wrapping_add(b));
    buf.push(0x55u8.wrapping_sub(sum));
    buf
}

/* Decodes a Compx17 extended button slot event list after verifying its 0x55 checksum */
pub fn unpack_extended_action(data: &[u8]) -> Option<ExtendedAction> {
    if data.len() < 5 {
        return None;
    }
    let count = data[0] as usize;
    if !(1..=8).contains(&count) {
        return None;
    }
    let total = 1 + count * 3 + 1;
    if total > data.len() {
        return None;
    }
    let sum = data[..total]
        .iter()
        .fold(0u8, |acc, &b| acc.wrapping_add(b));
    if sum != 0x55 {
        return None;
    }

    let mut modifiers = 0u8;
    let mut keycode = 0u8;
    let mut media: Option<u16> = None;

    for idx in 0..count {
        let base = 1 + idx * 3;
        let ev_type = data[base];
        let lo = data[base + 1];
        let hi = data[base + 2];
        match ev_type {
            0x80 => modifiers |= lo,
            0x81 => keycode = lo,
            0x82 => media = Some(u16::from_le_bytes([lo, hi])),
            _ => {}
        }
    }

    if let Some(m) = media {
        Some(ExtendedAction::Media(m))
    } else if modifiers != 0 || keycode != 0 {
        Some(ExtendedAction::Keyboard(ShortcutSpec { modifiers, keycode }))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ctrl_c_extended_slot_encoding() {
        let spec = parse_shortcut_combo("Ctrl+C").expect("parse Ctrl+C");
        assert_eq!(spec.modifiers, MOD_LCTRL);
        assert_eq!(spec.keycode, 0x06);

        let action = ExtendedAction::Keyboard(spec);
        let packed = pack_extended_action(action);
        assert_eq!(packed.len(), 14);
        assert_eq!(
            &packed[..13],
            &[0x04, 0x80, 0x01, 0x00, 0x81, 0x06, 0x00, 0x40, 0x01, 0x00, 0x41, 0x06, 0x00]
        );
        let sum = packed.iter().fold(0u8, |acc, &b| acc.wrapping_add(b));
        assert_eq!(sum, 0x55);
        assert_eq!(unpack_extended_action(&packed), Some(action));
    }

    #[test]
    fn test_extended_action_roundtrips() {
        for combo in ["Space", "F13", "Ctrl+Shift+Esc", "Alt+Tab", "Win+D"] {
            let spec = parse_shortcut_combo(combo).unwrap_or_else(|| panic!("parse {combo}"));
            let act = ExtendedAction::Keyboard(spec);
            let packed = pack_extended_action(act);
            let unpacked = unpack_extended_action(&packed).expect("unpack");
            assert_eq!(unpacked, act);
            assert_eq!(format_shortcut_combo(spec), combo);
        }

        let media = ExtendedAction::Media(0x00E9);
        let packed_media = pack_extended_action(media);
        assert_eq!(packed_media.len(), 8);
        assert_eq!(unpack_extended_action(&packed_media), Some(media));
    }

    #[test]
    fn test_invalid_extended_slot_checksum_rejected() {
        let mut packed = pack_extended_action(ExtendedAction::Media(0x00E9));
        packed[2] ^= 0xFF;
        assert_eq!(unpack_extended_action(&packed), None);
    }
}

