//! Frame encoder and streaming decoder.

use crate::domain::command::Command;
use crate::domain::crc::crc16;
use crate::domain::frame::{Frame, FrameKind, MAX_FRAME, MAX_PAYLOAD, REQUEST_SYNC, RESPONSE_SYNC};

/// Encoding errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    /// Payload exceeds `MAX_PAYLOAD`.
    PayloadTooLong,
    /// Output buffer too small.
    BufferTooSmall,
}

/// Decoding errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// CRC mismatch.
    BadCrc,
    /// Unknown command byte.
    UnknownCommand,
    /// Payload length exceeds `MAX_PAYLOAD`.
    PayloadTooLong,
}

/// Port interface for SP1 frame encoding.
pub trait FrameEncoder {
    /// Encode request frame into `buf`, returning encoded size.
    ///
    /// # Errors
    ///
    /// Returns [`EncodeError`] when payload is too long or `buf` is too small.
    fn encode_request(
        cmd: Command,
        payload: &[u8],
        buf: &mut [u8],
    ) -> Result<usize, EncodeError>;

    /// Encode response frame into `buf`, returning encoded size.
    ///
    /// # Errors
    ///
    /// Returns [`EncodeError`] when payload is too long or `buf` is too small.
    fn encode_response(
        cmd: Command,
        payload: &[u8],
        buf: &mut [u8],
    ) -> Result<usize, EncodeError>;

    /// Encode error response frame into `buf`, returning encoded size.
    ///
    /// # Errors
    ///
    /// Returns [`EncodeError`] when payload is too long or `buf` is too small.
    fn encode_error(
        cmd: Command,
        payload: &[u8],
        buf: &mut [u8],
    ) -> Result<usize, EncodeError>;
}

/// Port interface for SP1 streaming frame decoding.
pub trait FrameDecoder {
    /// Reset decoder state.
    fn reset(&mut self);

    /// Feed one byte into decoder state machine.
    fn feed(&mut self, byte: u8) -> Option<Result<Frame, DecodeError>>;
}

/// Stateless frame encoder.
pub struct Encoder;

impl FrameEncoder for Encoder {
    fn encode_request(
        cmd: Command,
        payload: &[u8],
        buf: &mut [u8],
    ) -> Result<usize, EncodeError> {
        Self::encode_request(cmd, payload, buf)
    }

    fn encode_response(
        cmd: Command,
        payload: &[u8],
        buf: &mut [u8],
    ) -> Result<usize, EncodeError> {
        Self::encode_response(cmd, payload, buf)
    }

    fn encode_error(
        cmd: Command,
        payload: &[u8],
        buf: &mut [u8],
    ) -> Result<usize, EncodeError> {
        Self::encode_error(cmd, payload, buf)
    }
}

impl Encoder {
    /// Encode a request frame.
    ///
    /// # Errors
    ///
    /// Returns [`EncodeError::PayloadTooLong`] if payload exceeds `MAX_PAYLOAD`,
    /// or [`EncodeError::BufferTooSmall`] if `buf` is too short.
    pub fn encode_request(
        cmd: Command,
        payload: &[u8],
        buf: &mut [u8],
    ) -> Result<usize, EncodeError> {
        Self::encode(REQUEST_SYNC, cmd, payload, buf)
    }

    /// Encode a response frame.
    ///
    /// # Errors
    ///
    /// Returns [`EncodeError::PayloadTooLong`] if payload exceeds `MAX_PAYLOAD`,
    /// or [`EncodeError::BufferTooSmall`] if `buf` is too short.
    pub fn encode_response(
        cmd: Command,
        payload: &[u8],
        buf: &mut [u8],
    ) -> Result<usize, EncodeError> {
        Self::encode(RESPONSE_SYNC, cmd, payload, buf)
    }

    /// Encode an error response (sets `ERROR_BIT` on cmd byte).
    ///
    /// # Errors
    ///
    /// Returns [`EncodeError::PayloadTooLong`] if payload exceeds `MAX_PAYLOAD`,
    /// or [`EncodeError::BufferTooSmall`] if `buf` is too short.
    pub fn encode_error(
        cmd: Command,
        payload: &[u8],
        buf: &mut [u8],
    ) -> Result<usize, EncodeError> {
        let cmd_byte = (cmd as u8) | crate::domain::command::ERROR_BIT;
        Self::encode_raw(RESPONSE_SYNC, cmd_byte, payload, buf)
    }

    fn encode(
        sync: u8,
        cmd: Command,
        payload: &[u8],
        buf: &mut [u8],
    ) -> Result<usize, EncodeError> {
        Self::encode_raw(sync, cmd as u8, payload, buf)
    }

    fn encode_raw(
        sync: u8,
        cmd_byte: u8,
        payload: &[u8],
        buf: &mut [u8],
    ) -> Result<usize, EncodeError> {
        if payload.len() > MAX_PAYLOAD {
            return Err(EncodeError::PayloadTooLong);
        }
        let frame_len = 1 + 1 + 1 + payload.len() + 2;
        if buf.len() < frame_len {
            return Err(EncodeError::BufferTooSmall);
        }

        buf[0] = sync;
        buf[1] = cmd_byte;
        // Safety: payload.len() <= MAX_PAYLOAD (252) which fits in u8.
        #[allow(clippy::cast_possible_truncation)]
        let len_byte = payload.len() as u8;
        buf[2] = len_byte;
        buf[3..3 + payload.len()].copy_from_slice(payload);

        // CRC over CMD + LEN + PAYLOAD
        let crc = crc16(&buf[1..3 + payload.len()]);
        let crc_offset = 3 + payload.len();
        buf[crc_offset] = (crc & 0xFF) as u8;
        buf[crc_offset + 1] = (crc >> 8) as u8;

        Ok(frame_len)
    }
}

/// Streaming frame decoder state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DecoderState {
    /// Waiting for sync byte.
    Idle,
    /// Got sync, reading CMD.
    Cmd,
    /// Got CMD, reading LEN.
    Len,
    /// Reading payload bytes.
    Payload,
    /// Reading CRC low byte.
    CrcLo,
    /// Reading CRC high byte.
    CrcHi,
}

/// Streaming byte-at-a-time frame decoder.
///
/// Feed bytes via [`Decoder::feed`]. Returns `Some(Ok(Frame))` when a
/// complete valid frame is decoded, or `Some(Err(_))` on decode error.
pub struct Decoder {
    state: DecoderState,
    sync: u8,
    cmd_byte: u8,
    len: u8,
    buf: [u8; MAX_FRAME],
    pos: usize,
    crc_lo: u8,
}

impl FrameDecoder for Decoder {
    fn reset(&mut self) {
        Self::reset(self);
    }

    fn feed(&mut self, byte: u8) -> Option<Result<Frame, DecodeError>> {
        Self::feed(self, byte)
    }
}

impl Decoder {
    /// Create a new decoder.
    #[must_use]
    pub fn new() -> Self {
        Self {
            state: DecoderState::Idle,
            sync: 0,
            cmd_byte: 0,
            len: 0,
            buf: [0u8; MAX_FRAME],
            pos: 0,
            crc_lo: 0,
        }
    }

    /// Reset decoder to idle state.
    pub fn reset(&mut self) {
        self.state = DecoderState::Idle;
        self.pos = 0;
    }

    /// Feed one byte. Returns `Some` when a frame is complete (ok or error).
    pub fn feed(&mut self, byte: u8) -> Option<Result<Frame, DecodeError>> {
        match self.state {
            DecoderState::Idle => {
                if byte == REQUEST_SYNC || byte == RESPONSE_SYNC {
                    self.sync = byte;
                    self.state = DecoderState::Cmd;
                }
                None
            }
            DecoderState::Cmd => {
                self.cmd_byte = byte;
                self.buf[0] = byte; // CRC starts from CMD
                self.state = DecoderState::Len;
                None
            }
            DecoderState::Len => {
                self.len = byte;
                self.buf[1] = byte;
                self.pos = 0;
                if usize::from(byte) > MAX_PAYLOAD {
                    self.state = DecoderState::Idle;
                    return Some(Err(DecodeError::PayloadTooLong));
                }
                if self.len == 0 {
                    self.state = DecoderState::CrcLo;
                } else {
                    self.state = DecoderState::Payload;
                }
                None
            }
            DecoderState::Payload => {
                self.buf[2 + self.pos] = byte;
                self.pos += 1;
                if self.pos >= usize::from(self.len) {
                    self.state = DecoderState::CrcLo;
                }
                None
            }
            DecoderState::CrcLo => {
                self.crc_lo = byte;
                self.state = DecoderState::CrcHi;
                None
            }
            DecoderState::CrcHi => {
                let crc_received = u16::from(self.crc_lo) | (u16::from(byte) << 8);
                let data_len = 2 + usize::from(self.len); // CMD + LEN + PAYLOAD
                let crc_computed = crc16(&self.buf[..data_len]);

                self.state = DecoderState::Idle;

                if crc_received != crc_computed {
                    return Some(Err(DecodeError::BadCrc));
                }

                let kind = if self.sync == REQUEST_SYNC {
                    FrameKind::Request
                } else {
                    FrameKind::Response
                };

                // Try raw command byte first, then strip ERROR_BIT for error responses
                let command = if let Some(cmd) = Command::from_u8(self.cmd_byte) {
                    cmd
                } else if kind == FrameKind::Response {
                    let stripped = self.cmd_byte & !crate::domain::command::ERROR_BIT;
                    let Some(cmd) = Command::from_u8(stripped) else {
                        return Some(Err(DecodeError::UnknownCommand));
                    };
                    cmd
                } else {
                    return Some(Err(DecodeError::UnknownCommand));
                };

                let mut frame = Frame::new(kind, command);
                let payload_data = &self.buf[2..2 + usize::from(self.len)];
                frame.set_payload(payload_data);

                Some(Ok(frame))
            }
        }
    }
}

impl Default for Decoder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use alloc::vec;
    use alloc::vec::Vec;

    #[test]
    fn encode_decode_ping_request() {
        let mut buf = [0u8; MAX_FRAME];
        let n = Encoder::encode_request(Command::Ping, &[], &mut buf).unwrap();
        assert_eq!(n, 5); // sync + cmd + len + crc_lo + crc_hi

        let mut decoder = Decoder::new();
        let mut result = None;
        for &byte in &buf[..n] {
            if let Some(r) = decoder.feed(byte) {
                result = Some(r);
            }
        }

        let frame = result.expect("should produce a frame").expect("should be Ok");
        assert_eq!(frame.kind, FrameKind::Request);
        assert_eq!(frame.command, Command::Ping);
        assert_eq!(frame.payload_len, 0);
    }

    #[test]
    fn encode_decode_relay_set() {
        let mut buf = [0u8; MAX_FRAME];
        let payload = [3u8, 1u8]; // channel 3, state ON
        let n = Encoder::encode_request(Command::RelaySet, &payload, &mut buf).unwrap();

        let mut decoder = Decoder::new();
        let mut result = None;
        for &byte in &buf[..n] {
            if let Some(r) = decoder.feed(byte) {
                result = Some(r);
            }
        }

        let frame = result.expect("frame").expect("ok");
        assert_eq!(frame.command, Command::RelaySet);
        assert_eq!(frame.payload(), &[3, 1]);
    }

    #[test]
    fn encode_decode_response() {
        let mut buf = [0u8; MAX_FRAME];
        let n = Encoder::encode_response(Command::Ping, &[0x00], &mut buf).unwrap();

        let mut decoder = Decoder::new();
        let mut result = None;
        for &byte in &buf[..n] {
            if let Some(r) = decoder.feed(byte) {
                result = Some(r);
            }
        }

        let frame = result.expect("frame").expect("ok");
        assert_eq!(frame.kind, FrameKind::Response);
        assert_eq!(frame.command, Command::Ping);
        assert_eq!(frame.payload(), &[0x00]);
    }

    #[test]
    fn bad_crc_detected() {
        let mut buf = [0u8; MAX_FRAME];
        let n = Encoder::encode_request(Command::Ping, &[], &mut buf).unwrap();

        // Corrupt a CRC byte
        buf[n - 1] ^= 0xFF;

        let mut decoder = Decoder::new();
        let mut result = None;
        for &byte in &buf[..n] {
            if let Some(r) = decoder.feed(byte) {
                result = Some(r);
            }
        }

        assert_eq!(result.expect("frame").unwrap_err(), DecodeError::BadCrc);
    }

    #[test]
    fn garbage_before_sync_is_skipped() {
        let mut buf = [0u8; MAX_FRAME];
        let n = Encoder::encode_request(Command::Status, &[], &mut buf).unwrap();

        // Prepend garbage
        let mut stream = vec![0x00, 0xFF, 0x42, 0x13];
        stream.extend_from_slice(&buf[..n]);

        let mut decoder = Decoder::new();
        let mut result = None;
        for &byte in &stream {
            if let Some(r) = decoder.feed(byte) {
                result = Some(r);
            }
        }

        let frame = result.expect("frame").expect("ok");
        assert_eq!(frame.command, Command::Status);
    }

    #[test]
    fn payload_too_long_rejected() {
        assert!(matches!(
            Encoder::encode_request(Command::Ping, &[0u8; 253], &mut [0u8; MAX_FRAME]),
            Err(EncodeError::PayloadTooLong)
        ));
    }

    #[test]
    fn buffer_too_small_rejected() {
        assert!(matches!(
            Encoder::encode_request(Command::Ping, &[], &mut [0u8; 3]),
            Err(EncodeError::BufferTooSmall)
        ));
    }

    #[test]
    fn multiple_frames_sequential() {
        let mut buf = [0u8; MAX_FRAME];
        let mut stream = Vec::new();

        let n = Encoder::encode_request(Command::Ping, &[], &mut buf).unwrap();
        stream.extend_from_slice(&buf[..n]);

        let n = Encoder::encode_request(Command::Status, &[], &mut buf).unwrap();
        stream.extend_from_slice(&buf[..n]);

        let mut decoder = Decoder::new();
        let mut frames = Vec::new();
        for &byte in &stream {
            if let Some(Ok(frame)) = decoder.feed(byte) {
                frames.push(frame);
            }
        }

        assert_eq!(frames.len(), 2);
        assert_eq!(frames[0].command, Command::Ping);
        assert_eq!(frames[1].command, Command::Status);
    }
}
