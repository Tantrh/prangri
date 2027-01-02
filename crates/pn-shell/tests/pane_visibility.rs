//! Pane observers and keyboard focus follow the visible workbench layout.

use pn_core::WidgetId;
use pn_platform::{KeyAction, KeyChord};
use pn_sbc::{KeyEvent, PaneId, RiskTier, SbcThemeId, WorkspaceKind};
use pn_shell::{PrangriWorkbench, WorkbenchClickResult, WorkbenchError};

fn workbench(workspace: WorkspaceKind) -> Result<PrangriWorkbench, WorkbenchError> {
    let mut wb = PrangriWorkbench::new(
        800,
        360,
        SbcThemeId::PrangriDark,
        workspace,
        RiskTier::Low,
        false,
    )?;
    wb.dismiss_canvas_turn0_hint();
    Ok(wb)
}

fn check_layout(wb: &PrangriWorkbench) {
    let mut observers = wb.pane_epochs().clone();
    let mut scope = wb.focus_scope().clone();
    assert_eq!(observers.workspace(), wb.workspace());
    assert_eq!(scope.focused(), Some(WidgetId(wb.focused() as u64 + 1)));
    for pane in [PaneId::Rail, PaneId::Editor, PaneId::Diff, PaneId::Terminal] {
        let visible = wb.pane_rect(pane).is_some();
        assert_eq!(scope.focus(WidgetId(pane as u64 + 1)), visible, "{pane:?}");
        assert_eq!(
            observers.invalidate_pane(pane),
            usize::from(visible),
            "{pane:?}"
        );
    }
}

#[test]
fn initial_layout_observes_only_visible_panes() -> Result<(), WorkbenchError> {
    for (workspace, expected) in [(WorkspaceKind::IdeFull, 4), (WorkspaceKind::ThreadFirst, 2)] {
        let mut wb = workbench(workspace)?;
        assert_eq!(wb.step_frame(0)?.active_observers, expected);
        check_layout(&wb);
    }
    Ok(())
}

#[test]
fn hiding_the_focused_rail_moves_keyboard_focus_to_the_editor() -> Result<(), WorkbenchError> {
    let mut wb = workbench(WorkspaceKind::IdeFull)?;
    wb.step_frame(0)?;
    assert_eq!(
        wb.handle_pointer_click(24, 50),
        WorkbenchClickResult::PaneFocused(PaneId::Rail)
    );
    for step in 1..=6 {
        assert_eq!(
            wb.handle_key_chord(KeyChord::ctrl(KeyEvent::Char('b')), step),
            Some(KeyAction::ToggleRail)
        );
        let frame = wb.step_frame(step * 1000)?;
        assert_eq!(wb.focused(), PaneId::Editor);
        check_layout(&wb);
        assert_eq!(frame.active_observers, if step % 2 == 1 { 3 } else { 4 });
        assert_eq!(wb.pane_epochs().total_reclaimed(), step.div_ceil(2));
        for pane in [PaneId::Editor, PaneId::Diff, PaneId::Terminal] {
            assert_eq!(wb.pane_epochs().pane_epoch(pane), 1);
        }
    }
    Ok(())
}

#[test]
fn workspace_changes_respect_rail_visibility() -> Result<(), WorkbenchError> {
    let mut wb = workbench(WorkspaceKind::IdeFull)?;
    for step in 1..=6 {
        wb.handle_key_chord(KeyChord::ctrl(KeyEvent::Char('b')), step);
        wb.morph_workspace(WorkspaceKind::ThreadFirst);
        check_layout(&wb);
        assert_eq!(wb.pane_epochs().active_observer_count(), 2);
        wb.morph_workspace(WorkspaceKind::IdeFull);
        check_layout(&wb);
        assert_eq!(wb.pane_rect(PaneId::Rail).is_some(), step % 2 == 0);
    }
    Ok(())
}

#[test]
fn toggling_the_rail_in_thread_first_never_mounts_a_hidden_pane() -> Result<(), WorkbenchError> {
    let mut wb = workbench(WorkspaceKind::ThreadFirst)?;
    for step in 1..=4 {
        assert_eq!(
            wb.handle_key_chord(KeyChord::ctrl(KeyEvent::Char('b')), step),
            Some(KeyAction::ToggleRail)
        );
        check_layout(&wb);
        assert_eq!(wb.pane_epochs().total_reclaimed(), 0);
        assert_eq!(wb.pane_epochs().pane_epoch(PaneId::Rail), 1);
    }
    Ok(())
}
