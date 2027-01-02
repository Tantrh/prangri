//! Keyboard and clipboard routing for overlays that own focus.

use pn_core::{OverlayEntry, OverlayLayer, Rect};
use pn_platform::{ClipboardPayload, KeyAction, KeyChord};
use pn_sbc::{KeyEvent, RiskTier, SbcThemeId, WorkspaceKind};
use pn_shell::{PrangriWorkbench, WorkbenchError};

fn workbench() -> Result<PrangriWorkbench, WorkbenchError> {
    let mut wb = PrangriWorkbench::new(
        800,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )?;
    wb.dismiss_canvas_turn0_hint();
    wb.step_frame(0)?;
    Ok(wb)
}

fn menu(id: u64, traps_focus: bool) -> OverlayEntry {
    OverlayEntry {
        id,
        layer: OverlayLayer::ContextMenu,
        title: "Menu".to_owned(),
        bounds: Rect::new(20, 20, 120, 60),
        traps_focus,
    }
}

#[test]
fn palette_blocks_editor_input_until_escape() -> Result<(), WorkbenchError> {
    let mut wb = workbench()?;
    assert_eq!(
        wb.handle_key_chord(KeyChord::ctrl(KeyEvent::Char('p')), 1),
        Some(KeyAction::OpenCommandPalette)
    );
    wb.step_frame(1000)?;
    let rev = wb.render_guard().buffer_rev();
    let key = KeyChord::plain(KeyEvent::Char('x'));
    wb.handle_key_chord(key, 2);
    wb.step_frame(2000)?;
    assert!(wb.last_a11y_commit().is_none());
    assert_eq!(wb.render_guard().buffer_rev(), rev);
    let paste = ClipboardPayload::PlainText(b"y".to_vec());
    assert!(!wb.handle_clipboard(paste.clone(), 3)?);
    assert!(wb.overlays().active_focus_owner().is_some());
    assert_eq!(
        wb.handle_key_chord(KeyChord::plain(KeyEvent::Escape), 4),
        Some(KeyAction::DismissOverlay)
    );
    assert_eq!(wb.overlays().active_focus_owner(), None);
    wb.handle_key_chord(key, 5);
    assert!(wb.handle_clipboard(paste, 6)?);
    assert_eq!(wb.last_a11y_commit().map(|c| c.text.as_str()), Some("xy"));
    Ok(())
}

#[test]
fn focus_owner_blocks_pane_navigation_and_shortcuts_under_another_menu()
-> Result<(), WorkbenchError> {
    let mut wb = workbench()?;
    let focus = wb.focused();
    wb.open_overlay(menu(1, true))?;
    wb.open_overlay(menu(2, false))?;
    assert_eq!(wb.overlays().active_focus_owner(), Some(1));
    for chord in [
        KeyChord::plain(KeyEvent::Tab),
        KeyChord::plain(KeyEvent::BackTab),
        KeyChord::ctrl(KeyEvent::Char('b')),
        KeyChord::ctrl(KeyEvent::Char('m')),
        KeyChord::ctrl(KeyEvent::Char('p')),
        KeyChord::alt(KeyEvent::Char('s')),
    ] {
        assert_eq!(wb.handle_key_chord(chord, 1), None);
    }
    wb.step_frame(1000)?;
    assert_eq!(wb.focused(), focus);
    assert!(wb.left_rail_open());
    assert!(!wb.status_bar_peek_open());
    assert_eq!(wb.workspace(), WorkspaceKind::IdeFull);
    assert!(!wb.handle_clipboard(ClipboardPayload::PlainText(vec![b'x']), 2)?);
    Ok(())
}

#[test]
fn menu_without_focus_passes_input_to_panes() -> Result<(), WorkbenchError> {
    let mut wb = workbench()?;
    let focus = wb.focused();
    wb.open_overlay(menu(1, false))?;
    wb.handle_key_chord(KeyChord::plain(KeyEvent::Char('a')), 1);
    assert!(wb.handle_clipboard(ClipboardPayload::PlainText(vec![b'b']), 2)?);
    assert_eq!(wb.last_a11y_commit().map(|c| c.text.as_str()), Some("ab"));
    assert_eq!(
        wb.handle_key_chord(KeyChord::plain(KeyEvent::Tab), 3),
        Some(KeyAction::FocusNext)
    );
    wb.step_frame(3000)?;
    assert_ne!(wb.focused(), focus);
    Ok(())
}
