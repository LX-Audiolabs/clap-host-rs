# Release preparation checks

Checked locally on 2026-12-11, Windows x86_64 MSVC, prepared version 0.3.0.
This is a point-in-time report, not a declaration of cross-platform release readiness.
Raw command output is retained locally under `target/verification-*` (ignored).

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Passed |
| `cargo +nightly fmt --manifest-path fuzz/Cargo.toml -- --check` | Passed |
| `git diff --check` | Passed after removing trailing manifest blank lines |
| `cargo test --workspace --locked` | 53 passed, 1 ignored |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | Passed |
| `cargo semver-checks -p clap-host-core --baseline-rev v0.2.2 --only-explicit-features` | Prepared 0.3.0 satisfies the required breaking-version increment |
| Same SemVer command with `--release-type minor` | 202 checks: 201 passed, 1 breaking change found; 58 skipped |
| `cargo audit` | 0 vulnerability findings; 12 dependency warnings remain |
| `cargo bloat --release -p clap-host-app --bin clap-host-rs --crates -n 12 --locked` | Release build passed; EXE about 15.3 MiB, code section about 9.5 MiB |
| Release binary `--version` | `clap-host-rs 0.3.0 (CLAP 1.2.10)` |
| `cargo +nightly fuzz list` | Discovers `midi_events` |
| `cargo +nightly check --manifest-path fuzz/Cargo.toml --offline` | Fuzz harness type-check passed |
| `cargo +nightly fuzz run midi_events -- -max_total_time=20` | Blocked: missing Windows ASan runtime library |
| Fuzz run with `--sanitizer none` | Blocked: unresolved `__start/__stop___sancov_*` linker symbols |

## SemVer finding

Changes since v0.2.2 added the public `StreamSettings.backend` field. Existing
exhaustive struct literals must be updated. The initially prepared 0.2.3 was
therefore corrected to 0.3.0 using `cargo release version`.

For pre-1.0 versions the tool treats 0.2 to 0.3 as a breaking (major) increment,
and consequently skips compatibility lints in its normal version-aware run.
The explicit minor override was run separately to enumerate the actual break;
its nonzero exit is expected and is not reported as a clean compatibility run.
ASIO was excluded because the local SDK lacks `asiodrivers.h`.

## Dependency findings

The initial audit identified RUSTSEC-2026-0649, RUSTSEC-2026-0650 and
RUSTSEC-2026-0659 in serde_json 1.0.154. Updating the lockfile to 1.0.157 removed
these findings. No advisory ignores were introduced.

Remaining transitive warnings:

- Unmaintained: bincode 2.0.1, chrono 0.4.45, pin-utils 0.1.1, ttf-parser 0.25.1,
  zbus_names 4.3.5, zvariant 5.15.1 and zvariant_derive 5.15.1.
- Yanked: owned_ttf_parser 0.25.1, pin-project-lite 0.2.18, serde 1.0.229,
  serde_core 1.0.229 and serde_derive 1.0.229.

These need upstream dependency review before claiming a warning-free release.
They were not addressed by an unrelated wholesale dependency upgrade.

## Size and runtime limits

The largest code contributors reported by bloat are i_slint_core (about 1.1 MiB),
std (about 845 KiB), the application (about 739 KiB), the Slint winit backend
(about 716 KiB), software renderer (about 690 KiB) and usvg (about 675 KiB).
The tool's attribution is approximate. No size optimization was applied without
measuring its effect on supported GUI functionality.

The ignored integration test requires `EMBER_CLAP_PATH` pointing to a local
Ember plugin. No device/audio/GUI smoke tests, ASIO tests, Linux/macOS builds
or successful instrumented fuzz runs were completed. The timer test initially
failed under concurrent build load; its fixed sleep was replaced by bounded
waiting for delivery and the complete suite then passed.

Registry publishing and automatic pushes remain disabled. No commit, release
tag or hosted release was created by this preparation.
