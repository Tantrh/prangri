//! Partial frames retain visible controls and retire hidden controls.

use pn_core::{
    A11yStateFlags, ChromePosture, DisplayOp, OverlayEntry, OverlayLayer, Rect, SafetyDecision,
    rects_intersect,
};
use pn_platform::KeyChord;
use pn_sbc::{KeyEvent, PaneId, RiskTier, SbcThemeId, WorkspaceKind};
use pn_shell::{M3B_TOGGLE_ID, PrangriWorkbench, WorkbenchError, WorkbenchM3bChrome};
use pn_widgets::UsageSnapshot;

fn workbench() -> Result<PrangriWorkbench, WorkbenchError> {
    PrangriWorkbench::new(
        800,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
}

fn check_editor_frame(wb: &mut PrangriWorkbench, time: u64) -> Result<(), WorkbenchError> {
    let hits = wb.hit_map().clone();
    let aria = wb.last_aria_snapshot().clone();
    wb.set_pane_text(PaneId::Editor, "edit");
    let frame = wb.step_frame(time)?;
    assert_eq!(frame.dirty_panes, 1);
    assert_eq!(wb.last_aria_snapshot().nodes.len(), aria.nodes.len());
    assert_eq!(wb.last_aria_snapshot(), &aria);
    assert_eq!(wb.hit_map(), &hits);
    assert!(!wb.step_frame(time + 1)?.painted);
    Ok(())
}

#[test]
fn edits_keep_visible_m3b_controls_and_drop_hidden_controls() -> Result<(), WorkbenchError> {
    let mut wb = workbench()?;
    wb.dismiss_canvas_turn0_hint();
    wb.set_m3b_chrome(Some(WorkbenchM3bChrome::demo(wb.theme(), false)));
    wb.step_frame(0)?;
    let has_toggle = |wb: &PrangriWorkbench| {
        wb.last_aria_snapshot()
            .nodes
            .iter()
            .any(|n| n.id == M3B_TOGGLE_ID.0)
    };
    assert!(has_toggle(&wb));
    check_editor_frame(&mut wb, 10)?;
    check_editor_frame(&mut wb, 20)?;

    wb.morph_workspace(WorkspaceKind::ThreadFirst);
    wb.step_frame(30)?;
    assert!(!has_toggle(&wb));
    check_editor_frame(&mut wb, 40)?;
    wb.set_m3b_chrome(None);
    wb.step_frame(50)?;
    assert!(wb.last_aria_snapshot().nodes.is_empty());
    assert_eq!(wb.hit_map().len(), 2);
    check_editor_frame(&mut wb, 60)
}

#[test]
fn typing_submits_only_overlapping_m3b_controls() -> Result<(), WorkbenchError> {
    let mut wb = workbench()?;
    wb.dismiss_canvas_turn0_hint();
    wb.set_m3b_chrome(Some(WorkbenchM3bChrome::demo(wb.theme(), false)));
    let full = wb.step_frame(0)?;
    let editor = wb
        .pane_rect(PaneId::Editor)
        .unwrap_or_else(|| panic!("editor missing"));
    for (time, text) in [(1, "x"), (2, "xx")] {
        wb.handle_key_chord(KeyChord::plain(KeyEvent::Char('x')), time);
        let frame = wb.step_frame(time * 1_000)?;
        assert_eq!((frame.dirty_panes, frame.untouched_panes), (1, 3));
        assert_eq!(frame.ops_submitted, wb.last_display_ops().len());
        assert!(
            frame.ops_submitted < full.ops_submitted / 2,
            "editor submitted {} of {} operations",
            frame.ops_submitted,
            full.ops_submitted
        );
        assert!(wb.last_display_ops().iter().all(|item| {
            matches!(item.op, DisplayOp::GlyphSlab { rect, .. } if rects_intersect(editor, rect))
        }));
        let mut fresh = workbench()?;
        fresh.dismiss_canvas_turn0_hint();
        fresh.set_m3b_chrome(Some(WorkbenchM3bChrome::demo(fresh.theme(), false)));
        fresh.set_pane_text(PaneId::Editor, text);
        fresh.step_frame(time * 1_000)?;
        assert!(wb.compositor().surface().pixels() == fresh.compositor().surface().pixels());
        assert_eq!(wb.hit_map(), fresh.hit_map());
        assert_eq!(wb.last_aria_snapshot(), fresh.last_aria_snapshot());
        assert!(!wb.step_frame(time * 1_000 + 1)?.painted);
    }
    Ok(())
}

#[test]
fn m3b_replay_matches_full_paint_after_pane_and_toast_changes() -> Result<(), WorkbenchError> {
    let mut wb = workbench()?;
    wb.set_m3b_chrome(Some(WorkbenchM3bChrome::demo(wb.theme(), false)));
    wb.step_frame(0)?;
    let multiline = "é\n".repeat(12);
    for (time, pane, text) in [
        (1, PaneId::Terminal, "build 中"),
        (2, PaneId::Rail, "explorer"),
        (3, PaneId::Diff, "changes"),
        (4, PaneId::Editor, multiline.as_str()),
        (5_000_000, PaneId::Editor, "after expiry"),
    ] {
        wb.set_pane_text(pane, text);
        let mut full = wb.clone();
        let _ = full.m3b_chrome_mut();
        wb.step_frame(time)?;
        assert_eq!(full.step_frame(time)?.dirty_panes, 4);
        assert!(
            wb.compositor().surface().pixels() == full.compositor().surface().pixels(),
            "{pane:?} at {time}"
        );
        assert_eq!(wb.hit_map(), full.hit_map());
        assert_eq!(wb.last_aria_snapshot(), full.last_aria_snapshot());
    }
    Ok(())
}

#[test]
fn partial_editor_paint_matches_full_paint_under_m3b_controls() -> Result<(), WorkbenchError> {
    let mut wb = workbench()?;
    wb.set_m3b_chrome(Some(WorkbenchM3bChrome::demo(wb.theme(), false)));
    wb.step_frame(0)?;
    wb.set_pane_text(PaneId::Editor, "edit");
    let frame = wb.step_frame(10)?;
    assert_eq!((frame.dirty_panes, frame.untouched_panes), (1, 3));
    let mut fresh = workbench()?;
    fresh.set_m3b_chrome(Some(WorkbenchM3bChrome::demo(fresh.theme(), false)));
    fresh.set_pane_text(PaneId::Editor, "edit");
    fresh.step_frame(10)?;
    assert_eq!(wb.fnv1a64(), fresh.fnv1a64());
    Ok(())
}

#[test]
fn hint_and_badge_follow_header_visibility() -> Result<(), WorkbenchError> {
    let mut wb = workbench()?;
    wb.step_frame(0)?;
    let hint = wb
        .canvas_turn0_hint_rect()
        .unwrap_or_else(|| panic!("hint missing"));
    let hint_hit = |wb: &PrangriWorkbench| wb.hit_map().hit_test(hint.x, hint.y, wb.overlays());
    assert!(hint_hit(&wb).is_some());
    check_editor_frame(&mut wb, 10)?;
    wb.open_fidelity_popover(Rect::new(200, 80, 230, 100))?;
    wb.step_frame(20)?;
    assert!(hint_hit(&wb).is_none());
    check_editor_frame(&mut wb, 30)?;
    assert!(wb.close_fidelity_popover());
    wb.step_frame(40)?;
    assert!(hint_hit(&wb).is_some());
    wb.dismiss_canvas_turn0_hint();
    wb.step_frame(50)?;
    assert!(hint_hit(&wb).is_none());

    wb.set_chrome_posture(ChromePosture::Pinned, false);
    wb.set_usage_snapshot(UsageSnapshot {
        prompt_tokens: 12,
        completion_tokens: 4,
        total_usd_micros: 123,
        task_usd_cap_micros: 10_000,
        breaker_state: "ok".into(),
    });
    wb.step_frame(60)?;
    assert_eq!(wb.last_aria_snapshot().nodes.len(), 1);
    check_editor_frame(&mut wb, 70)?;
    wb.set_chrome_posture(ChromePosture::Canvas, false);
    wb.step_frame(80)?;
    assert!(wb.last_aria_snapshot().nodes.is_empty());
    assert_eq!(wb.hit_map().len(), 4);
    check_editor_frame(&mut wb, 90)
}

#[test]
fn modal_keeps_background_inert_and_leaves_no_stale_entries() -> Result<(), WorkbenchError> {
    let mut wb = workbench()?;
    wb.set_m3b_chrome(Some(WorkbenchM3bChrome::demo(wb.theme(), false)));
    wb.step_frame(0)?;
    let aria = wb.last_aria_snapshot().clone();
    let hits = wb.hit_map().clone();
    wb.open_overlay(OverlayEntry {
        id: 7777,
        layer: OverlayLayer::SafetyModal,
        title: "Approval".to_owned(),
        bounds: Rect::new(200, 80, 230, 100),
        traps_focus: true,
    })?;
    wb.step_frame(10)?;
    check_editor_frame(&mut wb, 20)?;
    let snapshot = wb.last_aria_snapshot();
    assert!(snapshot.safety_modal_active);
    assert!(snapshot.nodes.iter().any(|n| n.id == M3B_TOGGLE_ID.0
        && n.flags.contains(A11yStateFlags::INERT)
        && !n.flags.contains(A11yStateFlags::FOCUSED)));
    assert!(
        wb.resolve_active_safety_modal(SafetyDecision::Deny)
            .is_some()
    );
    wb.step_frame(30)?;
    assert_eq!(wb.last_aria_snapshot(), &aria);
    assert_eq!(wb.hit_map(), &hits);
    Ok(())
}

#[test]
fn wide_custom_glyphs_can_cross_into_the_editor() -> Result<(), WorkbenchError> {
    use pn_core::{GlyphError, GlyphKey, GlyphMetrics, GlyphProvider};
    #[derive(Debug)]
    struct Wide;
    impl GlyphProvider for Wide {
        fn rasterize_into(
            &mut self,
            _: GlyphKey,
            dst: &mut [u8],
        ) -> Result<GlyphMetrics, GlyphError> {
            dst[..128].fill(255);
            Ok(GlyphMetrics {
                width: 128,
                height: 1,
                bearing_x: 0,
                bearing_y: 0,
                advance_q8: 8 << 8,
            })
        }
        fn clone_box(&self) -> Box<dyn GlyphProvider> {
            Box::new(Wide)
        }
    }
    let mut wb = workbench()?;
    wb.compositor_mut().set_glyph_provider(Box::new(Wide));
    wb.set_m3b_chrome(Some(WorkbenchM3bChrome::demo(wb.theme(), false)));
    wb.step_frame(0)?;
    wb.set_pane_text(PaneId::Editor, "edit");
    let mut full = wb.clone();
    let _ = full.m3b_chrome_mut();
    wb.step_frame(10)?;
    full.step_frame(10)?;
    assert!(wb.compositor().surface().pixels() == full.compositor().surface().pixels());
    Ok(())
}
