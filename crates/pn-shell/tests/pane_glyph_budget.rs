//! Pane glyphs share a bounded frame buffer with the header and widgets.

use pn_core::{ChromePosture, DisplayOp};
use pn_sbc::{PaneId, RiskTier, SbcThemeId, WorkspaceKind};
use pn_shell::{MAX_WORKBENCH_PANE_TEXT_BYTES, PrangriWorkbench, WorkbenchError};
use pn_widgets::{MAX_GLYPH_BUF_BYTES, UsageSnapshot};

#[test]
fn four_full_panes_with_usage_match_a_terminal_only_repaint() -> Result<(), WorkbenchError> {
    let mut wb = PrangriWorkbench::new(
        800,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )?;
    wb.dismiss_canvas_turn0_hint();
    wb.set_chrome_posture(ChromePosture::Pinned, false);
    wb.step_frame(0)?;
    wb.set_usage_snapshot(UsageSnapshot {
        prompt_tokens: 12,
        completion_tokens: 4,
        total_usd_micros: 123,
        task_usd_cap_micros: 10_000,
        breaker_state: "ok".into(),
    });
    let text = "T".repeat(MAX_WORKBENCH_PANE_TEXT_BYTES);
    let panes = [PaneId::Rail, PaneId::Editor, PaneId::Diff, PaneId::Terminal];
    for pane in panes {
        wb.set_pane_text_str(pane, &text);
    }
    assert_eq!(wb.step_frame(1)?.dirty_panes, 4);
    let glyphs = wb.compositor().glyph_text();
    assert!(glyphs.len() <= MAX_GLYPH_BUF_BYTES);
    for pane in panes {
        let present = wb.last_display_ops().iter().any(|item| {
            matches!(item.op, DisplayOp::GlyphSlab { rect, glyph_len, .. }
                if Some(rect) == wb.pane_rect(pane) && glyph_len > 0)
        });
        assert!(present, "missing glyphs for {pane:?}");
    }
    let pixels = wb.compositor().surface().pixels().to_vec();
    wb.set_pane_text_str(PaneId::Terminal, &text);
    assert_eq!(wb.step_frame(2)?.dirty_panes, 1);
    assert!(wb.compositor().surface().pixels() == pixels);
    Ok(())
}

#[test]
fn terminal_prefix_keeps_utf8_and_breaks_through_the_last_cell() -> Result<(), WorkbenchError> {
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
    let Some(rect) = wb.pane_rect(PaneId::Terminal) else {
        panic!("missing terminal");
    };
    let cols = rect.width as usize / pn_sbc::GLYPH_WIDTH;
    let rows = rect.height as usize / pn_sbc::GLYPH_HEIGHT;
    // The first line ends explicitly. The remaining lines wrap after each full row.
    let first = "é".repeat(cols);
    let rest = "界".repeat((rows - 1) * cols - 1);
    let visible = format!("{first}\n\u{202e}{rest}Z");
    let text = format!("{visible}{}", "🦀".repeat(4096));
    wb.set_pane_text_str(PaneId::Terminal, &text);
    wb.step_frame(1)?;
    let glyphs = wb.compositor().glyph_text();
    assert!(glyphs.starts_with(&visible));
    assert!(glyphs.chars().count() <= (cols + 1) * rows);
    Ok(())
}
