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

pub mod domain;
pub mod ports;

pub use domain::channel::{AdcChannel, RelayChannel};
pub use domain::command::Command;
pub use domain::error::ErrorCode;
pub use domain::frame::{Frame, FrameKind, MAX_FRAME, MAX_PAYLOAD, REQUEST_SYNC, RESPONSE_SYNC};
pub use domain::gain::AdcGain;
pub use domain::rate::AdcRate;
pub use domain::status::DeviceStatus;
pub use ports::codec::{DecodeError, Decoder, EncodeError, Encoder};
