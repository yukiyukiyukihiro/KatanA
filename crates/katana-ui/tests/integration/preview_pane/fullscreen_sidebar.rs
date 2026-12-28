use crate::integration::harness_utils::{setup_harness, wait_for_workspace_load};
use eframe::egui::{self, Event, Pos2, Rect};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use katana_ui::app_state::AppAction;
use katana_ui::i18n::I18nOps;
use katana_ui::shell::KatanaApp;
use std::path::Path;
mod overflowing_tabs;

type Window = Harness<'static, KatanaApp>;
const SIDEBAR_WIDTH: f32 = 32.0;

fn window(root: &Path) -> Window {
    std::fs::write(root.join("notes.md"), "# Original heading\n\nA paragraph").unwrap();
    std::fs::write(root.join("page.html"), "<main><h1>Page title</h1></main>").unwrap();
    let mut h = setup_harness();
    katana_ui::svg_loader::KatanaSvgLoader::install(&h.ctx);
    katana_ui::IconRegistry::install(&h.ctx);
    h.state_mut()
        .trigger_action(AppAction::OpenWorkspace(root.to_owned()));
    wait_for_workspace_load(&mut h);
    h
}

fn select(h: &mut Window, path: &Path) {
    let file = path.canonicalize().unwrap();
    h.state_mut()
        .trigger_action(AppAction::SelectDocument(file.clone()));
    h.run_steps(4);
    assert_eq!(
        h.state()
            .app_state_for_test()
            .active_document()
            .unwrap()
            .path,
        file
    );
}

fn resize(h: &mut Window, fullscreen: bool) {
    let (size, scale) = if fullscreen {
        (egui::vec2(1920.0, 1200.0), 2.0)
    } else {
        (egui::vec2(980.0, 660.0), 1.0)
    };
    h.set_size(size);
    let viewport = h
        .input_mut()
        .viewports
        .get_mut(&egui::ViewportId::ROOT)
        .unwrap();
    viewport.fullscreen = Some(fullscreen);
    viewport.native_pixels_per_point = Some(scale);
    h.run_steps(4);
    assert_eq!(h.ctx.input(|i| i.viewport().fullscreen), Some(fullscreen));
    assert_eq!(h.ctx.content_rect().size(), size);
    assert_eq!(h.output().pixels_per_point, scale);
}

fn button(h: &Window, name: &str) -> Rect {
    let viewport = h.ctx.content_rect();
    let bounds = h
        .query_all_by_label(name)
        .filter_map(|n| n.accesskit_node().raw_bounds())
        .max_by(|a, b| a.x0.total_cmp(&b.x0))
        .unwrap_or_else(|| panic!("missing {name}"));
    let rect = Rect::from_min_max(
        egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
        egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
    );
    assert!(
        viewport.contains_rect(rect),
        "{name} {rect:?} outside {viewport:?}"
    );
    assert!(
        (rect.center().x - viewport.right() + SIDEBAR_WIDTH * 0.5).abs() <= 0.5,
        "{name} is off center {rect:?} in {viewport:?}"
    );
    assert_icon_is_visible(h, rect);
    rect
}

fn assert_icon_is_visible(h: &Window, button: Rect) {
    let output = h.output();
    let shapes = h
        .ctx
        .tessellate(output.shapes.clone(), output.pixels_per_point);
    for shape in shapes {
        let egui::epaint::Primitive::Mesh(mesh) = shape.primitive else {
            continue;
        };
        let bounds = mesh.calc_bounds();
        if mesh.texture_id != egui::TextureId::default() && button.contains(bounds.center()) {
            assert!(
                shape.clip_rect.contains_rect(bounds),
                "clipped icon {bounds:?}"
            );
            assert!(
                button.contains_rect(bounds),
                "icon {bounds:?} outside {button:?}"
            );
            return;
        }
    }
    panic!("no icon within {button:?}");
}

fn hover(h: &mut Window, point: Pos2) {
    h.input_mut().events.push(Event::PointerMoved(point));
    h.run_steps(5);
}

fn toc_overlay(h: &Window) -> bool {
    let layer = egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("preview_toc_hover_overlay"),
    );
    h.ctx.memory(|m| m.areas().visible_last_frame(&layer))
}

fn click(h: &mut Window, pos: Pos2) {
    for pressed in [true, false] {
        h.input_mut().events.push(Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        h.step();
    }
    h.run_steps(2);
}

#[test]
fn fullscreen_keeps_sidebar_inside_window_and_right_edge_clickable() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = window(dir.path());
    select(&mut h, &dir.path().join("notes.md"));
    let labels = I18nOps::get();
    let shortcut = katana_ui::os_command::OsCommandOps::get("search_tab");
    let search = format!("{} ({shortcut})", labels.search.doc_search_title);
    for full in [true, false, true, false] {
        resize(&mut h, full);
        button(&h, &labels.action.refresh_document);
        button(&h, &search);
        button(&h, &labels.meta_info.title);
        button(&h, &labels.menu.export);
        let toc = button(&h, &labels.action.toggle_toc);
        button(&h, &labels.preview.slideshow_settings);
        button(&h, &labels.menu.view);
        let point = toc.right_center() - egui::vec2(2.0, 0.0);
        hover(&mut h, point);
        let before = h.state().app_state_for_test().layout.show_toc;
        click(&mut h, point);
        assert_ne!(h.state().app_state_for_test().layout.show_toc, before);
    }
}

#[test]
fn disabled_toc_hover_cannot_cover_html() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = window(dir.path());
    select(&mut h, &dir.path().join("page.html"));
    resize(&mut h, true);
    let point = button(&h, &I18nOps::get().action.toggle_toc).center();
    hover(&mut h, point);
    assert!(!toc_overlay(&h), "disabled HTML control opened the TOC");
    click(&mut h, point);
    assert!(!h.state().app_state_for_test().layout.show_toc);
    assert!(!toc_overlay(&h));
}

#[test]
fn html_cannot_keep_markdown_hover_or_pinned_toc() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = window(dir.path());
    let toc = &I18nOps::get().action.toggle_toc;
    let notes = dir.path().join("notes.md");
    let html = dir.path().join("page.html");
    select(&mut h, &notes);
    resize(&mut h, true);
    let point = button(&h, toc).center();
    hover(&mut h, point);
    assert!(toc_overlay(&h), "Markdown hover did not open");
    select(&mut h, &html);
    assert!(!toc_overlay(&h), "Markdown hover leaked into HTML");
    hover(&mut h, Pos2::ZERO);
    let point = button(&h, toc).center();
    hover(&mut h, point);
    assert!(!toc_overlay(&h), "disabled HTML control opened the TOC");
    assert!(!h.state().app_state_for_test().layout.show_toc);
    select(&mut h, &notes);
    click(&mut h, point);
    assert!(h.state().app_state_for_test().layout.show_toc);
    select(&mut h, &html);
    assert!(!h.state().app_state_for_test().layout.show_toc);
    assert!(!toc_overlay(&h));
}
