use super::side_panels::PreviewSidePanels;
use super::{DocumentOperation, PreviewMenu, PreviewMenuAvailability};

#[derive(Clone, Copy)]
pub(super) struct SidebarAvailability {
    pub(super) toc: bool,
    pub(super) refresh: bool,
    pub(super) search: bool,
    pub(super) export: bool,
    pub(super) story: bool,
    pub(super) tools: bool,
    pub(super) info: bool,
    pub(super) slideshow: bool,
}

impl PreviewSidePanels<'_> {
    pub(super) fn sidebar_availability(&mut self) -> SidebarAvailability {
        let settings = PreviewMenuAvailability::settings_for_app(self.app);
        let allows = |menu| settings.allows(DocumentOperation::PreviewMenu(menu));
        SidebarAvailability {
            toc: allows(PreviewMenu::Toc),
            refresh: allows(PreviewMenu::Refresh),
            search: allows(PreviewMenu::Search),
            export: allows(PreviewMenu::Export),
            story: allows(PreviewMenu::Story),
            tools: allows(PreviewMenu::Tools),
            slideshow: allows(PreviewMenu::Slideshow),
            info: allows(PreviewMenu::Info),
        }
    }
}
