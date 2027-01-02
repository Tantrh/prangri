//! Check WebGPU instance bytes against the built-in ASCII ROM.

use pn_core::{DisplayOp, Rect, RenderBand, SrxDisplayList};
use pn_web::wgsl::MAX_PACKED_GLYPH_INSTANCES;
use pn_web::{
    BrowserCapabilities, Canvas2dOp, GLYPH_INSTANCE_BYTES, GlyphInstance,
    MAX_CANVAS_GLYPH_BUF_BYTES, WebHostError, WebSessionState, WebSurfaceHost,
    encode_instance_bytes, pack_glyph_instances,
};

type TestResult = Result<(), Box<dyn core::error::Error>>;

fn gpu_host() -> Result<WebSurfaceHost, WebHostError> {
    WebSurfaceHost::init(
        &BrowserCapabilities {
            cross_origin_isolated: true,
            web_crypto: true,
            has_navigator_gpu: true,
            airgap_local: false,
        },
        640,
        360,
        WebSessionState {
            auth_token_hash: 1,
            manifest_id: 1,
            tv_mode: false,
        },
        0,
    )
}

fn slab(glyph_offset: u32, glyph_len: u32, cols: u16, rows: u16) -> DisplayOp {
    DisplayOp::GlyphSlab {
        rect: Rect::new(3, 7, u32::from(cols) * 8, u32::from(rows) * 16),
        cols,
        rows,
        cell_w: 8,
        cell_h: 16,
        fg_argb: 0xFFEE_EEFF,
        bg_argb: 0xFF10_141C,
        glyph_offset,
        glyph_len,
    }
}

fn cell(x: f32, y: f32, slot: u8) -> GlyphInstance {
    GlyphInstance {
        x,
        y,
        w: 8.0,
        h: 16.0,
        atlas_u: f32::from(slot % 16) / 16.0,
        atlas_v: f32::from(slot / 16) / 6.0,
        fg_argb: 0xFFEE_EEFF,
        bg_argb: 0xFF10_141C,
    }
}

fn background(rect: Rect) -> GlyphInstance {
    GlyphInstance {
        x: rect.x as f32,
        y: rect.y as f32,
        w: rect.width as f32,
        h: rect.height as f32,
        atlas_u: 0.0,
        atlas_v: 0.0,
        fg_argb: 0xFF10_141C,
        bg_argb: 0xFF10_141C,
    }
}

#[test]
fn retained_slab_repaints_after_text_shrinks_and_clears() -> TestResult {
    let mut host = gpu_host()?;
    let a = cell(3.0, 7.0, 33);
    let b = cell(11.0, 7.0, 34);
    let fill = background(Rect::new(3, 7, 16, 16));
    for (text, expected) in [("AB", vec![a, b]), ("A", vec![fill, a]), ("", vec![fill])] {
        host.set_glyph_buffer(text);
        let mut list = SrxDisplayList::new();
        list.push(RenderBand::GlyphGrid, slab(0, text.len() as u32, 2, 1))?;
        let frame = host.submit_display_list(&list, &[])?;
        assert_eq!(frame.canvas_ops_emitted, 0);
        assert_eq!(
            frame.instance_bytes,
            encode_instance_bytes(&expected),
            "{text:?}"
        );
    }
    Ok(())
}

#[test]
fn huge_sparse_slab_uses_one_fill_and_respects_the_clip() -> TestResult {
    let mut host = gpu_host()?;
    host.set_glyph_buffer("A");
    let band = RenderBand::GlyphGrid;
    let mut list = SrxDisplayList::new();
    let grid = slab(0, 1, u16::MAX, u16::MAX);
    list.push(band, grid)?;
    let clip = Rect::new(13, 8, 5, 6);
    list.push(
        band,
        DisplayOp::ClipPush {
            rect: clip,
            radius_px: 0,
        },
    )?;
    list.push(band, slab(1, 0, u16::MAX, u16::MAX))?;
    list.push(band, DisplayOp::ClipPop)?;
    let frame = host.submit_display_list(&list, &[])?;
    assert_eq!(frame.canvas_ops_emitted, 0);
    let full = Rect::new(3, 7, 8 * u32::from(u16::MAX), 16 * u32::from(u16::MAX));
    assert_eq!(
        frame.instance_bytes,
        encode_instance_bytes(&[background(full), cell(3.0, 7.0, 33), background(clip)])
    );
    Ok(())
}

#[test]
fn whole_cell_clips_and_slab_bounds_exclude_the_second_cell() -> TestResult {
    let mut host = gpu_host()?;
    host.set_glyph_buffer("AB");
    let band = RenderBand::GlyphGrid;
    let first = Rect::new(3, 7, 8, 16);
    for clip in [true, false] {
        let mut list = SrxDisplayList::new();
        let mut grid = slab(0, 2, 2, 1);
        if clip {
            list.push(
                band,
                DisplayOp::ClipPush {
                    rect: first,
                    radius_px: 0,
                },
            )?;
        } else if let DisplayOp::GlyphSlab { rect, .. } = &mut grid {
            *rect = first;
        }
        list.push(band, grid)?;
        if clip {
            list.push(band, DisplayOp::ClipPop)?;
        }
        let frame = host.submit_display_list(&list, &[])?;
        assert_eq!(frame.canvas_ops_emitted, 0);
        assert_eq!(frame.instance_bytes, cell(3.0, 7.0, 33).to_le_bytes());
        assert_eq!(pack_glyph_instances(&list, 16, 16).len(), 1);
    }
    Ok(())
}

#[test]
fn nested_clips_intersect_and_pop_per_band_without_moving_cells() -> TestResult {
    let mut host = gpu_host()?;
    host.set_glyph_buffer("AB");
    let mut list = SrxDisplayList::new();
    let band = RenderBand::GlyphGrid;
    let push = |x| DisplayOp::ClipPush {
        rect: Rect::new(x, 7, 8, 16),
        radius_px: 0,
    };
    list.push(band, push(11))?;
    list.push(band, push(3))?;
    list.push(band, slab(0, 2, 2, 1))?;
    list.push(band, DisplayOp::ClipPop)?;
    list.push(RenderBand::Overlay, push(3))?;
    list.push(band, slab(0, 2, 2, 1))?;
    list.push(band, DisplayOp::ClipPop)?;
    list.push(band, slab(0, 2, 2, 1))?;
    list.push(RenderBand::Overlay, DisplayOp::ClipPop)?;
    let frame = host.submit_display_list(&list, &[])?;
    assert_eq!(frame.canvas_ops_emitted, 0);
    assert_eq!(
        frame.instance_bytes,
        encode_instance_bytes(&[cell(11.0, 7.0, 34), cell(3.0, 7.0, 33), cell(11.0, 7.0, 34)])
    );
    Ok(())
}

#[test]
fn indexed_clip_keeps_the_last_slot_of_a_large_grid() -> TestResult {
    let band = RenderBand::GlyphGrid;
    let mut list = SrxDisplayList::new();
    let (cols, rows) = (u16::MAX, u16::MAX - 1);
    let rect = Rect::new(
        3 + 8 * i32::from(cols - 1),
        7 + 16 * i32::from(rows - 1),
        8,
        16,
    );
    list.push(band, DisplayOp::ClipPush { rect, radius_px: 0 })?;
    list.push(band, slab(33, u32::MAX, cols, rows))?;
    list.push(band, DisplayOp::ClipPop)?;
    let packed = pack_glyph_instances(&list, 16, 16);
    assert_eq!(packed.len(), 1);
    assert_eq!((packed[0].x, packed[0].y), (rect.x as f32, rect.y as f32));
    // Slot (33 + 65535 * 65534 - 1) wraps to 34 in the 256-slot atlas.
    assert_eq!(
        (packed[0].atlas_u, packed[0].atlas_v),
        (2.0 / 16.0, 2.0 / 16.0)
    );
    Ok(())
}

#[test]
fn partial_and_rounded_clips_keep_the_original_canvas_grid_for_one_frame() -> TestResult {
    use Canvas2dOp::{ClipRect, DrawGlyphSlab, Restore, Save};
    let mut host = gpu_host()?;
    host.set_glyph_buffer("AB");
    let band = RenderBand::GlyphGrid;
    let full = Rect::new(3, 7, 16, 16);
    for (rect, radius_px, len) in [(Rect::new(6, 9, 10, 12), 0, 2), (full, 3, 2), (full, 3, 0)] {
        let mut list = SrxDisplayList::new();
        list.push(band, DisplayOp::ClipPush { rect, radius_px })?;
        list.push(band, slab(0, len, 2, 1))?;
        list.push(band, DisplayOp::ClipPop)?;
        let frame = host.submit_display_list(&list, &[])?;
        assert!(frame.instance_bytes.is_empty());
        assert!(matches!(host.canvas().ops(), [Save, ClipRect(r, radius),
            DrawGlyphSlab { rect: grid, cell_w: 8, cell_h: 16, .. }, Restore]
            if *r == rect && *radius == radius_px && *grid == full));
    }
    let mut list = SrxDisplayList::new();
    list.push(band, slab(0, 2, 2, 1))?;
    let frame = host.submit_display_list(&list, &[])?;
    assert_eq!(frame.instance_bytes.len(), 2 * GLYPH_INSTANCE_BYTES);
    assert!(host.canvas().ops().is_empty());
    Ok(())
}

#[test]
fn partial_slab_bounds_clip_the_grid_without_rescaling_it() -> TestResult {
    let mut host = gpu_host()?;
    host.set_glyph_buffer("AB");
    let mut list = SrxDisplayList::new();
    let mut grid = slab(0, 2, 2, 1);
    let bounds = Rect::new(3, 7, 12, 15);
    if let DisplayOp::GlyphSlab { rect, .. } = &mut grid {
        *rect = bounds;
    }
    list.push(RenderBand::GlyphGrid, grid)?;
    let frame = host.submit_display_list(&list, &[])?;
    assert!(frame.instance_bytes.is_empty());
    assert!(
        matches!(host.canvas().ops(), [Canvas2dOp::Save, Canvas2dOp::ClipRect(r, 0),
        Canvas2dOp::DrawGlyphSlab { cell_w: 8, cell_h: 16, cols: 2, .. }, Canvas2dOp::Restore]
        if *r == bounds)
    );
    Ok(())
}

#[test]
fn same_byte_offset_selects_the_current_rom_character() -> TestResult {
    let mut host = gpu_host()?;
    let mut list = SrxDisplayList::new();
    list.push(RenderBand::GlyphGrid, slab(0, 1, 1, 1))?;
    for (text, slot) in [("A", 33), ("B", 34), (" ", 0), ("~", 94)] {
        host.set_glyph_buffer(text);
        let frame = host.submit_display_list(&list, &[])?;
        assert_eq!(frame.instance_bytes, cell(3.0, 7.0, slot).to_le_bytes());
    }
    Ok(())
}

#[test]
fn utf8_byte_ranges_select_whole_scalars_and_skip_invalid_slabs() -> TestResult {
    let mut host = gpu_host()?;
    host.set_glyph_buffer("é中🦀B!");
    let mut list = SrxDisplayList::new();
    for (offset, len) in [
        (1, 1),
        (0, 1),
        (1, 0),
        (u32::MAX, 0),
        (u32::MAX, 2),
        (9, u32::MAX),
        (2, 8),
    ] {
        list.push(RenderBand::GlyphGrid, slab(offset, len, 8, 1))?;
    }
    let frame = host.submit_display_list(&list, &[])?;
    assert_eq!(
        frame.instance_bytes,
        encode_instance_bytes(&[
            background(Rect::new(3, 7, 64, 16)),
            cell(3.0, 7.0, 95),
            cell(11.0, 7.0, 95),
            cell(19.0, 7.0, 34)
        ])
    );
    host.set_glyph_buffer("");
    assert!(
        host.submit_display_list(&list, &[])?
            .instance_bytes
            .is_empty()
    );
    Ok(())
}

#[test]
fn line_breaks_wrap_once_and_obey_grid_bounds() -> TestResult {
    let mut host = gpu_host()?;
    let text = "é\nAB\r\nCDEFZ";
    host.set_glyph_buffer(text);
    let mut list = SrxDisplayList::new();
    list.push(RenderBand::GlyphGrid, slab(0, text.len() as u32, 2, 4))?;
    let frame = host.submit_display_list(&list, &[])?;
    assert_eq!(
        frame.instance_bytes,
        encode_instance_bytes(&[
            background(Rect::new(3, 7, 16, 64)),
            cell(3.0, 7.0, 95),
            cell(3.0, 23.0, 33),
            cell(11.0, 23.0, 34),
            cell(3.0, 39.0, 35),
            cell(11.0, 39.0, 36),
            cell(3.0, 55.0, 37),
            cell(11.0, 55.0, 38),
        ])
    );
    Ok(())
}

#[test]
fn instance_limit_applies_across_slabs() -> TestResult {
    let mut host = gpu_host()?;
    let text = "A".repeat(40_000);
    host.set_glyph_buffer(&text);
    let mut list = SrxDisplayList::new();
    for _ in 0..2 {
        list.push(RenderBand::GlyphGrid, slab(0, text.len() as u32, 200, 200))?;
    }
    assert_eq!(
        host.submit_display_list(&list, &[])?.instance_bytes.len(),
        MAX_PACKED_GLYPH_INSTANCES * GLYPH_INSTANCE_BYTES
    );
    Ok(())
}

#[test]
fn controls_and_line_breaks_count_toward_the_frame_scan_limit() -> TestResult {
    let mut host = gpu_host()?;
    let text = "\t\n".repeat((MAX_CANVAS_GLYPH_BUF_BYTES / 4 - "🦀".len()) / 2) + "🦀";
    host.set_glyph_buffer(&text);
    let mut list = SrxDisplayList::new();
    for _ in 0..5 {
        list.push(
            RenderBand::GlyphGrid,
            slab(0, text.len() as u32, 1, u16::MAX),
        )?;
    }
    let frame = host.submit_display_list(&list, &[])?;
    let full = Rect::new(3, 7, 8, 16 * u32::from(u16::MAX));
    let pair = [background(full), cell(3.0, 7.0 + 16.0 * 32766.0, 95)];
    assert_eq!(frame.instance_bytes, encode_instance_bytes(&pair.repeat(4)));
    Ok(())
}

#[test]
fn legacy_lists_without_a_buffer_keep_indexed_packing() -> TestResult {
    let mut host = gpu_host()?;
    let mut list = SrxDisplayList::new();
    list.push(RenderBand::GlyphGrid, slab(33, 2, 2, 1))?;
    let indexed = pack_glyph_instances(&list, 16, 16);
    assert_eq!(indexed.len(), 2);
    assert_eq!(indexed[0].atlas_v, 2.0 / 16.0);
    assert_eq!(
        host.submit_display_list(&list, &[])?.instance_bytes,
        encode_instance_bytes(&indexed)
    );
    Ok(())
}
