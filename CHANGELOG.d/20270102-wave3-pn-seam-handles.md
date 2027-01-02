**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

- Graduated `crates/pn-kit/src/handles.rs` (`KitHandle`, `HandleTable`) and `crates/pn-kit/src/session/timers.rs` (sorted timer wake scheduler) into pure `@no_trap` Shulni module `wave3/pn_seam/src/handles.sn` (`KitHandlePod_t` `8 B`, `HandleTable64_t` `848 B`, `HandleInsertOut_t` `16 B`, `HandleValueOut_t` `16 B`, `TimerDeadlineOut_t` `16 B`, `TimerDueBatch64_t` `520 B`, `seam_handles_verify`), passing `sn-verify --strict-no-trap` (`47/47` functions, `78/78` obligations).
- Updated `wave3/pn_seam/abi/pn_seam.h`, `.srx/abi-golden.yaml`, `pn_seam_harness.c`, `pn_seam_cpp23_smoke.cpp`, CI `fmt --check` steps, `specs/abi.md`, and `plan/tasks/t-pn05-migrate-layout-core.md`.
- Added `pn-kit` to `crates/pn-ffi/Cargo.toml` `[dev-dependencies]`, safe wrappers in `crates/pn-ffi/src/wave3/seam.rs`, layout checks in `crates/pn-ffi/tests/abi_parity/wave3_seam_layouts.rs`, bit-exact dual-run parity test `pn_seam_handles_and_timers_dual_run_bit_exact`, and zero-allocation `pn-wave3-soak` coverage while keeping `VERSION` at `0.0.1`.
