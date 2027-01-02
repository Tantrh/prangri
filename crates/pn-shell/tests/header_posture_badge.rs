//! Check the posture label in the desktop header.

use pn_core::{ChromePosture, DisplayOp, Rect};
use pn_sbc::{PaneId, RiskTier, SbcThemeId, WorkspaceKind, theme_swatches};
use pn_shell::{PrangriWorkbench, WorkbenchError};
use pn_widgets::UsageSnapshot;

fn workbench(width: u32, posture: ChromePosture) -> Result<PrangriWorkbench, WorkbenchError> {
    let mut wb = PrangriWorkbench::new(
        width,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )?;
    wb.dismiss_canvas_turn0_hint();
    wb.set_chrome_posture(posture, false);
    Ok(wb)
}

fn label_rect(wb: &PrangriWorkbench, label: &str) -> Option<Rect> {
    let text = wb.compositor().glyph_text();
    wb.last_display_ops().iter().find_map(|entry| {
        let DisplayOp::GlyphSlab {
            rect,
            glyph_offset,
            glyph_len,
            ..
        } = entry.op
        else {
            return None;
        };
        let start = glyph_offset as usize;
        (text.get(start..start + glyph_len as usize) == Some(label)).then_some(rect)
    })
}

#[test]
fn posture_and_usage_share_the_header() -> Result<(), Box<dyn std::error::Error>> {
    for posture in [ChromePosture::Pinned, ChromePosture::Quiet] {
        let mut wb = workbench(800, posture)?;
        wb.set_usage_snapshot(UsageSnapshot {
            prompt_tokens: 12,
            completion_tokens: 4,
            total_usd_micros: 123,
            task_usd_cap_micros: 10_000,
            breaker_state: "ok".into(),
        });
        wb.step_frame(0)?;
        let badge = label_rect(&wb, &wb.header_badge_text()).ok_or("Missing posture label")?;
        let usage = wb.usage_badge().ok_or("Missing usage badge")?;
        let usage_rect = label_rect(&wb, usage.label()).ok_or("Missing usage label")?;
        assert!(usage_rect.x + usage_rect.width as i32 <= badge.x);
        assert_eq!((badge.y, badge.height), (0, 16));
        assert_eq!(wb.pane_rect(PaneId::Editor).map(|rect| rect.y), Some(16));

        let [a, r, g, b] = theme_swatches(SbcThemeId::PrangriDark)
            .fg_primary
            .to_be_bytes();
        let x = badge.x as u32;
        let surface = wb.compositor().surface();
        assert!((0..16).any(|y| {
            (x..x + badge.width).any(|col| surface.get_pixel(col, y) == Some([r, g, b, a]))
        }));
    }
    Ok(())
}

#[test]
fn canvas_and_narrow_headers_omit_the_posture_label() -> Result<(), WorkbenchError> {
    for (width, posture) in [(800, ChromePosture::Canvas), (119, ChromePosture::Pinned)] {
        let mut wb = workbench(width, posture)?;
        wb.step_frame(0)?;
        assert!(
            !wb.compositor()
                .glyph_text()
                .contains(&wb.header_badge_text())
        );
    }
    Ok(())
}
