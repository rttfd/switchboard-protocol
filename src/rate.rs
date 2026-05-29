//! ADS1115 data rate settings.

/// ADC data rate (samples per second).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum AdcRate {
    Sps8 = 0,
    Sps16 = 1,
    Sps32 = 2,
    Sps64 = 3,
    Sps128 = 4,
    Sps250 = 5,
    Sps475 = 6,
    Sps860 = 7,
}

impl AdcRate {
    /// Parse a data rate setting. Returns `None` for out-of-range values.
    #[must_use]
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Sps8),
            1 => Some(Self::Sps16),
            2 => Some(Self::Sps32),
            3 => Some(Self::Sps64),
            4 => Some(Self::Sps128),
            5 => Some(Self::Sps250),
            6 => Some(Self::Sps475),
            7 => Some(Self::Sps860),
            _ => None,
        }
    }
}
