# Changelog

All notable changes to this project will be documented in this file.

The format is based on Keep a Changelog and this project stays on `0.1.x`.

## [Unreleased]

## [0.1.2] - 2026-06-19

### Fixed
- Preserved error response metadata in `Frame` by keeping the command error bit during decoding.
- Added codec tests for normal, error, and unsolicited-error responses.
- Made the control serial adapter return typed device errors instead of treating error payloads as successful responses.

### Changed
- Refactored the public surface to use file-level concerns instead of explicit domain and ports modules.
- Removed the unused codec traits and kept only the concrete encoder/decoder helpers.

## [0.1.1] - 2026-05-29

### Changed
- Removed `Cargo.lock` from the library repo.
- Simplified the crate layout documentation to focus on protocol concerns instead of layered module names.
- Bumped the crate version to `0.1.1`.

## [0.1.0] - 2026-05-28

### Added
- Initial SP1 protocol crate release.

[Unreleased]: https://github.com/rttfd/switchboard-protocol/compare/v0.1.2...HEAD
[0.1.2]: https://github.com/rttfd/switchboard-protocol/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/rttfd/switchboard-protocol/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/rttfd/switchboard-protocol/releases/tag/v0.1.0
