use super::browser_open::open_url_and_wait_for_html_frame;
use super::document_frames::assert_document_frame;
use super::document_frames::wait_for_document_failure;
use super::document_frames::wait_for_document_frame;
use super::frame_progress::document_frame_identity;
use super::frame_progress::step_for_seconds;
use super::*;

impl Execution<'_> {
    pub(super) fn open_url(&mut self, action: &UiAction) -> Result<bool> {
        match action {
            UiAction::OpenUrl {
                url,
                timeout_seconds,
                expected_error_contains,
            } => self.open_direct_url(url, *timeout_seconds, expected_error_contains.as_deref())?,
            UiAction::OpenFixtureUrl {
                path,
                wait_seconds,
                expected_error_contains,
            } => self.open_fixture_url(path, *wait_seconds, expected_error_contains)?,
            other => return self.open_document_url(other),
        }
        Ok(true)
    }

    fn open_document_url(&mut self, action: &UiAction) -> Result<bool> {
        match action {
            UiAction::OpenFixtureDocumentUrl {
                path,
                timeout_seconds,
                expected_document_format,
                expected_document_item_count,
                expected_document_node_kind,
            } => self.open_fixture_document_url(
                path,
                *timeout_seconds,
                expected_document_format,
                *expected_document_item_count,
                expected_document_node_kind,
            )?,
            UiAction::OpenFixtureDocumentErrorUrl {
                path,
                timeout_seconds,
                expected_error_contains,
            } => self.open_fixture_document_error_url(
                path,
                *timeout_seconds,
                expected_error_contains,
            )?,
            _ => bail!("invalid action for open_url"),
        }
        Ok(true)
    }

    fn open_direct_url(&mut self, url: &str, timeout: f64, expected: Option<&str>) -> Result<()> {
        open_url_and_wait_for_html_frame(
            &mut self.harness,
            self.recording.as_mut(),
            url,
            timeout,
            expected,
        )
    }

    fn fixture_url(&self, path: &str) -> Result<String> {
        self.http_server
            .as_ref()
            .context("fixture.http_server is required")?
            .url(path)
    }

    fn open_fixture_url(&mut self, path: &str, wait: f64, expected: &Option<String>) -> Result<()> {
        let url = self.fixture_url(path)?;
        if let Some(expected) = expected {
            open_url_and_wait_for_html_frame(
                &mut self.harness,
                self.recording.as_mut(),
                &url,
                wait,
                Some(expected),
            )?;
            return Ok(());
        }
        self.harness
            .state_mut()
            .trigger_action(AppAction::OpenUrl(url));
        step_for_seconds(&mut self.harness, self.recording.as_mut(), wait)
    }

    fn open_fixture_document_url(
        &mut self,
        path: &str,
        timeout: f64,
        format: &str,
        count: usize,
        kind: &str,
    ) -> Result<()> {
        let url = self.fixture_url(path)?;
        let previous = document_frame_identity(&mut self.harness);
        let failure = self.harness.state_mut().document_failure_for_test();
        self.harness
            .state_mut()
            .trigger_action(AppAction::OpenUrl(url));
        let (_, frame) = wait_for_document_frame(
            &mut self.harness,
            self.recording.as_mut(),
            previous,
            failure,
            timeout,
        )?;
        assert_document_frame(Some(format), Some(count), Some(kind), &frame)
    }

    fn open_fixture_document_error_url(
        &mut self,
        path: &str,
        timeout: f64,
        expected: &str,
    ) -> Result<()> {
        let url = self.fixture_url(path)?;
        let failure = self.harness.state_mut().document_failure_for_test();
        self.harness
            .state_mut()
            .trigger_action(AppAction::OpenUrl(url));
        wait_for_document_failure(
            &mut self.harness,
            self.recording.as_mut(),
            failure.as_deref(),
            expected,
            timeout,
        )
    }
}
