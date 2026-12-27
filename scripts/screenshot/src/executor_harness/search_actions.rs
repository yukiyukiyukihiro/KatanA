use super::command_palette::run_command_palette;
use super::navigation::navigate_slideshow;
use super::navigation::select_theme_preset_in_settings;
use super::search::run_document_search;
use super::search::run_global_search;
use super::video::maybe_capture_recording_frame;
use super::*;

impl Execution<'_> {
    pub(super) fn search_actions(&mut self, action: &UiAction) -> Result<bool> {
        match action {
            UiAction::SetViewMode { mode } => self.set_view_mode(mode)?,
            UiAction::RunCommandPalette {
                query,
                katana_mode,
                execute_first,
                keystroke_delay_seconds,
                pause_after_seconds,
            } => self.run_palette(
                query,
                *katana_mode,
                *execute_first,
                *keystroke_delay_seconds,
                *pause_after_seconds,
            )?,
            UiAction::RunGlobalSearch {
                query,
                tab,
                keystroke_delay_seconds,
                pause_after_seconds,
            } => self.run_global(query, tab, *keystroke_delay_seconds, *pause_after_seconds)?,
            other => return self.document_controls(other),
        }
        Ok(true)
    }

    fn document_controls(&mut self, action: &UiAction) -> Result<bool> {
        match action {
            UiAction::RunDocumentSearch {
                query,
                next_count,
                keystroke_delay_seconds,
                pause_after_seconds,
            } => self.run_doc(
                query,
                *next_count,
                *keystroke_delay_seconds,
                *pause_after_seconds,
            )?,
            UiAction::SelectThemePresetInSettings { preset } => {
                select_theme_preset_in_settings(&mut self.harness, self.recording.as_mut(), preset)?
            }
            UiAction::SlideshowNavigate {
                direction,
                steps,
                wait_seconds,
            } => navigate_slideshow(
                &mut self.harness,
                self.recording.as_mut(),
                direction,
                *steps,
                *wait_seconds,
            )?,
            _ => bail!("invalid action for search_actions"),
        }
        Ok(true)
    }

    fn set_view_mode(&mut self, mode: &str) -> Result<()> {
        use katana_ui::app_state::ViewMode;
        let view_mode = match mode {
            "preview_only" => ViewMode::PreviewOnly,
            "code_only" => ViewMode::CodeOnly,
            "split" => ViewMode::Split,
            other => {
                println!("  WARNING: unknown view mode {other:?}, defaulting to preview_only");
                ViewMode::PreviewOnly
            }
        };
        self.harness
            .state_mut()
            .trigger_action(AppAction::SetViewMode(view_mode));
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

    fn run_palette(
        &mut self,
        query: &str,
        mode: bool,
        execute: bool,
        delay: Option<f64>,
        pause: Option<f64>,
    ) -> Result<()> {
        run_command_palette(
            &mut self.harness,
            self.recording.as_mut(),
            query,
            mode,
            execute,
            delay.unwrap_or(COMMAND_KEYSTROKE_DELAY_SECONDS),
            pause.unwrap_or(SEARCH_RESULT_SETTLE_SECONDS),
        )
    }
    fn run_global(
        &mut self,
        query: &str,
        tab: &str,
        delay: Option<f64>,
        pause: Option<f64>,
    ) -> Result<()> {
        run_global_search(
            &mut self.harness,
            self.recording.as_mut(),
            query,
            tab,
            delay.unwrap_or(DEFAULT_KEYSTROKE_DELAY_SECONDS),
            pause.unwrap_or(GLOBAL_SEARCH_PAUSE_SECONDS),
        )
    }
    fn run_doc(
        &mut self,
        query: &str,
        count: Option<u32>,
        delay: Option<f64>,
        pause: Option<f64>,
    ) -> Result<()> {
        run_document_search(
            &mut self.harness,
            self.recording.as_mut(),
            query,
            count.unwrap_or(0),
            delay.unwrap_or(DEFAULT_KEYSTROKE_DELAY_SECONDS),
            pause.unwrap_or(DOCUMENT_SEARCH_PAUSE_SECONDS),
        )
    }
}
