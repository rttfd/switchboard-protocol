//! ADS1115 programmable gain amplifier settings.

/// ADC gain (PGA) setting. Determines the full-scale voltage range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum AdcGain {
    /// +/-6.144V (not full scale, VDD limited)
    Gain2_3 = 0,
    /// +/-4.096V
    Gain1 = 1,
    /// +/-2.048V
    Gain2 = 2,
    /// +/-1.024V
    Gain4 = 3,
    /// +/-0.512V
    Gain8 = 4,
    /// +/-0.256V
    Gain16 = 5,
}

impl AdcGain {
    /// Parse a gain setting. Returns `None` for out-of-range values.
    #[must_use]
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Gain2_3),
            1 => Some(Self::Gain1),
            2 => Some(Self::Gain2),
            3 => Some(Self::Gain4),
            4 => Some(Self::Gain8),
            5 => Some(Self::Gain16),
            _ => None,
        }
    }

    /// Full-scale voltage for this gain setting (in millivolts).
    #[must_use]
    pub const fn full_scale_mv(&self) -> u16 {
        match self {
            Self::Gain2_3 => 6144,
            Self::Gain1 => 4096,
            Self::Gain2 => 2048,
            Self::Gain4 => 1024,
            Self::Gain8 => 512,
            Self::Gain16 => 256,
        }
    }
}
