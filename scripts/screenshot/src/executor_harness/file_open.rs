use super::browser_open::assert_first_frame_latency;
use super::browser_open::wait_for_html_browser_frame;
use super::document_frames::assert_document_frame;
use super::document_frames::wait_for_document_frame;
use super::frame_progress::document_frame_identity;
use super::frame_progress::html_browser_frame_identity;
use super::image_readiness::validate_open_file_waits;
use super::image_readiness::wait_for_local_image_frame;
use super::video::maybe_capture_recording_frame;
use super::workspace::find_workspace_file;
use super::*;

impl Execution<'_> {
    pub(super) fn export_png(&mut self, s: &crate::request::ExportPngStep) -> Result<()> {
        /* WHY: 既存のアクティブ文書から内容とパスを取得して検証対象を固定する。 */
        let doc_info = self
            .harness
            .state_mut()
            .app_state_mut()
            .active_document()
            .map(|d| (d.buffer.clone(), d.path.clone()));
        let (source, doc_path) = doc_info.context("export_png requires an active document")?;
        let preset = katana_core::markdown::color_preset::DiagramColorPreset::current().clone();
        let out = self.output_dir.join(format!("{}.png", s.output_name));
        let export_input = katana_core::markdown::export::ExportInput {
            format: katana_core::markdown::export::ExportFormat::Png,
            markdown_source: source,
            source_path: doc_path,
            output_path: out.clone(),
            config: katana_core::markdown::export::ExportConfig::from_preset(&preset),
        };
        katana_core::markdown::export::ImageExporter
            .export(&export_input)
            .map_err(|e| anyhow::anyhow!("png export failed: {e}"))?;
        println!("  exported: {}", out.display());

        Ok(())
    }
    pub(super) fn open_file(&mut self, s: &crate::request::OpenFileStep) -> Result<()> {
        let path = self
            .harness
            .state_mut()
            .app_state_mut()
            .workspace
            .data
            .as_ref()
            .and_then(|ws| {
                find_workspace_file(
                    &ws.tree,
                    self.workspace_dir_for_lookup.as_deref(),
                    &s.file_name,
                )
            });
        let path = path.context(format!(
            "file {:?} not found in workspace tree",
            s.file_name
        ))?;
        self.open_file_path(s, path)?;

        Ok(())
    }

    fn open_file_path(&mut self, s: &crate::request::OpenFileStep, path: PathBuf) -> Result<()> {
        validate_open_file_waits(s)?;
        let previous_frame = html_browser_frame_identity(&mut self.harness);
        let previous_document_frame = document_frame_identity(&mut self.harness);
        let previous_document_failure = self.harness.state_mut().document_failure_for_test();
        self.harness
            .state_mut()
            .trigger_action(AppAction::SelectDocument(path.clone()));
        if s.needs_html_frame() {
            self.wait_for_html_file(s, previous_frame)?;
        } else if s.wait_for_document_frame {
            self.wait_for_document_file(s, previous_document_frame, previous_document_failure)?;
        } else if s.wait_for_local_image_texture {
            wait_for_local_image_frame(
                &mut self.harness,
                self.recording.as_mut(),
                &path,
                s.wait_seconds,
            )?;
        } else {
            self.wait_for_file_frames(s.wait_seconds)?;
        }
        Ok(())
    }

    fn wait_for_html_file(
        &mut self,
        s: &crate::request::OpenFileStep,
        previous: Option<HtmlBrowserFrameIdentity>,
    ) -> Result<()> {
        let elapsed = wait_for_html_browser_frame(
            &mut self.harness,
            self.recording.as_mut(),
            previous,
            s.wait_seconds,
        )?;
        assert_first_frame_latency("HTML browser", elapsed, s.max_first_frame_seconds)?;
        self.observed_frames.html = self.observed_frames.html.saturating_add(1);
        Ok(())
    }

    fn wait_for_document_file(
        &mut self,
        s: &crate::request::OpenFileStep,
        previous: Option<DocumentFrameIdentity>,
        failure: Option<String>,
    ) -> Result<()> {
        let (elapsed, frame) = wait_for_document_frame(
            &mut self.harness,
            self.recording.as_mut(),
            previous,
            failure,
            s.wait_seconds,
        )?;
        assert_first_frame_latency("document", elapsed, s.max_first_frame_seconds)?;
        assert_document_frame(
            s.expected_document_format.as_deref(),
            s.expected_document_item_count,
            s.expected_document_node_kind.as_deref(),
            &frame,
        )?;
        self.observed_frames.document = self.observed_frames.document.saturating_add(1);
        Ok(())
    }

    fn wait_for_file_frames(&mut self, seconds: f64) -> Result<()> {
        let fps = self
            .recording
            .as_ref()
            .map(|r| r.fps as f64)
            .unwrap_or(DEFAULT_CAPTURE_FPS as f64);
        let frames = ((seconds * fps) as usize).max(MINIMUM_WAIT_FRAMES);
        for _ in 0..frames {
            self.harness.step();
            maybe_capture_recording_frame(&mut self.harness, self.recording.as_mut())?;
        }
        Ok(())
    }
}
