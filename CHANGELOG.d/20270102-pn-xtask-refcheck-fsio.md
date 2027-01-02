**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

- Route `pn-xtask` `refcheck::check` `Cargo.toml` reads and crate manifest checks through `crate::fsio::read_regular_utf8_capped` and `crate::fsio::open_regular_nofollow`.
- Add `refcheck_rejects_symlinked_cargo_toml` regression test to verify symlinked `Cargo.toml` rejection.
