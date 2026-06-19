//! SP1 frame structure.

use crate::command::Command;

/// Request sync byte.
pub const REQUEST_SYNC: u8 = 0xAA;

/// Response sync byte.
pub const RESPONSE_SYNC: u8 = 0xBB;

/// Maximum payload length (1 byte length field, minus header overhead).
pub const MAX_PAYLOAD: usize = 252;

/// Maximum frame size: sync(1) + cmd(1) + len(1) + payload(252) + crc(2) = 257.
pub const MAX_FRAME: usize = 257;

/// Whether a frame is a request or response.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameKind {
    Request,
    Response,
}

/// A decoded SP1 frame.
#[derive(Debug, Clone)]
pub struct Frame {
    pub kind: FrameKind,
    pub command: Command,
    pub payload_len: u8,
    pub payload: [u8; MAX_PAYLOAD],
    error: bool,
}

impl Frame {
    /// Create a new empty frame.
    #[must_use]
    pub fn new(kind: FrameKind, command: Command) -> Self {
        Self {
            kind,
            command,
            payload_len: 0,
            payload: [0u8; MAX_PAYLOAD],
            error: false,
        }
    }

    pub(crate) fn set_error(&mut self, error: bool) {
        self.error = error;
    }

    /// Get the payload as a slice.
    #[must_use]
    pub fn payload(&self) -> &[u8] {
        &self.payload[..usize::from(self.payload_len)]
    }

    /// Set payload from a slice. Returns false if too long.
    pub fn set_payload(&mut self, data: &[u8]) -> bool {
        if data.len() > MAX_PAYLOAD {
            return false;
        }
        self.payload[..data.len()].copy_from_slice(data);
        // Safety: data.len() <= MAX_PAYLOAD (252) which fits in u8.
        #[allow(clippy::cast_possible_truncation)]
        let len = data.len() as u8;
        self.payload_len = len;
        true
    }

    /// True if this is an error response (bit 7 set on CMD).
    #[must_use]
    pub fn is_error(&self) -> bool {
        self.kind == FrameKind::Response && self.error
    }
}
