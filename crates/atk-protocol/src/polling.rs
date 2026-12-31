/* Polling rate settings and conversion. */

use thiserror::Error;

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u16)]
pub enum PollingRate {
    Hz125 = 125,
    Hz250 = 250,
    Hz500 = 500,
    Hz1000 = 1000,
    Hz2000 = 2000,
    Hz4000 = 4000,
    Hz8000 = 8000,
}

#[derive(Error, Debug, PartialEq, Eq)]
#[error("Unsupported polling rate {0} Hz")]
pub struct UnsupportedPollingRateError(pub u16);

impl PollingRate {
    pub fn from_hz(hz: u16) -> Result<Self, UnsupportedPollingRateError> {
        match hz {
            125 => Ok(PollingRate::Hz125),
            250 => Ok(PollingRate::Hz250),
            500 => Ok(PollingRate::Hz500),
            1000 => Ok(PollingRate::Hz1000),
            2000 => Ok(PollingRate::Hz2000),
            4000 => Ok(PollingRate::Hz4000),
            8000 => Ok(PollingRate::Hz8000),
            other => Err(UnsupportedPollingRateError(other)),
        }
    }

    pub fn to_hz(self) -> u16 {
        self as u16
    }

    /* Decodes a hardware EEPROM polling rate opcode into a PollingRate variant */
    pub fn from_code(code: u8) -> Option<Self> {
        match code {
            0x08 => Some(PollingRate::Hz125),
            0x04 => Some(PollingRate::Hz250),
            0x02 => Some(PollingRate::Hz500),
            0x01 => Some(PollingRate::Hz1000),
            0x10 => Some(PollingRate::Hz2000),
            0x20 => Some(PollingRate::Hz4000),
            0x40 => Some(PollingRate::Hz8000),
            _ => None,
        }
    }

    /* Encodes a PollingRate variant into its hardware EEPROM opcode */
    pub fn to_code(self) -> u8 {
        match self {
            PollingRate::Hz125 => 0x08,
            PollingRate::Hz250 => 0x04,
            PollingRate::Hz500 => 0x02,
            PollingRate::Hz1000 => 0x01,
            PollingRate::Hz2000 => 0x10,
            PollingRate::Hz4000 => 0x20,
            PollingRate::Hz8000 => 0x40,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_polling_rate_code_roundtrip() {
        for hz in [125_u16, 250, 500, 1000, 2000, 4000, 8000] {
            let rate = PollingRate::from_hz(hz).expect("valid polling rate");
            let code = rate.to_code();
            assert_eq!(PollingRate::from_code(code), Some(rate));
            assert_eq!(rate.to_hz(), hz);
        }
        assert_eq!(PollingRate::from_code(0xFF), None);
    }
}

