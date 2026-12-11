# Contributing

Use Rust 1.95 or newer with rustfmt and Clippy. See the README for platform and
ASIO prerequisites. Both crates inherit the workspace version; do not version
them independently or enable crates.io publication.

Before submitting a change:

```sh
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

Add regression tests for behavior fixes and an entry under Unreleased in
`CHANGELOG.md`. For public core API changes, run the SemVer check described in
[RELEASING.md](RELEASING.md). Keep plugin callbacks on the CLAP-specified thread;
audio callbacks must avoid allocation, blocking locks and I/O. Plugin binaries
are executed in-process and should be trusted.

Include OS, architecture, toolchain, audio backend, plugin version and steps to
reproduce in bug reports. Strip private paths and state files before attaching
logs. See RELEASING.md for audit, size analysis and fuzzing commands.
