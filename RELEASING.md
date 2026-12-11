# Repository releases

Release destinations are GitHub and local Forgejo. Both crates keep
`publish = false`; `cargo-release` also disables registry publishing and automatic
pushes. Release artifacts are binaries, not registry packages.

## Version policy

The workspace manifest is the single source of version numbers. Use tags such
as `v0.3.0`, one per workspace release. Before 1.0, breaking public core API changes
require a minor bump; additive changes and fixes can use a patch bump. Run the
API comparison against the last actual tag, including all intervening commits.
The CLAP protocol version is separate from the application version.

The prepared 0.3.0 includes the new public `StreamSettings.backend` field since
v0.2.2. This breaks exhaustive struct literals and requires the minor bump.

## Verification

Run from the repository root with the installed Cargo tools:

```sh
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo semver-checks -p clap-host-core --baseline-rev v0.2.2 --only-explicit-features
cargo audit
cargo build --release -p clap-host-app --locked
cargo bloat --release -p clap-host-app --bin clap-host-rs --crates -n 20 --locked
```

Replace the baseline tag for subsequent releases. SemVer checks compare public
Rust APIs, not runtime behavior or real-time safety. Bloat records executable
size, not CPU performance. Investigate audit findings rather than silently
suppressing them. Transitive unmaintained/yanked warnings need upstream review
even when the audit exits successfully.

ASIO is a separate opt-in check requiring the Steinberg SDK and LLVM/Clang:

```sh
cargo test --workspace --features asio --locked
```

Manually smoke-test plugin loading, MIDI/audio, GUI opening/closing and state
round-trips on every platform for which binaries will be shipped. Windows
verification alone does not establish Linux/macOS readiness.

## Fuzzing

The `fuzz` workspace exercises MIDI-to-CLAP input event conversion. On a
libFuzzer-supported environment with nightly and cargo-fuzz:

```sh
cargo +nightly fuzz list
cargo +nightly fuzz run midi_events -- -max_total_time=60
```

If native Windows instrumentation is unavailable, run this in Linux/WSL with
the required audio development packages installed. Keep corpus and crash
artifacts locally; turn useful regressions into unit tests. This target does
not load third-party plugins or prove the unsafe loader is memory-safe.

## Prepare and publish

1. Update `CHANGELOG.md`, review all changes since the previous tag, and choose
   the next version. The current prepared version is not a published release.
   Rename Unreleased to the version/date at release time and start a fresh
   Unreleased section; keep the compare links aligned with actual tags.
2. Preview the version change with `cargo release version patch --workspace`.
   Apply only the local version change with
   `cargo release version patch --workspace --execute --no-confirm`.
   Skip this step when the manifest already contains the intended version.
3. Run the checks above, date the release entry, and commit reviewed changes.
4. Preview the repository release with `cargo release --workspace`.
   On a clean reviewed commit, `cargo release --workspace --execute` creates
   the configured tag; publishing and automatic pushing remain disabled.
5. Push the reviewed commit and tag explicitly to the intended GitHub and
   Forgejo remotes. Create release entries on both with the same changelog.
6. Attach the platform-specific release binary, LICENSE, changelog and SHA-256
   checksums. Name archives with version, OS and architecture. Build artifacts
   for each platform on an appropriate runner and record the toolchain.

No release or tag is created by ordinary builds, tests or version preparation.
