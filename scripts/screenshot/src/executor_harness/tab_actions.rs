use super::frame_progress::step_for_seconds;
use super::lifecycle::close_active_document_and_wait_for_idle;
use super::lifecycle::close_all_documents_and_wait_for_idle;
use super::*;

impl Execution<'_> {
    pub(super) fn tab_actions(&mut self, action: &UiAction) -> Result<bool> {
        match action {
            UiAction::SelectDemoTab { file_name } => self.select_demo_tab(file_name)?,
            UiAction::OpenProblemsPanel => self.open_problems_panel()?,
            UiAction::CloseSearchModal => self.close_search_modal()?,
            UiAction::CloseDocSearch => self.close_doc_search()?,
            UiAction::CloseActiveDocument { wait_seconds } => {
                self.close_active_document(*wait_seconds)?
            }
            UiAction::CloseAllDocuments { wait_seconds } => {
                self.close_all_documents(*wait_seconds)?
            }
            _ => bail!("invalid action for tab_actions"),
        }
        Ok(true)
    }

    fn select_demo_tab(&mut self, file_name: &str) -> Result<()> {
        let path = PathBuf::from(format!("Katana://Demo/{file_name}"));
        let is_open = self
            .harness
            .state_mut()
            .app_state_mut()
            .document
            .open_documents
            .iter()
            .any(|doc| doc.path == path);
        ensure!(
            is_open,
            "demo tab {:?} is not open; call open_help_demo before select_demo_tab",
            file_name
        );
        self.harness
            .state_mut()
            .trigger_action(AppAction::SelectDocument(path));
        step_for_seconds(
            &mut self.harness,
            self.recording.as_mut(),
            DEMO_TAB_SETTLE_SECONDS,
        )
    }

    fn open_problems_panel(&mut self) -> Result<()> {
        self.harness
            .state_mut()
            .app_state_mut()
            .diagnostics
            .is_panel_open = true;
        step_for_seconds(
            &mut self.harness,
            self.recording.as_mut(),
            DEMO_TAB_SETTLE_SECONDS,
        )
    }

    fn close_search_modal(&mut self) -> Result<()> {
        self.harness
            .state_mut()
            .app_state_mut()
            .layout
            .show_search_modal = false;
        step_for_seconds(
            &mut self.harness,
            self.recording.as_mut(),
            TAB_SETTLE_SECONDS,
        )
    }

    fn close_doc_search(&mut self) -> Result<()> {
        self.harness
            .state_mut()
            .app_state_mut()
            .search
            .doc_search_open = false;
        step_for_seconds(
            &mut self.harness,
            self.recording.as_mut(),
            TAB_SETTLE_SECONDS,
        )
    }

    fn close_active_document(&mut self, wait_seconds: f64) -> Result<()> {
        close_active_document_and_wait_for_idle(
            &mut self.harness,
            self.recording.as_mut(),
            wait_seconds,
            "close_active_document",
        )?;
        self.memory_observer
            .observe(self.step_index, "close_active_document")
    }

    fn close_all_documents(&mut self, wait_seconds: f64) -> Result<()> {
        close_all_documents_and_wait_for_idle(
            &mut self.harness,
            self.recording.as_mut(),
            wait_seconds,
        )?;
        self.memory_observer
            .observe(self.step_index, "close_all_documents")
    }
}
