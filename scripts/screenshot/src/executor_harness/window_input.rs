use super::drag::perform_drag_by_labels;
use super::frame_progress::step_for_seconds;
use super::*;

impl Execution<'_> {
    pub(super) fn window_input(&mut self, action: &UiAction) -> Result<bool> {
        match action {
            UiAction::TypeText { text, wait_seconds } => self.type_text(text, *wait_seconds)?,
            UiAction::ResizeWindow {
                width,
                height,
                wait_seconds,
            } => self.resize_window(*width, *height, *wait_seconds)?,
            UiAction::DragByLabel {
                from_label,
                to_label,
                move_steps,
                hold_seconds,
                wait_seconds,
            } => self.drag_labels(
                from_label,
                to_label,
                *move_steps,
                *hold_seconds,
                *wait_seconds,
            )?,
            _ => bail!("invalid action for window_input"),
        }
        Ok(true)
    }

    fn type_text(&mut self, text: &str, wait: f64) -> Result<()> {
        self.harness
            .input_mut()
            .events
            .push(egui::Event::Text(text.to_string()));
        step_for_seconds(&mut self.harness, self.recording.as_mut(), wait)
    }
    fn resize_window(&mut self, width: u32, height: u32, wait: f64) -> Result<()> {
        anyhow::ensure!(
            width > 0 && height > 0,
            "screenshot viewport dimensions must be positive"
        );
        self.harness
            .set_size(egui::vec2(width as f32, height as f32));
        step_for_seconds(&mut self.harness, self.recording.as_mut(), wait)
    }
    fn drag_labels(
        &mut self,
        from: &str,
        to: &str,
        steps: Option<u32>,
        hold: Option<f64>,
        wait: f64,
    ) -> Result<()> {
        perform_drag_by_labels(
            &mut self.harness,
            self.recording.as_mut(),
            from,
            to,
            steps.unwrap_or(DEFAULT_POINTER_STEPS),
            hold.unwrap_or(0.0),
            wait,
        )
    }
}
