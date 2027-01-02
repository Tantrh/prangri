//! IME composition must leave editor pixels, accessibility, and revisions in sync.

use pn_platform::{ClipboardPayload, KeyChord};
use pn_sbc::{KeyEvent, PaneId, RiskTier, SbcThemeId, WorkspaceKind};
use pn_shell::{PrangriWorkbench, WorkbenchError};

fn editor() -> Result<PrangriWorkbench, WorkbenchError> {
    editor_at(800, 360)
}

fn editor_at(width: u32, height: u32) -> Result<PrangriWorkbench, WorkbenchError> {
    let mut wb = PrangriWorkbench::new(
        width,
        height,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )?;
    wb.dismiss_canvas_turn0_hint();
    wb.set_pane_text(PaneId::Editor, "start");
    wb.step_frame(0)?;
    Ok(wb)
}

#[test]
fn escape_erases_preedit_without_an_edit() -> Result<(), WorkbenchError> {
    let mut wb = editor()?;
    let before = wb.compositor().surface().pixels().to_vec();
    let rev = wb.render_guard().buffer_rev();
    wb.set_ime_preedit(true);
    wb.step_frame(1000)?;
    assert!(wb.compositor().surface().pixels() != before);

    wb.handle_key_chord(KeyChord::plain(KeyEvent::Escape), 2);
    let frame = wb.step_frame(2000)?;
    assert!(!wb.render_guard().ime_preedit_active());
    assert_eq!(frame.buffer_rev, rev);
    assert!(wb.last_a11y_commit().is_none());
    assert!(wb.compositor().surface().pixels() == before);
    wb.set_ime_preedit(false);
    assert_eq!(wb.render_guard().buffer_rev(), rev);
    assert!(!wb.is_dirty());
    Ok(())
}

#[test]
fn commit_erases_preedit_and_advances_once() -> Result<(), WorkbenchError> {
    let mut wb = editor()?;
    let before = wb.compositor().surface().pixels().to_vec();
    let rev = wb.render_guard().buffer_rev();
    wb.set_ime_preedit(true);
    wb.step_frame(1000)?;
    wb.set_ime_preedit(false);
    let frame = wb.step_frame(2000)?;
    assert_eq!(frame.buffer_rev, rev + 1);
    assert!(wb.compositor().surface().pixels() == before);
    wb.set_ime_preedit(false);
    assert_eq!(wb.render_guard().buffer_rev(), rev + 1);
    assert!(!wb.is_dirty());
    Ok(())
}

#[test]
fn inactive_notifications_do_not_commit() -> Result<(), WorkbenchError> {
    let mut wb = editor()?;
    let rev = wb.render_guard().buffer_rev();
    wb.set_ime_preedit(false);
    wb.set_ime_preedit(false);
    assert_eq!(wb.render_guard().buffer_rev(), rev);
    assert!(!wb.is_dirty());
    Ok(())
}

#[test]
fn preedit_declines_paste_and_allows_typing_after_cancel() -> Result<(), WorkbenchError> {
    let mut wb = editor()?;
    let rev = wb.render_guard().buffer_rev();
    wb.set_ime_preedit(true);
    wb.step_frame(1000)?;
    assert!(!wb.handle_clipboard(ClipboardPayload::PlainText(b"ignored".to_vec()), 2)?);
    assert!(wb.render_guard().ime_preedit_active());
    assert_eq!(wb.render_guard().buffer_rev(), rev);
    assert!(wb.last_a11y_commit().is_none());
    assert!(!wb.is_dirty());

    wb.handle_key_chord(KeyChord::plain(KeyEvent::Escape), 3);
    wb.handle_key_chord(KeyChord::plain(KeyEvent::Char('!')), 4);
    assert_eq!(wb.step_frame(4000)?.buffer_rev, rev + 1);
    assert!(wb.last_a11y_commit().is_some_and(|c| c.text == "start!"));
    Ok(())
}

#[test]
fn preedit_stays_inside_narrow_and_short_editors() -> Result<(), WorkbenchError> {
    for (width, height) in [(40, 80), (120, 36), (40, 38)] {
        let mut wb = editor_at(width, height)?;
        let before = wb.compositor().surface().pixels().to_vec();
        for (start, cancel) in [(1000, true), (3000, false)] {
            wb.set_ime_preedit(true);
            wb.step_frame(start)?;
            assert!(wb.compositor().surface().pixels() != before);
            if cancel {
                wb.handle_key_chord(KeyChord::plain(KeyEvent::Escape), 2);
            } else {
                wb.set_ime_preedit(false);
            }
            wb.step_frame(start + 1000)?;
            assert!(
                wb.compositor().surface().pixels() == before,
                "preedit left pixels on {width}x{height}, cancel={cancel}"
            );
        }
    }
    Ok(())
}
