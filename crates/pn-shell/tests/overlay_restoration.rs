//! Check the retained surface after a workbench overlay moves or closes.

use pn_core::{OverlayError, OverlayLayer, Rect};
use pn_platform::{KeyAction, KeyChord};
use pn_sbc::{KeyEvent, PaneId, RiskTier, SbcThemeId, WorkspaceKind};
use pn_shell::{PrangriWorkbench, WorkbenchClickResult, WorkbenchError};

const POPOVER: Rect = Rect::new(200, 80, 230, 100);

fn scene() -> Result<PrangriWorkbench, WorkbenchError> {
    let mut wb = PrangriWorkbench::new(
        800,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )?;
    wb.dismiss_canvas_turn0_hint();
    wb.set_pane_text(PaneId::Editor, "Editor text");
    wb.step_frame(0)?;
    Ok(wb)
}

fn changed_pixels(wb: &PrangriWorkbench, baseline: &[u8]) -> usize {
    wb.compositor()
        .surface()
        .pixels()
        .as_chunks::<4>()
        .0
        .iter()
        .zip(baseline.as_chunks::<4>().0.iter())
        .filter(|(actual, expected)| actual != expected)
        .count()
}

fn assert_restored(wb: &mut PrangriWorkbench, baseline: &[u8]) -> Result<(), WorkbenchError> {
    assert!(wb.overlays().is_empty());
    let frame = wb.step_frame(2_000)?;
    assert_eq!(changed_pixels(wb, baseline), 0);
    assert!(frame.ops_submitted > 0);
    assert!(!wb.is_dirty());
    assert!(!wb.step_frame(3_000)?.painted);
    Ok(())
}

#[test]
fn palette_escape_and_scrim_restore_the_scene() -> Result<(), WorkbenchError> {
    for scrim in [false, true] {
        let mut wb = scene()?;
        let baseline = wb.compositor().surface().pixels().to_vec();
        assert_eq!(
            wb.handle_key_chord(KeyChord::ctrl(KeyEvent::Char('p')), 1),
            Some(KeyAction::OpenCommandPalette)
        );
        wb.step_frame(1_000)?;
        assert!(changed_pixels(&wb, &baseline) > 0);
        if scrim {
            assert!(matches!(
                wb.handle_pointer_click(0, 0),
                WorkbenchClickResult::OverlayScrimDismissed {
                    layer: OverlayLayer::CommandPalette,
                    ..
                }
            ));
        } else {
            assert_eq!(
                wb.handle_escape().map(|entry| entry.layer),
                Some(OverlayLayer::CommandPalette)
            );
        }
        assert_restored(&mut wb, &baseline)?;
    }
    Ok(())
}

#[test]
fn popover_close_and_escape_restore_the_scene() -> Result<(), WorkbenchError> {
    for keyboard in [false, true] {
        let mut wb = scene()?;
        let baseline = wb.compositor().surface().pixels().to_vec();
        wb.open_fidelity_popover(POPOVER)?;
        wb.step_frame(1_000)?;
        assert!(changed_pixels(&wb, &baseline) > 0);
        if keyboard {
            assert_eq!(
                wb.handle_key_chord(KeyChord::plain(KeyEvent::Escape), 2),
                Some(KeyAction::DismissOverlay)
            );
        } else {
            assert!(wb.close_fidelity_popover());
        }
        assert_restored(&mut wb, &baseline)?;
    }
    Ok(())
}

#[test]
fn moving_the_popover_matches_a_fresh_frame_at_the_new_bounds() -> Result<(), WorkbenchError> {
    let mut wb = scene()?;
    wb.open_fidelity_popover(POPOVER)?;
    wb.step_frame(1_000)?;
    let moved = Rect::new(10, 10, 230, 100);
    wb.open_fidelity_popover(moved)?;
    wb.step_frame(2_000)?;
    assert_eq!(wb.overlays().len(), 1);
    assert_eq!(wb.overlays().top().map(|entry| entry.bounds), Some(moved));
    let mut reference = scene()?;
    reference.open_fidelity_popover(moved)?;
    reference.step_frame(2_000)?;
    assert_eq!(
        changed_pixels(&wb, reference.compositor().surface().pixels()),
        0
    );
    Ok(())
}

#[test]
fn rejected_replacement_restores_the_old_location() -> Result<(), WorkbenchError> {
    let mut wb = scene()?;
    let baseline = wb.compositor().surface().pixels().to_vec();
    wb.open_fidelity_popover(POPOVER)?;
    wb.step_frame(1_000)?;
    assert_eq!(
        wb.open_fidelity_popover(Rect::new(10, 10, 0, 100)),
        Err(OverlayError::InvalidBounds)
    );
    assert_restored(&mut wb, &baseline)
}
