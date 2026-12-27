use super::workspace::parse_settings_tab;
use super::*;

impl Execution<'_> {
    pub(super) fn settings(&mut self, action: &UiAction) -> Result<bool> {
        match action {
            UiAction::OpenSettingsTab { tab } => self.open_settings_tab(tab)?,
            UiAction::ForceOpenAccordion { id } => self.open_accordion(id)?,
            UiAction::OpenIconsAdvancedPanel => self.open_icons_panel()?,
            UiAction::ScrollDown { amount } => self.scroll_down(*amount)?,
            UiAction::SetScrollOffset { y, .. } => self.set_scroll_offset(*y)?,
            UiAction::OpenFirstChangelogSection => {
                self.open_accordion(katana_ui::about_info::APP_VERSION)?
            }
            _ => bail!("invalid action for settings"),
        }
        Ok(true)
    }

    fn step_recorded_frames(&mut self, frames: u32) -> Result<()> {
        for _ in 0..frames {
            self.harness.step();
            super::video::maybe_capture_recording_frame(
                &mut self.harness,
                self.recording.as_mut(),
            )?;
        }
        Ok(())
    }

    fn open_settings_tab(&mut self, tab: &str) -> Result<()> {
        if !self
            .harness
            .state_mut()
            .app_state_mut()
            .layout
            .show_settings
        {
            self.harness
                .state_mut()
                .trigger_action(AppAction::ToggleSettings);
        }
        self.step_recorded_frames(SETTINGS_SETTLE_FRAMES)?;
        let (settings_tab, settings_section) = parse_settings_tab(tab);
        let config = &mut self.harness.state_mut().app_state_mut().config;
        config.active_settings_tab = settings_tab;
        config.active_settings_section = settings_section;
        let fps = self
            .recording
            .as_ref()
            .map(|r| r.fps)
            .unwrap_or(DEFAULT_CAPTURE_FPS);
        self.step_recorded_frames(fps)
    }

    fn open_accordion(&mut self, id: &str) -> Result<()> {
        let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(
            &self.harness.ctx,
            egui::Id::unique(id),
            false,
        );
        state.set_open(true);
        state.store(&self.harness.ctx);
        let fps = self
            .recording
            .as_ref()
            .map(|r| r.fps)
            .unwrap_or(DEFAULT_CAPTURE_FPS);
        self.step_recorded_frames(fps)
    }

    fn open_icons_panel(&mut self) -> Result<()> {
        self.harness.ctx.data_mut(|data| {
            data.insert_temp(egui::Id::unique("icons_advanced_is_open"), true);
        });
        let fps = self
            .recording
            .as_ref()
            .map(|r| r.fps)
            .unwrap_or(DEFAULT_CAPTURE_FPS);
        self.step_recorded_frames(fps)
    }

    fn scroll_down(&mut self, amount: f32) -> Result<()> {
        self.push_scroll_event(amount);
        let fps = self
            .recording
            .as_ref()
            .map(|r| r.fps)
            .unwrap_or(DEFAULT_CAPTURE_FPS);
        self.step_recorded_frames(fps)
    }

    fn set_scroll_offset(&mut self, y: f32) -> Result<()> {
        const BATCH: f32 = 200.0;
        let mut remaining = y;
        while remaining > 0.0 {
            let delta = remaining.min(BATCH);
            remaining -= delta;
            self.push_scroll_event(-delta);
            self.step_recorded_frames(SETTINGS_SETTLE_FRAMES)?;
        }
        Ok(())
    }

    fn push_scroll_event(&mut self, amount: f32) {
        let viewport = self.harness.ctx.viewport_rect();
        let pos = egui::pos2(viewport.center().x, viewport.center().y);
        self.harness
            .input_mut()
            .events
            .push(egui::Event::PointerMoved(pos));
        self.harness
            .input_mut()
            .events
            .push(egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::Vec2::new(0.0, amount),
                modifiers: egui::Modifiers::NONE,
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Unknown,
            });
    }
}
