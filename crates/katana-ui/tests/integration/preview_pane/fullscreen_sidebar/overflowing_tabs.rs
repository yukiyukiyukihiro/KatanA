use super::*;
use std::fs;
use std::path::PathBuf;

const HTML_INDEX: usize = 10;
const WINDOW_SIZE: egui::Vec2 = egui::vec2(1920.0, 1073.0);

#[derive(serde::Deserialize)]
struct Session {
    workspaces: [String; 3],
    documents: [String; 13],
}

fn open_session(root: &Path, tabs: Vec<PathBuf>, session: &Session) -> Window {
    let mut h = setup_harness();
    let preset = katana_core::markdown::color_preset::DiagramColorPreset::current();
    katana_ui::font_loader::SystemFontLoader::setup_fonts(&h.ctx, preset, None, None);
    katana_ui::svg_loader::KatanaSvgLoader::install(&h.ctx);
    egui_extras::install_image_loaders(&h.ctx);
    katana_ui::IconRegistry::install(&h.ctx);
    h.set_size(WINDOW_SIZE);
    let state = h.state_mut().app_state_mut();
    let settings = state.config.settings.settings_mut();
    settings.workspace.open_workspace_in_tabs = true;
    settings.workspace.restore_session = true;
    settings.workspace.last_workspace = Some(root.display().to_string());
    settings.workspace.open_tabs = tabs.iter().map(|p| p.display().to_string()).collect();
    settings.workspace.active_tab_idx = Some(HTML_INDEX);
    settings.layout.explorer_default_visible = false;
    let global = state.global_workspace.state_mut();
    for name in &session.workspaces[..2] {
        let dir = root.parent().unwrap().join(name);
        fs::create_dir(&dir).unwrap();
        global.open_workspace_tabs.push(dir.display().to_string());
    }
    state.layout.show_explorer = false;
    h.state_mut()
        .trigger_action(AppAction::OpenWorkspace(root.to_owned()));
    wait_for_workspace_load(&mut h);
    h.run_steps(5);
    let state = h.state().app_state_for_test();
    assert_eq!(state.global_workspace.state().open_workspace_tabs.len(), 3);
    assert_eq!(state.document.open_documents.len(), tabs.len());
    assert_eq!(state.active_document().unwrap().path, tabs[HTML_INDEX]);
    assert!(!state.layout.show_explorer);
    h
}

fn restore_documents(dir: &Path) -> Window {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/screenshot/fixtures");
    let fixture = fixtures.join("v0-22-55-document-tabs");
    let session: Session =
        serde_json::from_slice(&fs::read(fixture.join("session.json")).unwrap()).unwrap();
    let root = dir.join(&session.workspaces[2]);
    fs::create_dir(&root).unwrap();
    let docs = session
        .documents
        .iter()
        .map(|name| {
            let file = root.join(name);
            let ext = file.extension().unwrap().to_str().unwrap();
            match ext {
                "html" => {
                    fs::copy(fixture.join("preview.html"), &file).unwrap();
                }
                "png" => {
                    fs::copy(fixtures.join("v0-22-34-light-image-controls.png"), &file).unwrap();
                }
                _ => {
                    fs::copy(
                        fixtures.join(format!("v0-22-38-multi-format/representative.{ext}")),
                        &file,
                    )
                    .unwrap();
                }
            }
            file
        })
        .collect();
    open_session(&root, docs, &session)
}

fn assert_controls(h: &Window) -> (Pos2, Pos2) {
    let labels = I18nOps::get();
    let shortcut = katana_ui::os_command::OsCommandOps::get("search_tab");
    let search = format!("{} ({shortcut})", labels.search.doc_search_title);
    for label in [
        &labels.action.toggle_toc,
        &labels.action.refresh_document,
        &search,
        &labels.menu.export,
        &labels.menu.view,
        &labels.preview.slideshow_settings,
        &labels.meta_info.title,
    ] {
        button(h, label);
    }
    let nav = |label: &str| {
        let b = h.get_by_label(label).accesskit_node().raw_bounds().unwrap();
        let rect = Rect::from_min_max(
            egui::pos2(b.x0 as f32, b.y0 as f32),
            egui::pos2(b.x1 as f32, b.y1 as f32),
        );
        assert!(
            h.ctx.content_rect().contains_rect(rect),
            "{label} outside viewport: {rect:?}"
        );
        assert_icon_is_visible(h, rect);
        rect.center()
    };
    let previous = nav(&labels.tab.nav_prev);
    let next = nav(&labels.tab.nav_next);
    assert!(previous.x < next.x);
    (previous, next)
}

#[test]
fn restored_mixed_tabs_keep_the_html_rail_inside_the_native_viewport() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = restore_documents(&tmp.path().canonicalize().unwrap());
    assert_eq!(h.ctx.content_rect().size(), WINDOW_SIZE);
    assert_controls(&h);
    for full in [true, false, true] {
        resize(&mut h, full);
        assert_controls(&h);
    }
    let meta = &I18nOps::get().meta_info;
    assert!(h.query_by_label(&meta.general_section).is_none());
    let edge = button(&h, &meta.title).right_center() - egui::vec2(2.0, 0.0);
    hover(&mut h, edge);
    click(&mut h, edge);
    h.run_steps(4);
    assert!(h.query_by_label(&meta.general_section).is_some());
}

#[test]
fn test_integration_tab_scroll_truncation() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap().join("docs");
    fs::create_dir(&root).unwrap();
    let docs = (0..105)
        .map(|i| {
            let p = root.join(format!("file_{i:03}.md"));
            fs::write(&p, format!("# File {i}")).unwrap();
            p
        })
        .collect();
    let mut h = setup_harness();
    katana_ui::svg_loader::KatanaSvgLoader::install(&h.ctx);
    katana_ui::IconRegistry::install(&h.ctx);
    h.state_mut().trigger_action(AppAction::OpenWorkspace(root));
    wait_for_workspace_load(&mut h);
    h.state_mut()
        .trigger_action(AppAction::OpenMultipleDocuments(docs));
    h.run_steps(120);
    assert_eq!(
        h.state().app_state_for_test().document.open_documents.len(),
        105
    );
    let first = h.state().app_state_for_test().document.open_documents[0]
        .path
        .clone();
    h.state_mut()
        .trigger_action(AppAction::SelectDocument(first));
    h.run_steps(4);
    for full in [false, true, false] {
        resize(&mut h, full);
        let (_, next) = assert_controls(&h);
        click(&mut h, next);
        assert_eq!(
            h.state().app_state_for_test().document.active_doc_idx,
            Some(1)
        );
        let (previous, _) = assert_controls(&h);
        click(&mut h, previous);
        assert_eq!(
            h.state().app_state_for_test().document.active_doc_idx,
            Some(0)
        );
    }
}
