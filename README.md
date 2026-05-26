# switchboard-protocol

Shared SP1 wire protocol crate for firmware and desktop.

## What this repo does

- Defines SP1 domain types (commands, frames, error codes).
- Encodes and decodes framed binary messages.
- Validates CRC-16 checksums.
- Provides streaming codec behavior used by adapters.

## Architecture

- `src/domain`: wire-level domain types
- `src/ports`: codec interfaces (encoder/decoder traits)
- `src/adapters`: concrete codec implementations
- `tests`: integration and property tests

This crate is `no_std` friendly and intended to be shared across targets.

## Local development

```bash
cargo check
cargo test
```
