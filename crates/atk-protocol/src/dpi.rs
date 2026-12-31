/* DPI levels, stages, and validation. */

use thiserror::Error;

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct DpiValue(pub u16);

#[derive(Error, Debug, PartialEq, Eq)]
pub enum DpiError {
    #[error("DPI {0} is out of supported range ({min} - {max})", min = DpiValue::MIN.0, max = DpiValue::MAX.0)]
    OutOfRange(u16),
    #[error("DPI {0} must be a multiple of step size {1}")]
    InvalidStep(u16, u16),
    #[error("Invalid active DPI stage index {0}, max allowed is {1}")]
    InvalidStageIndex(usize, usize),
    #[error("A minimum of 1 DPI stage is required")]
    EmptyStages,
    #[error("Exceeded maximum of {0} DPI stages")]
    TooManyStages(usize),
}

impl DpiValue {
    pub const MIN: DpiValue = DpiValue(50);
    pub const MAX: DpiValue = DpiValue(30000);
    pub const STEP: u16 = 50;

    pub fn new(value: u16) -> Result<Self, DpiError> {
        if !(Self::MIN.0..=Self::MAX.0).contains(&value) {
            return Err(DpiError::OutOfRange(value));
        }
        if !value.is_multiple_of(Self::STEP) {
            return Err(DpiError::InvalidStep(value, Self::STEP));
        }
        Ok(DpiValue(value))
    }

    pub fn raw(self) -> u16 {
        self.0
    }
}

/* Represents a single DPI stage (which can have an RGB indicator color associated). */
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DpiStage {
    pub dpi: DpiValue,
    /* RGB color for this stage: (R, G, B) */
    pub color: (u8, u8, u8),
}

impl DpiStage {
    pub fn new(dpi: DpiValue, color: (u8, u8, u8)) -> Self {
        Self { dpi, color }
    }
}

/* Collection of DPI stages and the currently active stage index. */
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DpiConfig {
    pub stages: Vec<DpiStage>,
    pub active_stage_idx: usize,
}

impl DpiConfig {
    pub const MAX_STAGES: usize = 6;

    pub fn new(stages: Vec<DpiStage>, active_stage_idx: usize) -> Result<Self, DpiError> {
        if stages.is_empty() {
            return Err(DpiError::EmptyStages);
        }
        if stages.len() > Self::MAX_STAGES {
            return Err(DpiError::TooManyStages(Self::MAX_STAGES));
        }
        if active_stage_idx >= stages.len() {
            return Err(DpiError::InvalidStageIndex(
                active_stage_idx,
                stages.len() - 1,
            ));
        }
        Ok(Self {
            stages,
            active_stage_idx,
        })
    }

    pub fn active_stage(&self) -> &DpiStage {
        &self.stages[self.active_stage_idx]
    }

    pub fn default_r1_pro_max() -> Self {
        Self {
            stages: vec![
                DpiStage::new(DpiValue(400), (255, 0, 0)),
                DpiStage::new(DpiValue(800), (0, 0, 255)),
                DpiStage::new(DpiValue(1600), (0, 255, 0)),
                DpiStage::new(DpiValue(3200), (255, 255, 0)),
            ],
            active_stage_idx: 1,
        }
    }
}

/* Sensor DPI encoding family */
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DpiFamily {
    #[default]
    Step50,
    Ultra,
}

impl DpiFamily {
    pub fn min_dpi(self) -> u32 {
        match self {
            DpiFamily::Step50 => 50,
            DpiFamily::Ultra => 10,
        }
    }

    pub fn max_dpi(self) -> u32 {
        match self {
            DpiFamily::Step50 => 30000,
            DpiFamily::Ultra => 42000,
        }
    }

    pub fn step_for(self, dpi: u32) -> u32 {
        match self {
            DpiFamily::Step50 => {
                if dpi > 30000 {
                    100
                } else {
                    50
                }
            }
            DpiFamily::Ultra => {
                if dpi <= 10000 {
                    10
                } else if dpi <= 30000 {
                    50
                } else {
                    100
                }
            }
        }
    }

    pub fn snap(self, dpi: u32) -> u32 {
        let clamped = dpi.clamp(self.min_dpi(), self.max_dpi());
        let step = self.step_for(clamped);
        let snapped = ((clamped + step / 2) / step) * step;
        snapped.clamp(self.min_dpi(), self.max_dpi())
    }

    pub fn is_valid(self, dpi: u32) -> bool {
        if !(self.min_dpi()..=self.max_dpi()).contains(&dpi) {
            return false;
        }
        dpi.is_multiple_of(self.step_for(dpi))
    }
}

/* Encode a single axis DPI value into (byte, nibble) */
pub fn encode_dpi_axis(dpi: u32) -> (u8, u8) {
    let doubled = dpi > 30000;
    let step = if doubled { 100 } else { 50 };
    let count = (dpi / step).saturating_sub(1);
    let byte = (count & 0xFF) as u8;
    let nibble = ((((count >> 8) & 0x03) << 2) | (if doubled { 1 } else { 0 })) as u8;
    (byte, nibble)
}

/* Decode a single axis DPI value from (byte, nibble) */
pub fn decode_dpi_axis(byte: u8, nibble: u8) -> u32 {
    let count = (byte as u32) | (((nibble as u32 >> 2) & 0x03) << 8);
    let doubled = (nibble & 1) != 0;
    let step = if doubled { 100 } else { 50 };
    (count + 1) * step
}

/* Pack X and Y DPI into the 4-byte EEPROM record */
pub fn pack_dpi_stage(x: u32, y: u32) -> [u8; 4] {
    let (xb, xn) = encode_dpi_axis(x);
    let (yb, yn) = encode_dpi_axis(y);
    let mode = ((yn & 0x0F) << 4) | (xn & 0x0F);
    let total = xb.wrapping_add(yb).wrapping_add(mode);
    let check = 0x55u8.wrapping_sub(total);
    [xb, yb, mode, check]
}

/* Unpack 4-byte EEPROM record into (x_dpi, y_dpi) */
pub fn unpack_dpi_stage(data: &[u8]) -> Option<(u32, u32)> {
    if data.len() < 4 {
        return None;
    }
    let sum = data[0]
        .wrapping_add(data[1])
        .wrapping_add(data[2])
        .wrapping_add(data[3]);
    if sum != 0x55 {
        return None;
    }
    let x = decode_dpi_axis(data[0], data[2] & 0x0F);
    let y = decode_dpi_axis(data[1], (data[2] >> 4) & 0x0F);
    Some((x, y))
}

/* Encode a single axis DPI value using the given sensor family */
pub fn encode_dpi_axis_for(dpi: u32, family: DpiFamily) -> (u8, u8) {
    match family {
        DpiFamily::Step50 => encode_dpi_axis(dpi),
        DpiFamily::Ultra => {
            let (mut value, doubled) = if dpi > 30000 {
                (dpi.div_ceil(2), 1u8)
            } else {
                (dpi, 0u8)
            };
            value = value.clamp(10, 30000);
            if value <= 10000 {
                let code = (value / 10).saturating_sub(1);
                let byte = (code & 0xFF) as u8;
                let nibble = ((((code >> 8) & 0x03) << 2) as u8 | doubled) & 0x0F;
                (byte, nibble)
            } else {
                let code = value.saturating_sub(10050) / 50;
                let byte = (code & 0xFF) as u8;
                let nibble = ((((code >> 8) & 0x03) << 2) as u8 | 2 | doubled) & 0x0F;
                (byte, nibble)
            }
        }
    }
}

/* Decode a single axis DPI value using the given sensor family */
pub fn decode_dpi_axis_for(byte: u8, nibble: u8, family: DpiFamily) -> u32 {
    match family {
        DpiFamily::Step50 => decode_dpi_axis(byte, nibble),
        DpiFamily::Ultra => {
            let code = (byte as u32) | (((nibble as u32 >> 2) & 0x03) << 8);
            let high_range = (nibble & 2) != 0;
            let doubled = (nibble & 1) != 0;
            let base = if high_range {
                10050 + code * 50
            } else {
                (code + 1) * 10
            };
            if doubled {
                base * 2
            } else {
                base
            }
        }
    }
}

/* Pack X and Y DPI into the 4-byte EEPROM record for the given sensor family */
pub fn pack_dpi_stage_for(x: u32, y: u32, family: DpiFamily) -> [u8; 4] {
    match family {
        DpiFamily::Step50 => pack_dpi_stage(x, y),
        DpiFamily::Ultra => {
            let (xb, xn) = encode_dpi_axis_for(x, DpiFamily::Ultra);
            let (yb, yn) = encode_dpi_axis_for(y, DpiFamily::Ultra);
            let mode = ((yn & 0x0F) << 4) | (xn & 0x0F);
            let total = xb.wrapping_add(yb).wrapping_add(mode);
            let check = 0x55u8.wrapping_sub(total);
            [xb, yb, mode, check]
        }
    }
}

/* Unpack 4-byte EEPROM record into (x_dpi, y_dpi) for the given sensor family */
pub fn unpack_dpi_stage_for(data: &[u8], family: DpiFamily) -> Option<(u32, u32)> {
    match family {
        DpiFamily::Step50 => unpack_dpi_stage(data),
        DpiFamily::Ultra => {
            if data.len() < 4 {
                return None;
            }
            let sum = data[0]
                .wrapping_add(data[1])
                .wrapping_add(data[2])
                .wrapping_add(data[3]);
            if sum != 0x55 {
                return None;
            }
            let x = decode_dpi_axis_for(data[0], data[2] & 0x0F, DpiFamily::Ultra);
            let y = decode_dpi_axis_for(data[1], (data[2] >> 4) & 0x0F, DpiFamily::Ultra);
            Some((x, y))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dpi_roundtrip_800() {
        let packed = pack_dpi_stage(800, 800);
        assert_eq!(packed, [0x0F, 0x0F, 0x00, 0x37]);
        let (x, y) = unpack_dpi_stage(&packed).unwrap();
        assert_eq!(x, 800);
        assert_eq!(y, 800);
    }

    #[test]
    fn test_dpi_roundtrip_1600() {
        let packed = pack_dpi_stage(1600, 1600);
        let (x, y) = unpack_dpi_stage(&packed).unwrap();
        assert_eq!(x, 1600);
        assert_eq!(y, 1600);
    }

    #[test]
    fn test_dpi_ultra_roundtrips() {
        let values = [10, 450, 800, 1620, 10000, 10050, 20000, 30000, 36000, 42000];
        for v in values {
            assert!(DpiFamily::Ultra.is_valid(v), "expected {v} valid for Ultra");
            let packed = pack_dpi_stage_for(v, v, DpiFamily::Ultra);
            let (x, y) = unpack_dpi_stage_for(&packed, DpiFamily::Ultra)
                .unwrap_or_else(|| panic!("failed to unpack Ultra DPI {v}"));
            assert_eq!((x, y), (v, v));
        }
    }
}
