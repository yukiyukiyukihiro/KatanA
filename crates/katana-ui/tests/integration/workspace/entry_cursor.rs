use crate::integration::harness_utils::{setup_harness, wait_for_workspace_load};
use eframe::egui::{self, CursorIcon, DragAndDrop, Pos2, os::OperatingSystem};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use katana_ui::app_state::AppAction;
use katana_ui::shell::KatanaApp;
use std::path::{Path, PathBuf};

type Window = Harness<'static, KatanaApp>;
const FILE: &str = "file notes.md";
const DIRECTORY: &str = "dir folder";
const DRAG_DISTANCE: f32 = 24.0;

fn window(root: &Path, os: OperatingSystem) -> Window {
    std::fs::create_dir(root.join("folder")).unwrap();
    std::fs::write(root.join("folder/child.md"), "# Child").unwrap();
    std::fs::write(root.join("notes.md"), "# Notes").unwrap();
    let mut h = setup_harness();
    h.ctx.set_os(os);
    h.state_mut()
        .trigger_action(AppAction::OpenWorkspace(root.canonicalize().unwrap()));
    wait_for_workspace_load(&mut h);
    h.run_steps(2);
    h
}

fn assert_selecting(h: &Window, operation: &str) {
    assert!(!DragAndDrop::has_any_payload(&h.ctx), "{operation}");
    assert_eq!(
        h.output().platform_output.cursor_icon,
        CursorIcon::Default,
        "{operation}"
    );
}

fn press(h: &mut Window, label: &str) -> Pos2 {
    let pos = h.get_by_label(label).rect().center();
    h.hover_at(pos);
    h.step();
    assert_selecting(h, "hover");
    h.drag_at(pos);
    h.step();
    assert_selecting(h, "press");
    pos
}

fn release(h: &mut Window, pos: Pos2) {
    /* WHY: 解放後にポインターを行に残し、移動表示が解除されたか確認する。 */
    h.event(egui::Event::PointerButton {
        pos,
        pressed: false,
        button: egui::PointerButton::Primary,
        modifiers: egui::Modifiers::NONE,
    });
    h.step();
    assert_selecting(h, "release");
    h.step();
    assert_selecting(h, "next frame");
}

#[test]
fn windows_file_click_keeps_arrow_and_opens_document() {
    let temp = tempfile::tempdir().unwrap();
    let mut h = window(temp.path(), OperatingSystem::Windows);
    let point = press(&mut h, FILE);
    release(&mut h, point);
    let state = h.state().app_state_for_test();
    assert_eq!(
        state.active_document().unwrap().path,
        temp.path().join("notes.md").canonicalize().unwrap()
    );
}

#[test]
fn windows_directory_click_keeps_arrow_and_expands() {
    let temp = tempfile::tempdir().unwrap();
    let mut h = window(temp.path(), OperatingSystem::Windows);
    assert!(h.query_by_label("file child.md").is_none());
    let point = press(&mut h, DIRECTORY);
    release(&mut h, point);
    assert!(h.query_by_label("file child.md").is_some());
    let folder = temp.path().join("folder").canonicalize().unwrap();
    assert!(
        h.state()
            .app_state_for_test()
            .workspace
            .expanded_directories
            .contains(&folder)
    );
    let point = press(&mut h, DIRECTORY);
    release(&mut h, point);
    assert!(
        !h.state()
            .app_state_for_test()
            .workspace
            .expanded_directories
            .contains(&folder)
    );
}

fn check_drag(label: &str, name: &str) {
    let temp = tempfile::tempdir().unwrap();
    let mut h = window(temp.path(), OperatingSystem::Windows);
    let target = press(&mut h, label) + egui::vec2(DRAG_DISTANCE, 0.0);
    h.hover_at(target);
    h.step();
    assert_eq!(h.output().platform_output.cursor_icon, CursorIcon::Grabbing);
    let source = DragAndDrop::payload::<PathBuf>(&h.ctx).unwrap();
    assert_eq!(*source, temp.path().join(name).canonicalize().unwrap());
    release(&mut h, target);
}

#[test]
fn windows_file_drag_changes_cursor_until_release() {
    check_drag(FILE, "notes.md");
}

#[test]
fn windows_directory_drag_changes_cursor_until_release() {
    check_drag(DIRECTORY, "folder");
}

#[test]
fn mac_and_linux_keep_grab_cursor_on_both_rows() {
    for os in [OperatingSystem::Mac, OperatingSystem::Nix] {
        let temp = tempfile::tempdir().unwrap();
        let mut h = window(temp.path(), os);
        for label in [FILE, DIRECTORY] {
            h.hover_at(h.get_by_label(label).rect().center());
            h.step();
            assert_eq!(h.output().platform_output.cursor_icon, CursorIcon::Grab);
        }
    }
}
