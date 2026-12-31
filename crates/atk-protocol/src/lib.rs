/*
 * Pure ATK protocol layer: commands, responses, packets, checksum, and validation.
 *
 * This crate does NOT depend on HID libraries or UI frameworks.
 */

pub mod battery;
pub mod buttons;
pub mod checksum;
pub mod commands;
pub mod constants;
pub mod dpi;
pub mod packet;
pub mod parser;
pub mod polling;
pub mod response;

pub use battery::BatteryStatus;
pub use buttons::{
    format_shortcut_combo, hid_keycode_from_name, hid_keycode_to_name, pack_extended_action,
    parse_shortcut_combo, unpack_extended_action, ButtonAction, ExtendedAction, MouseButton,
    ShortcutSpec, MOD_LALT, MOD_LCTRL, MOD_LSHIFT, MOD_LWIN, MOD_RALT, MOD_RCTRL, MOD_RSHIFT,
    MOD_RWIN,
};
pub use checksum::*;
pub use commands::Command;
pub use constants::*;
pub use dpi::{
    decode_dpi_axis, decode_dpi_axis_for, encode_dpi_axis, encode_dpi_axis_for, pack_dpi_stage,
    pack_dpi_stage_for, unpack_dpi_stage, unpack_dpi_stage_for, DpiConfig, DpiError, DpiFamily,
    DpiStage, DpiValue,
};
pub use packet::{Packet, PacketError};
pub use parser::{resolve_model_name, ParseError, Parser};
pub use polling::{PollingRate, UnsupportedPollingRateError};
pub use response::{IdentityInfo, ReceiverInfo, Response};
