use super::*;
use serde_json::Value;

const KIND: &str = "typography";

impl Execution<'_> {
    pub(super) fn record_typography(
        &mut self,
        s: &crate::request::RecordTypographyStep,
    ) -> Result<()> {
        self.prepare_measurement(&s.output_name, KIND)?;
        self.harness
            .render()
            .map_err(|error| anyhow::anyhow!("typography render failed: {error}"))?;
        let mut snapshot = katana_paint_metrics::PaintMetrics::capture(self.harness.output());
        validate_required_text(&snapshot, &s.required_text)?;
        self.include_anchors(&mut snapshot)?;
        self.include_accessibility(&mut snapshot, &s.required_text);
        let measured = self.measure_viewport(KIND)?;
        snapshot["preview_geometry"] = measured.snapshot();
        self.save_measurement(
            KIND,
            &s.output_name,
            &snapshot,
            &measured,
            &s.expected_content_viewport,
            s.expected_scroll_y,
        )
    }

    fn include_anchors(&self, snapshot: &mut Value) -> Result<()> {
        let anchors = self
            .harness
            .state()
            .preview_anchors_for_test()
            .context("typography capture requires an active preview")?;
        snapshot["source_anchors"] = serde_json::json!(anchors.iter().map(|(kind, lines, rect)| {
                    serde_json::json!({
                        "kind": kind,
                        "source_anchor_range_zero_based": [lines.start, lines.end],
                        "rect": { "x": rect.left(), "y": rect.top(), "width": rect.width(), "height": rect.height() }
                    })
                }).collect::<Vec<_>>());
        snapshot["configured_font_size"] = serde_json::json!(
            self.harness
                .state()
                .app_state_for_test()
                .config
                .settings
                .settings()
                .font
                .size
        );
        snapshot["schema_version"] = serde_json::json!(1);
        Ok(())
    }

    fn include_accessibility(&self, snapshot: &mut Value, labels: &[String]) {
        snapshot["accessibility_label_rects"] = serde_json::json!(labels.iter().map(|label| {
                    let rects = self.harness.query_all_by_label(label).map(|node| {
                        /* WHY: egui_kittest::Node::rectは既に論理ポイントで表現されている。 */
                        let rect = node.rect();
                        serde_json::json!({ "x": rect.left(), "y": rect.top(), "width": rect.width(), "height": rect.height() })
                    }).collect::<Vec<_>>();
                    serde_json::json!({ "label": label, "rects": rects })
                }).collect::<Vec<_>>());
    }
}

fn validate_required_text(snapshot: &Value, labels: &[String]) -> Result<()> {
    let texts = snapshot["text_shapes"]
        .as_array()
        .context("missing painted text shapes")?;
    for required in labels {
        ensure!(
            texts.iter().any(|text| text["text"]
                .as_str()
                .is_some_and(|text| text.contains(required))),
            "required typography text was not painted: {required:?}"
        );
    }
    Ok(())
}
