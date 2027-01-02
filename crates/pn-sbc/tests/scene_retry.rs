//! A failed render must preserve damage for both swapchain slots.

use pn_sbc::{
    BlitError, C8Palette, Cell, PaneId, PixelColor, PlaneCaps, RiskTier, SbcFramebuffer, SbcScene,
    WorkspaceKind,
};

#[test]
fn c8_retries_after_a_terminal_error() -> Result<(), BlitError> {
    check_retry(
        PlaneCaps::new(true, true),
        PixelColor::Indexed(15),
        PixelColor::Indexed(1),
        PixelColor::Rgb565(2),
        1,
    )
}

#[test]
fn rgb565_retries_after_repeated_terminal_errors() -> Result<(), BlitError> {
    check_retry(
        PlaneCaps::new(false, false),
        PixelColor::Rgb565(0xffff),
        PixelColor::Rgb565(0x1234),
        PixelColor::Indexed(2),
        2,
    )
}

fn check_retry(
    caps: PlaneCaps,
    fg: PixelColor,
    bg: PixelColor,
    wrong_fg: PixelColor,
    failures: u8,
) -> Result<(), BlitError> {
    let palette = C8Palette::new(0xff0a_0b0e);
    let mut scene = SbcScene::new(
        800,
        240,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
        fg,
        bg,
    )?;
    let mut fb = SbcFramebuffer::new(800, 240, caps)?;
    let slot = fb.acquire_back()?;
    scene
        .pane_mut(PaneId::Terminal)
        .ok_or(BlitError::OutOfBounds)?
        .set_cell(0, 0, Cell::new('!', wrong_fg, bg))?;
    for _ in 0..failures {
        assert_eq!(
            scene.render_dirty(&mut fb, slot, &palette),
            Err(BlitError::FormatMismatch)
        );
    }

    scene
        .pane_mut(PaneId::Terminal)
        .ok_or(BlitError::OutOfBounds)?
        .set_cell(0, 0, Cell::new('!', fg, bg))?;
    for _ in 0..2 {
        let back = fb.acquire_back()?;
        let (_, stats) = scene.render_dirty(&mut fb, back, &palette)?;
        assert!(stats.badge_repainted);
        assert_eq!(stats.panes_repainted, 4);
        fb.present_back(back)?;
        fb.release_slot(back ^ 1)?;
    }
    assert!(fb.slot_bytes(0)? == fb.slot_bytes(1)?);

    let back = fb.acquire_back()?;
    let (damage, stats) = scene.render_dirty(&mut fb, back, &palette)?;
    assert!(damage.is_empty());
    assert_eq!(stats.panes_repainted, 0);
    assert!(!stats.badge_repainted);
    Ok(())
}
