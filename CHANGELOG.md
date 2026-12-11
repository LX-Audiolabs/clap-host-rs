# Changelog

All notable changes are recorded here. Both crates use the workspace version.
Versions follow Semantic Versioning; while below 1.0, incompatible public API
changes require a minor bump. Additive changes and fixes may use a patch bump.
Historical entries were reconstructed from Git tags and commits.

## [Unreleased]

Target version: **0.3.0**, prepared in the workspace but not tagged or released.

### Added

- Application `--version` / `-V` and `--help` / `-h` queries.
- Release configuration, contributor guidance and a MIDI event fuzz target.
- Interactive plugin picker for bare invocation and `--pick`.
- Timed block processing with transport, event offsets and plugin note/MIDI output.
- Backend-aware audio device selection and session probe snapshots.
- Scoped audio-thread tracking and MIDI event source flags.
- Forgejo pull request checks, including workspace tests.

### Changed

- CLAP bindings from `clap-sys 0.5` (1.2.2) to `0.6` (1.2.10).
- Update `serde_json` to 1.0.157 to address audit advisories.
- Breaking: `StreamSettings` has a public `backend` field; callers constructing
  it with a struct literal must supply that field.
- Slint to 1.19.1, rfd to 0.18 and minimum Rust version to 1.95.
- Remove unused workspace pedantic lint settings; standard Clippy remains the
  enforced CI gate. The crates did not previously inherit these settings.

### Fixed

- Reject incompatible pre-stable CLAP entry and plugin descriptor versions.
- Wait for timer callback delivery with a bounded deadline in the timer test,
  instead of assuming the background thread runs within a fixed 60 ms sleep.

## [0.2.2] - 2026-09-10

### Added

- CLAP thread-pool host extension with worker fan-out and callback tests.

## [0.2.1] - 2026-09-10

### Added

- Unix POSIX file descriptor support with main-thread event delivery.

### Fixed

- Reject empty file descriptor interests and wake the poll thread on registration.

## [0.2.0] - 2026-09-10

Initial tagged baseline: standalone CLI and Slint GUI, plugin loading, audio and
MIDI, parameters, state, presets, remote controls and Windows editor embedding.

[Unreleased]: https://github.com/lxndrbe/clap-host-rs/compare/v0.2.2...HEAD
[0.2.2]: https://github.com/lxndrbe/clap-host-rs/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/lxndrbe/clap-host-rs/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/lxndrbe/clap-host-rs/tree/v0.2.0
