use super::browser_frames::click_at_and_wait_for_html_frame;
use super::browser_frames::html_viewport_fraction_position;
use super::frame_progress::step_for_seconds;
use super::input::click_at;
use super::navigation::assert_node_bounds;
use super::navigation::click_node;
use super::*;

const BOUNDS_COMPONENTS: usize = 4;

impl Execution<'_> {
    pub(super) fn pointer_actions(&mut self, action: &UiAction) -> Result<bool> {
        match action {
            UiAction::ClickNode {
                label,
                button,
                wait_seconds,
                expected_bounds,
            } => self.click_node_action(label, *button, *wait_seconds, expected_bounds.as_ref())?,
            UiAction::HoverAt { x, y, wait_seconds } => self.hover_action(*x, *y, *wait_seconds)?,
            UiAction::ClickAt {
                x,
                y,
                button,
                wait_seconds,
                wait_for_html_frame,
            } => self.click_position_action(
                egui::pos2(*x, *y),
                *button,
                *wait_seconds,
                *wait_for_html_frame,
            )?,
            other => return self.click_html_viewport(other),
        }
        Ok(true)
    }

    fn click_html_viewport(&mut self, action: &UiAction) -> Result<bool> {
        match action {
            UiAction::ClickHtmlViewportFraction {
                x_fraction,
                y_fraction,
                button,
                wait_seconds,
                wait_for_html_frame,
            } => self.click_fraction_action(
                *x_fraction,
                *y_fraction,
                *button,
                *wait_seconds,
                *wait_for_html_frame,
            )?,
            _ => bail!("invalid action for pointer_actions"),
        }
        Ok(true)
    }

    fn click_node_action(
        &mut self,
        label: &str,
        button: ClickButton,
        wait: f64,
        bounds: Option<&[f32; BOUNDS_COMPONENTS]>,
    ) -> Result<()> {
        if let Some(bounds) = bounds {
            assert_node_bounds(
                self.harness.get_by_label(label).rect(),
                self.harness.ctx.viewport_rect(),
                *bounds,
            )?;
        }
        click_node(&mut self.harness, label, button);
        step_for_seconds(&mut self.harness, self.recording.as_mut(), wait)
    }

    fn hover_action(&mut self, x: f32, y: f32, wait: f64) -> Result<()> {
        self.harness.hover_at(egui::pos2(x, y));
        step_for_seconds(&mut self.harness, self.recording.as_mut(), wait)
    }

    fn click_position_action(
        &mut self,
        position: egui::Pos2,
        button: ClickButton,
        wait: f64,
        wait_for_html: bool,
    ) -> Result<()> {
        if wait_for_html {
            click_at_and_wait_for_html_frame(
                &mut self.harness,
                self.recording.as_mut(),
                position,
                button,
                wait,
            )
        } else {
            click_at(&mut self.harness, position, button);
            step_for_seconds(&mut self.harness, self.recording.as_mut(), wait)
        }
    }

    fn click_fraction_action(
        &mut self,
        x: f32,
        y: f32,
        button: ClickButton,
        wait: f64,
        wait_for_html: bool,
    ) -> Result<()> {
        let position = html_viewport_fraction_position(&mut self.harness, x, y)?;
        self.click_position_action(position, button, wait, wait_for_html)
    }
}
