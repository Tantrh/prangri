# ADR-0022: Isolated `pn-gpu-sys` Leaf and CPU Reference Backend

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Proposed
* **Date:** 2027-01-02
* **Standard:** ASD-STE100 Issue 9
* **Scope:** `crates/pn-gpu-sys`, `GpuRenderLeaf`, `CpuReferenceGpuLeaf`, `offscreen_safety`
* **References:** `adr/0018-graphics.md`, `design/graphics.md`

## Context

Prangri keeps core crates free of GPU driver dependencies.
`pn-core` and `pn-render` define policy, contracts, and frame plans in pure Rust.
Future native backends (`Metal`, `Vulkan`, `Direct3D 12`) need one seam.
That seam must preserve `forbid(unsafe_code)` outside OS leaf crates.
It must also prove pixel invariance before any driver code lands.

## Decision

Create a standalone excluded crate at `crates/pn-gpu-sys`.
Mark `crates/pn-gpu-sys` with `#![forbid(unsafe_code)]` for the CPU reference phase.
Do not add `pn-gpu-sys` to the root workspace `members`.
Register `crates/pn-gpu-sys/Cargo.toml` in `exclude`, `STANDALONE_MANIFESTS`, and `NOT_COVERED`.

Define the `GpuRenderLeaf` trait with four deterministic operations:

1. `capabilities` returns memory topology and EDR capability metadata.
2. `submit_frame` executes one `RenderGraphPlan` into a bounded RGBA8 buffer.
3. `drain_deferred_reclaims` releases completed handles from `OffscreenPool`.
4. `shutdown` releases leaf resources idempotently.

Ship `CpuReferenceGpuLeaf` as the reference backend with zero external dependencies.
Fill flat RGBA8 clear buffers and force `alpha == 255` under `SealedSafety`.
Validate surface invariants through `tests/offscreen_safety.rs` before hardware bindings land.

## Consequences

* Core crates stay pure Rust with zero GPU SDK linkage.
* Future hardware backends must match `CpuReferenceGpuLeaf` pixel invariants.
* `pn-gpu-sys` tests run in `pre-push` and stay in `NOT_COVERED` during the initial CPU reference phase.
* To allow audited FFI in `pn-gpu-sys`, author a new ADR amendment and complete a license review.

## Alternatives Considered

* **Direct `wgpu` dependency in `pn-render`:** Rejected because it increases compile time and couples policy to driver state.
* **No reference backend:** Rejected because future hardware backends lose an automated `SealedSafety` pixel oracle.
