//! Property-based round-trip tests for the SP1 codec.

use proptest::prelude::*;
use switchboard_protocol::*;

/// Generate an arbitrary `Command` variant.
fn arb_command() -> impl Strategy<Value = Command> {
    prop_oneof![
        Just(Command::Ping),
        Just(Command::Status),
        Just(Command::RelaySet),
        Just(Command::RelayGet),
        Just(Command::RelayAll),
        Just(Command::RelayPulse),
        Just(Command::AdcRead),
        Just(Command::AdcReadAll),
        Just(Command::AdcConfig),
        Just(Command::FwVersion),
        Just(Command::FwUpdate),
        Just(Command::FwCommit),
        Just(Command::Error),
    ]
}

/// Generate an arbitrary payload (`0..=MAX_PAYLOAD` bytes).
fn arb_payload() -> impl Strategy<Value = Vec<u8>> {
    prop::collection::vec(any::<u8>(), 0..=MAX_PAYLOAD)
}

proptest! {
    /// Any (command, payload) pair should survive encode -> decode round-trip
    /// for request frames.
    #[test]
    fn request_roundtrip(cmd in arb_command(), payload in arb_payload()) {
        let mut buf = [0u8; 257];
        let n = match Encoder::encode_request(cmd, &payload, &mut buf) {
            Ok(n) => n,
            Err(e) => {
                prop_assert!(false, "encode_request failed unexpectedly: {e:?}");
                return Ok(());
            }
        };

        let mut decoder = Decoder::new();
        let mut result = None;
        for &byte in &buf[..n] {
            if let Some(r) = decoder.feed(byte) {
                result = Some(r);
            }
        }

        let Some(result) = result else {
            prop_assert!(false, "decoder did not produce a frame");
            return Ok(());
        };
        let frame = match result {
            Ok(frame) => frame,
            Err(e) => {
                prop_assert!(false, "decode failed unexpectedly: {e:?}");
                return Ok(());
            }
        };
        prop_assert_eq!(frame.kind, FrameKind::Request);
        prop_assert_eq!(frame.command, cmd);
        prop_assert_eq!(frame.payload(), payload.as_slice());
    }

    /// Any (command, payload) pair should survive encode -> decode round-trip
    /// for response frames.
    #[test]
    fn response_roundtrip(cmd in arb_command(), payload in arb_payload()) {
        let mut buf = [0u8; 257];
        let n = match Encoder::encode_response(cmd, &payload, &mut buf) {
            Ok(n) => n,
            Err(e) => {
                prop_assert!(false, "encode_response failed unexpectedly: {e:?}");
                return Ok(());
            }
        };

        let mut decoder = Decoder::new();
        let mut result = None;
        for &byte in &buf[..n] {
            if let Some(r) = decoder.feed(byte) {
                result = Some(r);
            }
        }

        let Some(result) = result else {
            prop_assert!(false, "decoder did not produce a frame");
            return Ok(());
        };
        let frame = match result {
            Ok(frame) => frame,
            Err(e) => {
                prop_assert!(false, "decode failed unexpectedly: {e:?}");
                return Ok(());
            }
        };
        prop_assert_eq!(frame.kind, FrameKind::Response);
        prop_assert_eq!(frame.command, cmd);
        prop_assert_eq!(frame.payload(), payload.as_slice());
    }

    /// Garbage bytes before a valid frame should be ignored by the decoder.
    #[test]
    fn garbage_prefix_ignored(
        garbage in prop::collection::vec(
            any::<u8>().prop_filter("not sync", |b| *b != 0xAA && *b != 0xBB),
            0..64
        ),
        cmd in arb_command(),
        payload in arb_payload(),
    ) {
        let mut buf = [0u8; 257];
        let n = match Encoder::encode_request(cmd, &payload, &mut buf) {
            Ok(n) => n,
            Err(e) => {
                prop_assert!(false, "encode_request failed unexpectedly: {e:?}");
                return Ok(());
            }
        };

        let mut stream = garbage;
        stream.extend_from_slice(&buf[..n]);

        let mut decoder = Decoder::new();
        let mut result = None;
        for &byte in &stream {
            if let Some(r) = decoder.feed(byte) {
                result = Some(r);
            }
        }

        let Some(result) = result else {
            prop_assert!(false, "decoder did not produce a frame");
            return Ok(());
        };
        let frame = match result {
            Ok(frame) => frame,
            Err(e) => {
                prop_assert!(false, "decode failed unexpectedly: {e:?}");
                return Ok(());
            }
        };
        prop_assert_eq!(frame.command, cmd);
        prop_assert_eq!(frame.payload(), payload.as_slice());
    }

    /// Flipping any single bit in the CRC should cause a BadCrc error.
    #[test]
    fn single_bit_crc_corruption(
        cmd in arb_command(),
        payload in arb_payload(),
        bit in 0u8..16,
    ) {
        let mut buf = [0u8; 257];
        let n = match Encoder::encode_request(cmd, &payload, &mut buf) {
            Ok(n) => n,
            Err(e) => {
                prop_assert!(false, "encode_request failed unexpectedly: {e:?}");
                return Ok(());
            }
        };

        // Corrupt one bit in the 2-byte CRC
        let crc_offset = n - 2 + usize::from(bit / 8);
        buf[crc_offset] ^= 1 << (bit % 8);

        let mut decoder = Decoder::new();
        let mut result = None;
        for &byte in &buf[..n] {
            if let Some(r) = decoder.feed(byte) {
                result = Some(r);
            }
        }

        let Some(result) = result else {
            prop_assert!(false, "decoder did not produce a result");
            return Ok(());
        };
        let err = match result {
            Ok(frame) => {
                prop_assert!(false, "expected CRC error, got frame: {frame:?}");
                return Ok(());
            }
            Err(err) => err,
        };
        prop_assert_eq!(err, DecodeError::BadCrc);
    }

    /// Multiple frames back-to-back should all decode correctly.
    #[test]
    fn sequential_frames(
        cmds in prop::collection::vec(arb_command(), 2..8),
    ) {
        let mut stream = Vec::new();
        let mut buf = [0u8; 257];

        for &cmd in &cmds {
            let n = match Encoder::encode_request(cmd, &[], &mut buf) {
                Ok(n) => n,
                Err(e) => {
                    prop_assert!(false, "encode_request failed unexpectedly: {e:?}");
                    return Ok(());
                }
            };
            stream.extend_from_slice(&buf[..n]);
        }

        let mut decoder = Decoder::new();
        let mut decoded = Vec::new();
        for &byte in &stream {
            if let Some(Ok(frame)) = decoder.feed(byte) {
                decoded.push(frame.command);
            }
        }

        prop_assert_eq!(decoded.len(), cmds.len());
        for (expected, actual) in cmds.iter().zip(decoded.iter()) {
            prop_assert_eq!(expected, actual);
        }
    }
}
