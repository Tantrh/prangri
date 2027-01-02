//! Partial chrome updates must preserve the pixels of every clean pane.

use pn_platform::KeyChord;
use pn_sbc::{KeyEvent, PaneId, RiskTier, SbcThemeId, WorkspaceKind};
use pn_shell::{PrangriWorkbench, WorkbenchError};

fn populated(theme: SbcThemeId) -> Result<PrangriWorkbench, WorkbenchError> {
    let mut wb = PrangriWorkbench::new(
        800,
        360,
        theme,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )?;
    wb.dismiss_canvas_turn0_hint();
    wb.set_pane_text(PaneId::Rail, "explorer");
    wb.set_pane_text(PaneId::Editor, "important text");
    wb.set_pane_text(PaneId::Diff, "changes");
    wb.set_pane_text(PaneId::Terminal, "output");
    Ok(wb)
}

#[test]
fn header_and_editor_updates_match_full_paints() -> Result<(), WorkbenchError> {
    let mut wb = populated(SbcThemeId::PrangriDark)?;
    wb.step_frame(0)?;
    wb.set_chrome_accessibility(true, true);
    let header = wb.step_frame(1_000)?;
    assert!(header.painted);
    assert_eq!((header.dirty_panes, header.untouched_panes), (0, 4));

    let mut fresh = populated(SbcThemeId::PrangriDark)?;
    fresh.set_chrome_accessibility(true, true);
    fresh.step_frame(1_000)?;
    assert!(wb.compositor().surface().pixels() == fresh.compositor().surface().pixels());

    wb.set_chrome_accessibility(false, false);
    wb.handle_key_chord(KeyChord::plain(KeyEvent::Char('!')), 2);
    let mixed = wb.step_frame(2_000)?;
    assert_eq!((mixed.dirty_panes, mixed.untouched_panes), (1, 3));
    let mut fresh = populated(SbcThemeId::PrangriDark)?;
    fresh.set_pane_text(PaneId::Editor, "important text!");
    fresh.step_frame(2_000)?;
    assert!(wb.compositor().surface().pixels() == fresh.compositor().surface().pixels());
    assert!(!wb.step_frame(3_000)?.painted);
    Ok(())
}

#[test]
fn theme_change_repaints_the_entire_surface() -> Result<(), WorkbenchError> {
    let mut wb = populated(SbcThemeId::PrangriDark)?;
    wb.step_frame(0)?;
    wb.set_theme(SbcThemeId::PrangriLight, 1);
    let report = wb.step_frame(1_000)?;
    assert_eq!((report.dirty_panes, report.untouched_panes), (4, 0));

    let mut fresh = populated(SbcThemeId::PrangriLight)?;
    fresh.step_frame(1_000)?;
    assert!(wb.compositor().surface().pixels() == fresh.compositor().surface().pixels());
    Ok(())
}

#[test]
fn attaching_and_removing_body_chrome_restores_all_panes() -> Result<(), WorkbenchError> {
    let mut wb = populated(SbcThemeId::PrangriDark)?;
    wb.step_frame(0)?;
    let original = wb.compositor().surface().pixels().to_vec();
    wb.set_m3b_chrome(Some(pn_shell::WorkbenchM3bChrome::demo(
        SbcThemeId::PrangriDark,
        false,
    )));
    assert_eq!(wb.step_frame(1_000)?.dirty_panes, 4);
    assert!(wb.compositor().surface().pixels() != original);
    wb.set_m3b_chrome(None);
    assert_eq!(wb.step_frame(2_000)?.dirty_panes, 4);
    assert!(wb.compositor().surface().pixels() == original);
    Ok(())
}
