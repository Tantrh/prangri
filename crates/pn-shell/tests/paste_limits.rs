//! Check paste results at the editor limits on both hosts.

use pn_platform::ClipboardPayload;
use pn_sbc::{
    PaneId, PlaneCaps, RiskTier, SbcHost, SbcHostError, SbcIntent, SbcThemeId, WorkspaceKind,
};
use pn_shell::{MAX_WORKBENCH_PANE_TEXT_BYTES, PrangriWorkbench, WorkbenchError};

#[test]
fn workbench_paste_requires_a_complete_utf8_prefix() -> Result<(), WorkbenchError> {
    let mut wb = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )?;
    wb.set_pane_text(
        PaneId::Editor,
        "x".repeat(MAX_WORKBENCH_PANE_TEXT_BYTES - 1),
    );
    let rev = wb.step_frame(0)?.buffer_rev;
    let paste = |text: &str| ClipboardPayload::PlainText(text.as_bytes().to_vec());
    for text in ["🦀", ""] {
        assert!(!wb.handle_clipboard(paste(text), 1)?);
        assert_eq!(wb.render_guard().buffer_rev(), rev);
        assert!(wb.last_a11y_commit().is_none());
        assert!(!wb.is_dirty());
    }

    assert!(wb.handle_clipboard(paste("a🦀"), 2)?);
    assert_eq!(wb.step_frame(2_000)?.buffer_rev, rev + 1);
    assert!(!wb.handle_clipboard(paste("b"), 3)?);
    assert_eq!(wb.last_a11y_commit().map(|c| c.timestamp_ms), Some(2));
    assert!(!wb.is_dirty());
    Ok(())
}

#[test]
fn sbc_paste_on_a_full_line_accepts_only_changes() -> Result<(), SbcHostError> {
    let mut host = SbcHost::new(
        640,
        360,
        PlaneCaps::new(true, true),
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )?;
    assert!(host.dispatch(SbcIntent::Paste(vec![b'x'; SbcHost::MAX_LINE_CHARS]))?);
    host.flush_to_idle()?;
    assert!(!host.dispatch(SbcIntent::Paste(vec![b'y']))?);
    assert_eq!(host.pending_sync_frames(), 0);
    assert!(host.dispatch(SbcIntent::Paste(b"y\r\n".to_vec()))?);
    assert_eq!(host.flush_to_idle()?, 2);
    assert!(!host.dispatch(SbcIntent::Paste(Vec::new()))?);
    assert_eq!(host.pending_sync_frames(), 0);
    assert!(host.dispatch(SbcIntent::Paste(vec![b'\n'; SbcHost::MAX_EDITOR_LINES]))?);
    host.flush_to_idle()?;
    assert!(!host.dispatch(SbcIntent::Paste(vec![b'\n']))?);
    assert_eq!(host.pending_sync_frames(), 0);
    Ok(())
}
