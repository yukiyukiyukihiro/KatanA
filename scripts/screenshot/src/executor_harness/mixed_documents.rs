use super::browser_open::wait_for_html_browser_frame;
use super::document_frames::assert_document_frame;
use super::document_frames::wait_for_document_frame;
use super::frame_progress::document_frame_identity;
use super::frame_progress::html_browser_frame_identity;
use super::lifecycle::close_active_document_and_wait_for_idle;
use super::workspace::find_workspace_file;
use super::*;

struct MixedCycle<'a> {
    html: &'a str,
    document: &'a str,
    count: u32,
    html_timeout: f64,
    document_timeout: f64,
    close_timeout: f64,
    format: &'a str,
    item_count: usize,
    node_kind: &'a str,
}

impl<'a> TryFrom<&'a UiAction> for MixedCycle<'a> {
    type Error = anyhow::Error;
    fn try_from(action: &'a UiAction) -> Result<Self> {
        let UiAction::RunMixedDocumentCycles {
            html_file_name,
            document_file_name,
            cycles,
            html_timeout_seconds,
            document_timeout_seconds,
            close_timeout_seconds,
            expected_document_format,
            expected_document_item_count,
            expected_document_node_kind,
        } = action
        else {
            bail!("invalid action for mixed_documents")
        };
        ensure!(*cycles > 0, "mixed document cycle count must be positive");
        Ok(Self {
            html: html_file_name,
            document: document_file_name,
            count: *cycles,
            html_timeout: *html_timeout_seconds,
            document_timeout: *document_timeout_seconds,
            close_timeout: *close_timeout_seconds,
            format: expected_document_format,
            item_count: *expected_document_item_count,
            node_kind: expected_document_node_kind,
        })
    }
}

impl Execution<'_> {
    pub(super) fn mixed_documents(&mut self, action: &UiAction) -> Result<bool> {
        let plan = MixedCycle::try_from(action)?;
        let (html, document) = self.mixed_document_paths(plan.html, plan.document)?;
        for cycle in 1..=plan.count {
            self.run_mixed_html_cycle(&html, plan.html_timeout, plan.close_timeout, cycle)?;
            self.run_mixed_document_cycle(&document, &plan, cycle)?;
            println!("  mixed document cycle {cycle}/{} completed", plan.count);
        }
        Ok(true)
    }

    fn mixed_document_paths(
        &mut self,
        html: &str,
        document: &str,
    ) -> Result<(std::path::PathBuf, std::path::PathBuf)> {
        let state = self.harness.state_mut().app_state_mut();
        let workspace = state
            .workspace
            .data
            .as_ref()
            .context("mixed document cycles require an open workspace")?;
        let html_path = find_workspace_file(
            &workspace.tree,
            self.workspace_dir_for_lookup.as_deref(),
            html,
        )
        .with_context(|| format!("HTML cycle file {html:?} was not found"))?;
        let document_path = find_workspace_file(
            &workspace.tree,
            self.workspace_dir_for_lookup.as_deref(),
            document,
        )
        .with_context(|| format!("document cycle file {document:?} was not found"))?;
        Ok((html_path, document_path))
    }

    fn run_mixed_html_cycle(
        &mut self,
        path: &std::path::Path,
        timeout: f64,
        close_timeout: f64,
        cycle: u32,
    ) -> Result<()> {
        let previous = html_browser_frame_identity(&mut self.harness);
        self.harness
            .state_mut()
            .trigger_action(AppAction::SelectDocument(path.to_path_buf()));
        wait_for_html_browser_frame(
            &mut self.harness,
            self.recording.as_mut(),
            previous,
            timeout,
        )?;
        self.observed_frames.html = self.observed_frames.html.saturating_add(1);
        close_active_document_and_wait_for_idle(
            &mut self.harness,
            self.recording.as_mut(),
            close_timeout,
            &format!("mixed cycle {cycle} HTML close"),
        )
    }

    fn run_mixed_document_cycle(
        &mut self,
        path: &std::path::Path,
        plan: &MixedCycle<'_>,
        cycle: u32,
    ) -> Result<()> {
        let previous = document_frame_identity(&mut self.harness);
        let failure = self.harness.state_mut().document_failure_for_test();
        self.harness
            .state_mut()
            .trigger_action(AppAction::SelectDocument(path.to_path_buf()));
        let (_, frame) = wait_for_document_frame(
            &mut self.harness,
            self.recording.as_mut(),
            previous,
            failure,
            plan.document_timeout,
        )?;
        assert_document_frame(
            Some(plan.format),
            Some(plan.item_count),
            Some(plan.node_kind),
            &frame,
        )?;
        self.observed_frames.document = self.observed_frames.document.saturating_add(1);
        close_active_document_and_wait_for_idle(
            &mut self.harness,
            self.recording.as_mut(),
            plan.close_timeout,
            &format!("mixed cycle {cycle} document close"),
        )
    }
}
