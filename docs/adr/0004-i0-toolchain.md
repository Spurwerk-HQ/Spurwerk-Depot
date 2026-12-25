# Depot ADR-0004 — Temporary stable compiler for I0

> **Doc type:** Decision record — expired. Last reviewed: 2026-12-25.

- **Status** — Expired on 24 December 2026 with [Rust 1.101.0](https://blog.rust-lang.org/2026/12/24/Rust-1.101.0/).
  Accepted by @greluc on 17 December 2026 for Depot I0 only. See the [toolchain review](../i0-updates.md#local-evidence).
- **Related** — BUILD-01, BUILD-02, BUILD-03, T12 and Spurwerk O-76.

## Context

The [Rust release index](https://blog.rust-lang.org/releases/) listed 1.100.1 as the latest
stable compiler on 17 December 2026. [Rust 1.101](https://releases.rs/docs/1.101.0/) was in
beta. The organisation's minimum is 1.101 for its release build requirements.

## Decision

Use stable 1.100.1 for local development and CI tests in Depot I0. Pin that exact version
in the workspace and the toolchain file. No release builds, packaging for distribution or
publishing under this exception. Spurwerk keeps its own minimum.

## Consequences

The exception expires when 1.101 becomes stable or I0 ends, whichever is earlier. Check
the official release index and Rust distribution channel. At expiry stop using the exception,
update the floor to 1.101 and pin the latest verified stable compiler. Revalidate the lock
file, workspace lints, domain WebAssembly build, native tests and CI before continuing.
If the compiler is newer than the floor, also build with the minimum version.

## Alternatives

Waiting for 1.101 would postpone independent feasibility work. Beta and nightly toolchains
violate the stable-only policy. A permanent reduction would change the release baseline.
