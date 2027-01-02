//! Offscreen safety and pixel-invariance contract tests for `pn-gpu-sys`.

use pn_core::graphics::GpuMemoryKind;
use pn_gpu_sys::{CpuReferenceGpuLeaf, GpuLeafError, GpuRenderLeaf, MAX_REFERENCE_EXTENT, Rgba8};
use pn_render::optical::{OffscreenPool, RenderGraphPlan};

#[test]
fn sealed_safety_forces_opaque_canvas_and_blocks_user_shader_alpha() {
    let mut leaf = CpuReferenceGpuLeaf::new(GpuMemoryKind::Unified, 32 * 1024 * 1024 * 1024, true);
    let plan = RenderGraphPlan::build(true, 120, true, true);
    let out = leaf
        .submit_frame(
            &plan,
            8,
            4,
            Rgba8 {
                r: 20,
                g: 30,
                b: 40,
                a: 120,
            },
            180,
        )
        .unwrap_or_else(|e| panic!("sealed submit failed: {e}"));
    assert!(out.opaque_enforced);
    assert!(out.cleared_to_canvas);
    assert_eq!(out.passes_executed, 5);
    assert_eq!(out.rgba8.len(), 8 * 4 * 4);
    for px in out.rgba8.as_chunks::<4>().0 {
        assert_eq!(*px, [20, 30, 40, 255]);
    }
}

#[test]
fn translucent_plan_preserves_requested_alpha_and_is_deterministic() {
    let mut a = CpuReferenceGpuLeaf::new(GpuMemoryKind::Discrete, 8 * 1024 * 1024 * 1024, false);
    let mut b = CpuReferenceGpuLeaf::new(GpuMemoryKind::Discrete, 8 * 1024 * 1024 * 1024, false);
    let plan = RenderGraphPlan::build(false, 60, false, true);
    let frame_a = a
        .submit_frame(&plan, 4, 4, Rgba8::opaque(18, 22, 30), 204)
        .unwrap_or_else(|e| panic!("frame a failed: {e}"));
    let frame_b = b
        .submit_frame(&plan, 4, 4, Rgba8::opaque(18, 22, 30), 204)
        .unwrap_or_else(|e| panic!("frame b failed: {e}"));
    assert_eq!(frame_a, frame_b);
    assert!(!frame_a.opaque_enforced);
    assert!(frame_a.cleared_to_canvas);
    for px in frame_a.rgba8.as_chunks::<4>().0 {
        assert_eq!(*px, [18, 22, 30, 204]);
    }
    assert_eq!(a.frames_submitted(), 1);
    assert!(!a.capabilities().display_supports_edr);
    assert!(a.capabilities().is_reference_backend);
}

#[test]
fn bounds_shutdown_and_deferred_reclaim_fail_closed() {
    let mut leaf = CpuReferenceGpuLeaf::new(GpuMemoryKind::Unknown, 0, false);
    let plan = RenderGraphPlan::build(false, 60, false, false);
    assert_eq!(
        leaf.submit_frame(&plan, 0, 4, Rgba8::opaque(0, 0, 0), 255),
        Err(GpuLeafError::InvalidExtent {
            width: 0,
            height: 4
        })
    );
    assert_eq!(
        leaf.submit_frame(
            &plan,
            MAX_REFERENCE_EXTENT + 1,
            1,
            Rgba8::opaque(0, 0, 0),
            255
        ),
        Err(GpuLeafError::InvalidExtent {
            width: MAX_REFERENCE_EXTENT + 1,
            height: 1
        })
    );

    let mut pool = OffscreenPool::new();
    let h1 = pool
        .allocate(4096)
        .unwrap_or_else(|e| panic!("alloc h1: {e}"));
    let h2 = pool
        .allocate(8192)
        .unwrap_or_else(|e| panic!("alloc h2: {e}"));
    assert!(pool.set_fence_pending(h1.id, true).is_ok());
    assert!(pool.set_fence_pending(h2.id, true).is_ok());
    assert_eq!(leaf.drain_deferred_reclaims(&mut pool, &[h1.id]), 4096);
    assert_eq!(pool.allocated_bytes(), 8192);
    assert_eq!(pool.clear_for_hdr_transition(), 0);
    assert_eq!(pool.allocated_bytes(), 8192);
    assert!(pool.set_fence_pending(h2.id, false).is_ok());
    assert_eq!(pool.clear_for_hdr_transition(), 8192);
    assert_eq!(pool.allocated_bytes(), 0);
    assert!(pool.clear_on_next_acquire());

    leaf.shutdown();
    leaf.shutdown();
    assert!(leaf.is_shut_down());
    assert_eq!(
        leaf.submit_frame(&plan, 2, 2, Rgba8::opaque(0, 0, 0), 255),
        Err(GpuLeafError::ShutDown)
    );
}
