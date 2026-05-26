//! Error codes returned by the device.

/// SP1 error codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ErrorCode {
    Overload = 0x01,
    AdcTimeout = 0x02,
    AdcNotFound = 0x03,
    Crc = 0x04,
    InvalidCmd = 0x05,
    InvalidChannel = 0x06,
    FwSize = 0x07,
    FwCrc = 0x08,
    Internal = 0xFF,
}

impl ErrorCode {
    /// Parse an error code byte. Returns `None` for unknown codes.
    #[must_use]
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0x01 => Some(Self::Overload),
            0x02 => Some(Self::AdcTimeout),
            0x03 => Some(Self::AdcNotFound),
            0x04 => Some(Self::Crc),
            0x05 => Some(Self::InvalidCmd),
            0x06 => Some(Self::InvalidChannel),
            0x07 => Some(Self::FwSize),
            0x08 => Some(Self::FwCrc),
            0xFF => Some(Self::Internal),
            _ => None,
        }
    }
}
