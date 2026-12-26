mod diff_review_render;
mod diff_review_types;
mod helpers;
use crate::app_state::AppAction;
use crate::diff_review::{DiffReviewFile, DiffReviewState};
use crate::views::diff_viewer::{DiffViewer, DiffViewerAction};
use diff_review_types::ReviewViewState;
use eframe::egui;
use katana_platform::DiffViewMode;

const MODAL_INNER_MARGIN_I: i8 = 12;

pub(crate) struct DiffReviewModal<'a> {
    review: &'a mut DiffReviewState,
}

impl<'a> DiffReviewModal<'a> {
    pub(crate) fn new(review: &'a mut DiffReviewState) -> Self {
        Self { review }
    }

    pub(crate) fn show_in_tab(self, ui: &mut egui::Ui) -> Option<AppAction> {
        let file = self.review.current_file().cloned()?;
        let messages = crate::i18n::I18nOps::get().diff_review.clone();
        let mut mode = self.review.mode;
        let state = ReviewViewState::from_review(self.review, &file);
        let result = Self::render_tab(ui, &file, &messages, &state, &mut mode);
        self.review.mode = mode;
        if result.1 {
            self.review.move_previous();
        }
        if result.2 {
            self.review.move_next();
        }
        result.0
    }

    fn render_tab(
        ui: &mut egui::Ui,
        file: &DiffReviewFile,
        messages: &crate::i18n::DiffReviewMessages,
        state: &ReviewViewState,
        mode: &mut DiffViewMode,
    ) -> (Option<AppAction>, bool, bool) {
        egui::Frame::NONE
            .inner_margin(egui::Margin::same(MODAL_INNER_MARGIN_I))
            .show(ui, |ui| {
                Self::render_tab_body(ui, file, messages, state, mode)
            })
            .inner
    }

    pub(super) fn show_diff_viewer(
        ui: &mut egui::Ui,
        file: &DiffReviewFile,
        mode: DiffViewMode,
        display_path: Option<String>,
    ) -> Option<DiffViewerAction> {
        DiffViewer::new(file, mode, display_path).show(ui)
    }
}
