//! SP1 binary serial protocol for Switchboard.
//!
//! This crate defines the wire format, command types, and frame codec
//! for communication between the Switchboard firmware and host software.
//!
//! `no_std` compatible — used by both firmware (`no_std`) and desktop (`std`).

#![no_std]
#![deny(unsafe_code)]

#[cfg(test)]
extern crate alloc;

#[path = "domain/channel.rs"]
mod channel;
#[path = "ports/codec.rs"]
mod codec;
#[path = "domain/command.rs"]
mod command;
#[path = "domain/crc.rs"]
mod crc;
#[path = "domain/error.rs"]
mod error;
#[path = "domain/frame.rs"]
mod frame;
#[path = "domain/gain.rs"]
mod gain;
#[path = "domain/rate.rs"]
mod rate;
#[path = "domain/status.rs"]
mod status;

pub use channel::{AdcChannel, RelayChannel};
pub use codec::{DecodeError, Decoder, EncodeError, Encoder};
pub use command::Command;
pub use error::ErrorCode;
pub use frame::{Frame, FrameKind, MAX_FRAME, MAX_PAYLOAD, REQUEST_SYNC, RESPONSE_SYNC};
pub use gain::AdcGain;
pub use rate::AdcRate;
pub use status::DeviceStatus;
