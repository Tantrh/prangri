//! Check WebGPU instance bytes against the built-in ASCII ROM.

use pn_core::{DisplayOp, Rect, RenderBand, SrxDisplayList};
use pn_web::wgsl::MAX_PACKED_GLYPH_INSTANCES;
use pn_web::{
    BrowserCapabilities, GLYPH_INSTANCE_BYTES, GlyphInstance, MAX_CANVAS_GLYPH_BUF_BYTES,
    WebHostError, WebSessionState, WebSurfaceHost, encode_instance_bytes, pack_glyph_instances,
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
    for (offset, len) in [(1, 1), (0, 1), (u32::MAX, 2), (9, u32::MAX), (2, 8)] {
        list.push(RenderBand::GlyphGrid, slab(offset, len, 8, 1))?;
    }
    let frame = host.submit_display_list(&list, &[])?;
    assert_eq!(
        frame.instance_bytes,
        encode_instance_bytes(&[cell(3.0, 7.0, 95), cell(11.0, 7.0, 95), cell(19.0, 7.0, 34)])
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
    assert_eq!(
        host.submit_display_list(&list, &[])?.instance_bytes.len(),
        4 * GLYPH_INSTANCE_BYTES
    );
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
