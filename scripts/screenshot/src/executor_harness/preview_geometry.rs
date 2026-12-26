use super::measurement::validate_name;
use super::viewport::physical_png_bounds;
use super::*;
use crate::request::Viewport;
use katana_ui::preview_pane::screenshot_test_hooks::{
    PreviewOverlayInspection, PreviewOverlayInspectionOps,
};
use serde_json::Value;

const KIND: &str = "preview geometry";

impl Execution<'_> {
    pub(super) fn record_preview_geometry(
        &mut self,
        s: &crate::request::RecordPreviewGeometryStep,
    ) -> Result<()> {
        self.prepare_measurement(&s.output_name, KIND)?;
        let (snapshot, measured) = self.preview_snapshot(s)?;
        self.save_measurement(
            KIND,
            &s.output_name,
            &snapshot,
            &measured,
            &s.expected_content_viewport,
            s.expected_scroll_y,
        )
    }

    fn preview_snapshot(
        &mut self,
        s: &crate::request::RecordPreviewGeometryStep,
    ) -> Result<(Value, super::measurement::MeasuredViewport)> {
        let (image, ui_pass_frame_nr) = self.capture_preview_pass()?;
        if let Some(output_name) = &s.full_screenshot_output_name {
            self.save_full_image(&image, output_name)?;
        }
        let measured = self.measure_viewport(KIND)?;
        let physical = checked_crop(measured.viewport, &image, &s.expected_content_viewport)?;
        let interaction_state = self.interaction_state(
            measured.viewport,
            ui_pass_frame_nr,
            s.require_clean_interaction_state,
        )?;
        let geometry = screenshot_geometry(
            measured.snapshot(),
            &image,
            physical,
            s.full_screenshot_output_name.as_deref(),
        );
        let snapshot = serde_json::json!({
            "schema_version": 1,
            "pixels_per_point": HARNESS_PIXELS_PER_POINT,
            "configured_font_size": self.harness.state().app_state_for_test().config.settings.settings().font.size,
            "require_clean_interaction_state": s.require_clean_interaction_state,
            "ui_pass_frame_nr": ui_pass_frame_nr,
            "interaction_state": interaction_state,
            "preview_geometry": geometry
        });
        Ok((snapshot, measured))
    }

    fn capture_preview_pass(&mut self) -> Result<(image::RgbaImage, u64)> {
        PreviewOverlayInspectionOps::reset(&self.harness.ctx);
        /* WHY: render()は最新出力だけをラスタライズするため、同一フレームで状態を採取する。 */
        self.harness.step();
        let ui_pass_frame_nr = self.harness.ctx.cumulative_frame_nr();
        PreviewOverlayInspectionOps::complete(&self.harness.ctx, ui_pass_frame_nr);
        let image = self
            .harness
            .render()
            .map_err(|error| anyhow::anyhow!("preview geometry render failed: {error}"))?;
        Ok((image, ui_pass_frame_nr))
    }

    fn save_full_image(&self, image: &image::RgbaImage, output_name: &str) -> Result<()> {
        validate_name(output_name, "preview geometry full_screenshot_output_name")?;
        let path = self.output_dir.join(format!("{output_name}.png"));
        image.save(&path).with_context(|| {
            format!(
                "failed to write preview geometry screenshot {}",
                path.display()
            )
        })?;
        println!("  preview geometry screenshot: {}", path.display());
        Ok(())
    }

    fn interaction_state(
        &self,
        viewport: egui::Rect,
        ui_pass_frame_nr: u64,
        require_clean: bool,
    ) -> Result<Value> {
        let pointer_position = self.harness.ctx.input(|input| input.pointer.hover_pos());
        let app_state = self.harness.state().app_state_for_test();
        let active_editor_line = app_state.scroll.active_editor_line;
        let hovered_preview_line_count = app_state.scroll.hovered_preview_lines.len();
        let overlays = PreviewOverlayInspectionOps::snapshot(&self.harness.ctx)
            .context("preview overlay inspection was not enabled for the captured UI pass")?;
        let pointer_inside_content =
            pointer_position.is_some_and(|position| viewport.contains(position));
        let interaction_state = interaction_json(
            pointer_position,
            pointer_inside_content,
            active_editor_line,
            hovered_preview_line_count,
            &overlays,
        );
        if require_clean {
            ensure!(
                !pointer_inside_content
                    && active_editor_line.is_none()
                    && hovered_preview_line_count == 0
                    && clean_overlay_pass(&overlays, ui_pass_frame_nr),
                "preview geometry capture contains interaction overlay state: {interaction_state}"
            );
        }
        Ok(interaction_state)
    }
}

fn clean_overlay_pass(overlays: &PreviewOverlayInspection, ui_pass_frame_nr: u64) -> bool {
    overlays.diagram_control_renders == 0
        && overlays.image_control_renders == 0
        && overlays.code_copy_control_renders == 0
        && overlays.active_markdown_ranges == 0
        && overlays.hovered_markdown_spans == 0
        && overlays.image_hover_background_renders == 0
        && overlays.local_image_hover_background_renders == 0
        && overlays.code_selection_renders == 0
        && overlays.markdown_section_renders > 0
        && overlays.completed_ui_frame_nr == Some(ui_pass_frame_nr)
}

fn interaction_json(
    pointer_position: Option<egui::Pos2>,
    pointer_inside_content: bool,
    active_editor_line: Option<usize>,
    hovered_preview_line_count: usize,
    overlays: &PreviewOverlayInspection,
) -> Value {
    serde_json::json!({"pointer_position": pointer_position.map(|position| serde_json::json!({ "x": position.x, "y": position.y })),
        "pointer_inside_content": pointer_inside_content,
        "active_editor_line": active_editor_line,
        "hovered_preview_line_count": hovered_preview_line_count,
        "diagram_control_renders": overlays.diagram_control_renders,
        "image_control_renders": overlays.image_control_renders,
        "code_copy_control_renders": overlays.code_copy_control_renders,
        "active_markdown_ranges": overlays.active_markdown_ranges,
        "hovered_markdown_spans": overlays.hovered_markdown_spans,
        "image_hover_background_renders": overlays.image_hover_background_renders,
        "local_image_hover_background_renders": overlays.local_image_hover_background_renders,
        "code_selection_renders": overlays.code_selection_renders ,
        "markdown_section_renders": overlays.markdown_section_renders ,
        "completed_ui_frame_nr": overlays.completed_ui_frame_nr
    })
}

fn checked_crop(
    viewport: egui::Rect,
    image: &image::RgbaImage,
    expected: &Viewport,
) -> Result<PngBounds> {
    let physical = physical_png_bounds(
        viewport,
        image.width(),
        image.height(),
        HARNESS_PIXELS_PER_POINT,
    )
    .context("preview geometry is outside the screenshot")?;
    let expected_physical_width = (expected.width as f32 * HARNESS_PIXELS_PER_POINT) as u32;
    let expected_physical_height = (expected.height as f32 * HARNESS_PIXELS_PER_POINT) as u32;
    ensure!(
        physical.width == expected_physical_width && physical.height == expected_physical_height,
        "preview geometry physical crop is clipped or scaled: actual={}x{}, expected={}x{}",
        physical.width,
        physical.height,
        expected_physical_width,
        expected_physical_height
    );
    Ok(physical)
}

fn screenshot_geometry(
    mut geometry: Value,
    image: &image::RgbaImage,
    physical: PngBounds,
    name: Option<&str>,
) -> Value {
    geometry["physical_crop"] = serde_json::json!({ "x": physical.x, "y": physical.y, "width": physical.width, "height": physical.height });
    geometry["full_screenshot"] = serde_json::json!({
        "output_name": name, "width": image.width(), "height": image.height()
    });
    geometry
}

#[cfg(test)]
mod tests;
