use crate::shell::TREE_ROW_HEIGHT;
use eframe::egui::{self, CursorIcon, os::OperatingSystem};

pub(super) struct EntryRow {
    pub(super) rect: egui::Rect,
    pub(super) response: egui::Response,
    pub(super) dragged: bool,
}

impl EntryRow {
    pub(super) fn allocate(ui: &mut egui::Ui) -> Self {
        let (rect, response) = ui.allocate_at_least(
            egui::vec2(ui.available_width(), TREE_ROW_HEIGHT),
            egui::Sense::click_and_drag(),
        );
        let dragged = ui.ctx().is_being_dragged(response.id);
        /* WHY: Windows では Grab も四方向の移動表示になるため、選択時は標準の矢印を保つ。 */
        let response = if dragged {
            response.on_hover_cursor(CursorIcon::Grabbing)
        } else if ui.ctx().os() == OperatingSystem::Windows {
            response
        } else {
            response.on_hover_cursor(CursorIcon::Grab)
        };
        Self {
            rect,
            response,
            dragged,
        }
    }
}
