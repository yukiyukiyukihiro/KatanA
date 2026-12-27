use super::entry_row::EntryRow;
use crate::shell_ui::TreeRenderContext;
use eframe::egui;

pub(crate) struct FileEntryNode<'a, 'b, 'c> {
    pub entry: &'a katana_core::workspace::TreeEntry,
    pub path: &'a std::path::Path,
    pub ctx: &'a mut TreeRenderContext<'b, 'c>,
}

impl<'a, 'b, 'c> FileEntryNode<'a, 'b, 'c> {
    pub fn new(
        entry: &'a katana_core::workspace::TreeEntry,
        path: &'a std::path::Path,
        ctx: &'a mut TreeRenderContext<'b, 'c>,
    ) -> Self {
        Self { entry, path, ctx }
    }

    pub fn show(mut self, ui: &mut egui::Ui) {
        let name = self.name();
        let accessible_label = format!("file {}", name);

        let is_active = self.ctx.active_path.is_some_and(|ap| ap == self.path);

        let text_color = if is_active {
            ui.visuals().widgets.active.fg_stroke.color
        } else {
            ui.visuals().text_color()
        };
        let row = EntryRow::allocate(ui);
        let icon = self.icon();
        let drag_target_dir = self.drag(ui, &row, icon, accessible_label);
        if ui.is_rect_visible(row.rect) {
            crate::views::panels::explorer::file_entry_paint::FileEntryPaintOps::paint_background(
                ui,
                row.rect,
                row.dragged,
                is_active,
            );
            crate::views::panels::explorer::file_entry_paint::FileEntryPaintOps::paint_row_content(
                ui, row.rect, self.ctx, name, icon, text_color, is_active,
            );
        }

        self.interact(&row.response);
        self.paint_target(ui, &row, drag_target_dir);
    }
    fn name(&self) -> String {
        let path = self.path;
        if self.ctx.is_flat_view {
            crate::shell_logic::ShellLogicOps::relative_full_path(path, self.ctx.ws_root)
        } else {
            path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("?")
                .to_string()
        }
    }
    fn icon(&self) -> crate::icon::Icon {
        let entry = self.entry;
        if entry.is_markdown() {
            crate::icon::Icon::Markdown
        } else if entry.is_image() {
            crate::icon::Icon::Image
        } else {
            crate::icon::Icon::Document
        }
    }
    fn drag(
        &self,
        ui: &mut egui::Ui,
        row: &EntryRow,
        icon: crate::icon::Icon,
        accessible_label: String,
    ) -> Option<std::path::PathBuf> {
        let path = self.path;
        let resp = &row.response;
        let drag_target_dir =
            egui::DragAndDrop::payload::<std::path::PathBuf>(ui.ctx()).and_then(|source_path| {
                crate::views::panels::explorer::drag::ExplorerDragUi::resolve_drop_target_dir(
                    source_path.as_path(),
                    path,
                    false,
                )
            });
        if resp.drag_started() {
            resp.dnd_set_drag_payload(path.to_path_buf());
        }
        resp.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &accessible_label)
        });
        if resp.drag_started() || row.dragged {
            crate::views::panels::explorer::drag::ExplorerDragUi::render_drag_ghost(
                ui,
                path,
                false,
                row.rect,
                self.ctx.ws_root,
                icon,
            );
        }

        drag_target_dir
    }
    fn interact(&mut self, resp: &egui::Response) {
        let entry = self.entry;
        let path = self.path;
        let ctx = &mut *self.ctx;
        if !ctx.disable_context_menu {
            resp.context_menu(|ui| {
                crate::views::panels::tree::TreeContextMenu::new(
                    path,
                    false,
                    None,
                    Some(entry),
                    ctx,
                )
                .show(ui);
            });
        }

        crate::views::panels::explorer::drag::ExplorerDragUi::apply_row_drop(
            resp, ctx.action, false, path,
        );

        if resp.clicked() {
            *ctx.action = crate::app_state::AppAction::SelectDocument(path.to_path_buf());
        }
    }
    fn paint_target(
        &self,
        ui: &mut egui::Ui,
        row: &EntryRow,
        drag_target_dir: Option<std::path::PathBuf>,
    ) {
        if !ui.is_rect_visible(row.rect) {
            return;
        }

        if let Some(target_dir) = drag_target_dir {
            crate::views::panels::explorer::file_entry_paint::FileEntryPaintOps::paint_drop_target(
                ui,
                row.rect,
                &target_dir,
                self.ctx,
                &row.response,
                row.dragged,
            );
        }
    }
}
