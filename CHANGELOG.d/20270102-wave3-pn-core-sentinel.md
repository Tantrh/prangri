**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

- Graduated `graphics-boot-sentinel.v1` state machine, strict ASCII/UTF-8 codec, and `25`-range Unicode screening from `crates/pn-core/src/sentinel.rs` into pure `@no_trap` Shulni module `wave3/pn_core/src/sentinel.sn` (`SentinelStatePod_t` `16 B`, `SentinelParseOut_t` `16 B`, `SentinelSerializeOut_t` `264 B`, `core_sentinel_verify`), passing `sn-verify --strict-no-trap` (`137/137` functions, `389/389` obligations, `44,112 B` raw / `19,817 B` gzip Wasm).
- Updated `wave3/pn_core/abi/pn_core.h`, `.srx/abi-golden.yaml`, `pn_core_harness.c`, `pn_core_cpp23_smoke.cpp`, CI `fmt --check` steps, `specs/abi.md`, and `plan/tasks/t-pn05-migrate-layout-core.md`.
- Added safe `pn-ffi` bindings in `crates/pn-ffi/src/wave3/core_sentinel.rs`, layout parity checks, `pn-wave3-soak` coverage (`285,000` `core_ops`, `0` mismatches, `p99_us=487`), and exhaustive dual-run parity tests (`32/32` passed) covering all Unicode scalars, state transitions, error variants, and invalid UTF-8 while keeping `VERSION` at `0.0.1`.
