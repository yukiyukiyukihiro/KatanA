use super::document_frames::wait_for_document_surface_idle;
use super::*;
use crate::request::Viewport;
use serde_json::{Value, json};

pub(super) struct MeasuredViewport {
    pub(super) viewport: egui::Rect,
    scroll_y: f32,
    content_top_y: f32,
}

impl MeasuredViewport {
    pub(super) fn snapshot(&self) -> Value {
        let viewport = self.viewport;
        json!({
            "viewport": { "x": viewport.left(), "y": viewport.top(), "width": viewport.width(), "height": viewport.height() },
            "scroll_y": self.scroll_y,
            "content_top_y": self.content_top_y
        })
    }

    fn validate(&self, expected: &Viewport, expected_scroll: f32, kind: &str) -> Result<()> {
        const TOLERANCE: f32 = 0.01;
        ensure!(
            (self.viewport.width() - expected.width as f32).abs() <= TOLERANCE
                && (self.viewport.height() - expected.height as f32).abs() <= TOLERANCE,
            "{kind} content viewport mismatch: actual={:?}, expected={}x{}",
            self.viewport.size(),
            expected.width,
            expected.height
        );
        ensure!(
            (self.scroll_y - expected_scroll).abs() <= TOLERANCE,
            "{kind} scroll mismatch: actual={}, expected={expected_scroll}",
            self.scroll_y
        );
        Ok(())
    }
}

pub(super) fn validate_name(name: &str, field: &str) -> Result<()> {
    let mut components = Path::new(name).components();
    ensure!(
        matches!(components.next(), Some(Component::Normal(_))) && components.next().is_none(),
        "{field} must be a single file stem"
    );
    Ok(())
}

impl Execution<'_> {
    pub(super) fn prepare_measurement(&mut self, name: &str, kind: &str) -> Result<()> {
        validate_name(name, &format!("{kind} output_name"))?;
        self.harness.run();
        wait_for_document_surface_idle(
            &mut self.harness,
            self.recording.as_mut(),
            DOCUMENT_SCREENSHOT_SETTLE_TIMEOUT_SECONDS,
            &format!("{kind} frame"),
        )
    }

    pub(super) fn measure_viewport(&self, kind: &str) -> Result<MeasuredViewport> {
        let (viewport, scroll_y, content_top_y) = self
            .harness
            .state()
            .preview_geometry_for_test()
            .with_context(|| format!("{kind} requires rendered Markdown geometry"))?;
        Ok(MeasuredViewport {
            viewport,
            scroll_y,
            content_top_y,
        })
    }

    pub(super) fn save_measurement(
        &self,
        kind: &str,
        name: &str,
        snapshot: &Value,
        measured: &MeasuredViewport,
        expected: &Viewport,
        expected_scroll: f32,
    ) -> Result<()> {
        let path = self.output_dir.join(format!("{name}.json"));
        /* WHY: 期待値に合わない場合も、原因を調べるため実測値を残す。 */
        std::fs::write(&path, serde_json::to_vec_pretty(snapshot)?)
            .with_context(|| format!("failed to write {kind} snapshot {}", path.display()))?;
        println!("  {kind} snapshot: {}", path.display());
        measured.validate(expected, expected_scroll, kind)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_requires_a_single_file_name() {
        assert!(validate_name("capture", "output").is_ok());
        for invalid in ["", ".", "../other", "/root", "sub/file"] {
            assert!(validate_name(invalid, "output").is_err());
        }
    }

    #[test]
    fn both_dimensions_and_scroll_must_match_the_same_preview() {
        let mut sample = MeasuredViewport {
            viewport: egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 720.0)),
            scroll_y: 120.0,
            content_top_y: 45.0,
        };
        let expected = Viewport {
            width: 1280,
            height: 720,
        };
        assert!(sample.validate(&expected, 120.0, "test").is_ok());
        assert!(sample.validate(&expected, 0.0, "test").is_err());
        for size in [egui::vec2(1279.0, 720.0), egui::vec2(1280.0, 719.0)] {
            sample.viewport = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
            assert!(sample.validate(&expected, 120.0, "test").is_err());
        }
        let value = sample.snapshot();
        assert_eq!(value["viewport"]["height"], 719.0);
        assert_eq!(value["scroll_y"], 120.0);
        assert_eq!(value["content_top_y"], 45.0);
    }
}
