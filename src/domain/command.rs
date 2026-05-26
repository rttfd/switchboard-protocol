//! SP1 command definitions.

/// SP1 command identifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Command {
    Ping = 0x01,
    Status = 0x02,
    RelaySet = 0x10,
    RelayGet = 0x11,
    RelayAll = 0x12,
    RelayPulse = 0x13,
    AdcRead = 0x20,
    AdcReadAll = 0x21,
    AdcConfig = 0x22,
    FwVersion = 0x30,
    FwUpdate = 0x31,
    FwCommit = 0x32,
    Error = 0xF0,
}

impl Command {
    /// Parse a command byte. Returns `None` for unknown commands.
    #[must_use]
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0x01 => Some(Self::Ping),
            0x02 => Some(Self::Status),
            0x10 => Some(Self::RelaySet),
            0x11 => Some(Self::RelayGet),
            0x12 => Some(Self::RelayAll),
            0x13 => Some(Self::RelayPulse),
            0x20 => Some(Self::AdcRead),
            0x21 => Some(Self::AdcReadAll),
            0x22 => Some(Self::AdcConfig),
            0x30 => Some(Self::FwVersion),
            0x31 => Some(Self::FwUpdate),
            0x32 => Some(Self::FwCommit),
            0xF0 => Some(Self::Error),
            _ => None,
        }
    }
}

/// Bit set on response CMD byte to signal an error.
pub const ERROR_BIT: u8 = 0x80;
