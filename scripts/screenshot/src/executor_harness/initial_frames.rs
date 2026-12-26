use super::video::maybe_capture_recording_frame;
use super::workspace::first_file_in_tree;
use super::workspace::sleep_frame;
use super::*;

impl Execution<'_> {
    pub(super) fn launch(&mut self, s: &crate::request::LaunchStep) -> Result<()> {
        let fps = self
            .recording
            .as_ref()
            .map(|r| r.fps as f64)
            .unwrap_or(DEFAULT_CAPTURE_FPS as f64);
        let frames = ((s.wait_seconds * fps) as usize).max(MINIMUM_WAIT_FRAMES);
        self.step_frames(frames)?;
        self.wait_for_workspace_loading()?;
        self.select_first_file_if_needed()?;

        Ok(())
    }

    fn step_frames(&mut self, frames: usize) -> Result<()> {
        for _ in 0..frames {
            self.harness.step();
            maybe_capture_recording_frame(&mut self.harness, self.recording.as_mut())?;
        }
        Ok(())
    }

    fn wait_for_workspace_loading(&mut self) -> Result<()> {
        for _ in 0..DOCUMENT_READY_POLL_LIMIT {
            self.step_frames(1)?;
            if !self
                .harness
                .state_mut()
                .app_state_mut()
                .workspace
                .is_loading
            {
                break;
            }
        }
        Ok(())
    }

    fn select_first_file_if_needed(&mut self) -> Result<()> {
        /* WHY: 文書未指定のfixtureでもエディタを検証可能な状態にする。 */
        let first = self
            .auto_select_first_file
            .then(|| {
                self.harness
                    .state_mut()
                    .app_state_mut()
                    .workspace
                    .data
                    .as_ref()
                    .and_then(|ws| first_file_in_tree(&ws.tree))
            })
            .flatten();
        if let Some(path) = first {
            self.harness
                .state_mut()
                .trigger_action(AppAction::SelectDocument(path));
            let fps = self
                .recording
                .as_ref()
                .map(|r| r.fps)
                .unwrap_or(DEFAULT_CAPTURE_FPS);
            self.step_frames(fps as usize)?;
        }
        Ok(())
    }
    pub(super) fn wait(&mut self, s: &crate::request::WaitStep) -> Result<()> {
        /* WHY: 非同期処理の完了を実時間とeguiフレームの両方で待つ。 */
        let fps = self
            .recording
            .as_ref()
            .map(|r| r.fps as f64)
            .unwrap_or(DEFAULT_CAPTURE_FPS as f64);
        let frames = ((s.seconds * fps) as usize).max(1);
        for _ in 0..frames {
            self.harness.step();
            maybe_capture_recording_frame(&mut self.harness, self.recording.as_mut())?;
            sleep_frame(fps);
        }

        Ok(())
    }
}
