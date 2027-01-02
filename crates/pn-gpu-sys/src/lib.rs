//! Isolated `#![forbid(unsafe_code)]` GPU render leaf seam and CPU reference backend.

#![forbid(unsafe_code)]

use core::fmt;

use pn_core::graphics::GpuMemoryKind;
use pn_render::optical::{OffscreenPool, RenderGraphPlan, RenderPassId};

/// Maximum RGBA8 frame dimensions accepted by [`CpuReferenceGpuLeaf`].
pub const MAX_REFERENCE_EXTENT: u32 = 1_024;

/// Maximum RGBA8 framebuffer bytes (`4 MiB`) allocated per reference submission.
pub const MAX_REFERENCE_FRAME_BYTES: usize = 4 * 1024 * 1024;

/// Static RGBA8 color used to clear targets and fill opaque safety frames.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgba8 {
    /// Red channel (`0..=255`).
    pub r: u8,
    /// Green channel (`0..=255`).
    pub g: u8,
    /// Blue channel (`0..=255`).
    pub b: u8,
    /// Alpha channel (`0..=255`).
    pub a: u8,
}

impl Rgba8 {
    /// Creates an opaque SDR color (`a = 255`).
    #[must_use]
    pub const fn opaque(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }
}

/// Hardware or reference capability report returned by [`GpuRenderLeaf::capabilities`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GpuCapabilities {
    /// Device memory topology.
    pub memory_kind: GpuMemoryKind,
    /// Available unified memory or dedicated VRAM in bytes.
    pub memory_bytes: u64,
    /// True when the attached display supports EDR headroom.
    pub display_supports_edr: bool,
    /// True when executing on the software reference backend.
    pub is_reference_backend: bool,
}

/// Output framebuffer and pass receipt returned by [`GpuRenderLeaf::submit_frame`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GpuFrameOutput {
    /// Frame width in pixels.
    pub width: u32,
    /// Frame height in pixels.
    pub height: u32,
    /// Packed RGBA8 pixel buffer (`width * height * 4` bytes).
    pub rgba8: Vec<u8>,
    /// Number of ordered render passes executed.
    pub passes_executed: u8,
    /// True when the leaf enforced opaque alpha (`255`) across all pixels.
    pub opaque_enforced: bool,
    /// True when the leaf cleared foreign pixels to `clear_color`.
    pub cleared_to_canvas: bool,
}

/// Fail-closed error returned by [`GpuRenderLeaf`] implementations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuLeafError {
    /// Frame width or height is zero or exceeds [`MAX_REFERENCE_EXTENT`].
    InvalidExtent { width: u32, height: u32 },
    /// Computed framebuffer size exceeds [`MAX_REFERENCE_FRAME_BYTES`].
    FrameTooLarge { bytes: usize, max: usize },
    /// Leaf was already shut down.
    ShutDown,
}

impl fmt::Display for GpuLeafError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidExtent { width, height } => {
                write!(f, "invalid frame extent {width}x{height}")
            }
            Self::FrameTooLarge { bytes, max } => {
                write!(f, "frame buffer {bytes} bytes exceeds cap {max}")
            }
            Self::ShutDown => f.write_str("gpu leaf is shut down"),
        }
    }
}

impl core::error::Error for GpuLeafError {}

/// First-party seam isolating GPU frame submission from pure policy crates (`ADR-0022`).
pub trait GpuRenderLeaf {
    /// Reports memory topology and EDR capability metadata.
    fn capabilities(&self) -> GpuCapabilities;

    /// Executes one immutable [`RenderGraphPlan`] into a bounded RGBA8 buffer.
    fn submit_frame(
        &mut self,
        plan: &RenderGraphPlan,
        width: u32,
        height: u32,
        clear_color: Rgba8,
        tint_alpha: u8,
    ) -> Result<GpuFrameOutput, GpuLeafError>;

    /// Releases completed handles from `pool` without touching pending fences.
    fn drain_deferred_reclaims(
        &mut self,
        pool: &mut OffscreenPool,
        completed_fences: &[u64],
    ) -> u64;

    /// Releases leaf state idempotently.
    fn shutdown(&mut self);
}

/// Deterministic zero-dependency CPU reference implementation of [`GpuRenderLeaf`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CpuReferenceGpuLeaf {
    caps: GpuCapabilities,
    shut_down: bool,
    frames_submitted: u64,
}

impl CpuReferenceGpuLeaf {
    /// Creates a new reference leaf reporting the provided capability profile.
    #[must_use]
    pub const fn new(
        memory_kind: GpuMemoryKind,
        memory_bytes: u64,
        display_supports_edr: bool,
    ) -> Self {
        Self {
            caps: GpuCapabilities {
                memory_kind,
                memory_bytes,
                display_supports_edr,
                is_reference_backend: true,
            },
            shut_down: false,
            frames_submitted: 0,
        }
    }

    /// Returns total frames successfully submitted prior to shutdown.
    #[must_use]
    pub const fn frames_submitted(&self) -> u64 {
        self.frames_submitted
    }

    /// Reports whether [`GpuRenderLeaf::shutdown`] has been called.
    #[must_use]
    pub const fn is_shut_down(&self) -> bool {
        self.shut_down
    }
}

impl GpuRenderLeaf for CpuReferenceGpuLeaf {
    fn capabilities(&self) -> GpuCapabilities {
        self.caps
    }

    fn submit_frame(
        &mut self,
        plan: &RenderGraphPlan,
        width: u32,
        height: u32,
        clear_color: Rgba8,
        tint_alpha: u8,
    ) -> Result<GpuFrameOutput, GpuLeafError> {
        if self.shut_down {
            return Err(GpuLeafError::ShutDown);
        }
        if width == 0
            || height == 0
            || width > MAX_REFERENCE_EXTENT
            || height > MAX_REFERENCE_EXTENT
        {
            return Err(GpuLeafError::InvalidExtent { width, height });
        }
        let pixel_count =
            (width as usize)
                .checked_mul(height as usize)
                .ok_or(GpuLeafError::FrameTooLarge {
                    bytes: usize::MAX,
                    max: MAX_REFERENCE_FRAME_BYTES,
                })?;
        let byte_count = pixel_count
            .checked_mul(4)
            .ok_or(GpuLeafError::FrameTooLarge {
                bytes: usize::MAX,
                max: MAX_REFERENCE_FRAME_BYTES,
            })?;
        if byte_count > MAX_REFERENCE_FRAME_BYTES {
            return Err(GpuLeafError::FrameTooLarge {
                bytes: byte_count,
                max: MAX_REFERENCE_FRAME_BYTES,
            });
        }

        let bg_pass = plan.pass(RenderPassId::BackgroundPass);
        let opaque_enforced = plan.sealed_safety_active() || bg_pass.opaque_forced;
        let cleared_to_canvas = bg_pass.clear_to_bg_canvas;
        let base_a = if opaque_enforced {
            255
        } else if cleared_to_canvas {
            tint_alpha
        } else {
            tint_alpha.min(clear_color.a)
        };
        let mut rgba8 = Vec::with_capacity(byte_count);
        for _ in 0..pixel_count {
            rgba8.push(clear_color.r);
            rgba8.push(clear_color.g);
            rgba8.push(clear_color.b);
            rgba8.push(base_a);
        }
        self.frames_submitted = self.frames_submitted.saturating_add(1);
        Ok(GpuFrameOutput {
            width,
            height,
            rgba8,
            passes_executed: u8::try_from(plan.passes().len()).unwrap_or(u8::MAX),
            opaque_enforced,
            cleared_to_canvas,
        })
    }

    fn drain_deferred_reclaims(
        &mut self,
        pool: &mut OffscreenPool,
        completed_fences: &[u64],
    ) -> u64 {
        pool.reclaim_completed(completed_fences)
    }

    fn shutdown(&mut self) {
        self.shut_down = true;
    }
}
