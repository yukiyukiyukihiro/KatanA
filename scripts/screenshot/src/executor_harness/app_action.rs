use super::video::maybe_capture_recording_frame;
use super::*;

impl Execution<'_> {
    pub(super) fn app_action(&mut self, other: &UiAction) -> Result<bool> {
        let Some(app_action) = map_app_action(other) else {
            bail!("action is not mapped to an application command");
        };
        self.harness.state_mut().trigger_action(app_action);
        self.step_after_app_action()?;
        Ok(true)
    }

    fn step_after_app_action(&mut self) -> Result<()> {
        let fps = self
            .recording
            .as_ref()
            .map(|r| r.fps)
            .unwrap_or(DEFAULT_CAPTURE_FPS);
        for _ in 0..fps {
            self.harness.step();
            maybe_capture_recording_frame(&mut self.harness, self.recording.as_mut())?;
        }
        Ok(())
    }
}

fn map_app_action(other: &UiAction) -> Option<AppAction> {
    Some(match other {
        UiAction::ToggleToc => AppAction::ToggleToc,
        UiAction::ToggleSplitView => AppAction::SetViewMode(katana_ui::app_state::ViewMode::Split),
        UiAction::ToggleSettings => AppAction::ToggleSettings,
        UiAction::ToggleExplorer => AppAction::ToggleExplorer,
        UiAction::ToggleSlideshow => AppAction::ToggleSlideshow,
        UiAction::ToggleStoryPanel => AppAction::ToggleStoryPanel,
        UiAction::ToggleExportPanel => AppAction::ToggleExportPanel,
        UiAction::OpenChangelog => AppAction::ShowReleaseNotes,
        UiAction::OpenHelpDemo => AppAction::OpenHelpDemo,
        UiAction::SelectNextTab => AppAction::SelectNextTab,
        UiAction::RefreshDocument => AppAction::RefreshDocument { is_manual: true },
        UiAction::ConfirmCurrentDiffReviewFile => AppAction::ConfirmCurrentDiffReviewFile,
        _ => return None,
    })
}
