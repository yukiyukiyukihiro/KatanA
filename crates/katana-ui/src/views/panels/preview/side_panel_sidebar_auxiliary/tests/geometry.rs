use super::{AppAction, PreviewSidePanels, egui, pointer_input, test_app};
use crate::shell::KatanaApp;

fn render(
    ctx: &egui::Context,
    app: &mut KatanaApp,
    fullscreen: bool,
    click: Option<(egui::Pos2, bool)>,
) -> egui::Rect {
    let size = if fullscreen {
        egui::vec2(1920.0, 1200.0)
    } else {
        egui::vec2(980.0, 660.0)
    };
    let mut input = click
        .map(|(p, down)| pointer_input(p, down))
        .unwrap_or_default();
    input.screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size));
    let viewport = input.viewports.get_mut(&input.viewport_id).unwrap();
    viewport.fullscreen = Some(fullscreen);
    viewport.native_pixels_per_point = Some(if fullscreen { 2.0 } else { 1.0 });
    let mut export = None;
    let mut output = ctx.run_ui(input, |ui| {
        export = Some(check_rail(ui, app));
    });
    let icons = ctx.tessellate(output.shapes, output.pixels_per_point);
    assert_visible_icons(icons, size.x);
    output.textures_delta.clear();
    export.unwrap()
}

fn assert_visible_icons(shapes: Vec<egui::ClippedPrimitive>, right: f32) {
    let mut count = 0;
    for shape in shapes {
        let egui::epaint::Primitive::Mesh(mesh) = shape.primitive else {
            continue;
        };
        if mesh.texture_id == egui::TextureId::default() {
            continue;
        }
        let bounds = mesh.calc_bounds();
        assert!(shape.clip_rect.contains_rect(bounds), "clipped {bounds:?}");
        assert!(bounds.left() >= right - 32.0 && bounds.right() <= right);
        count += 1;
    }
    assert!(count >= 6, "only {count} visible sidebar icons");
}

fn check_rail(ui: &mut egui::Ui, app: &mut KatanaApp) -> egui::Rect {
    let available = ui.available_rect_before_wrap();
    let mut panels = PreviewSidePanels::new(app);
    let availability = panels.sidebar_availability();
    panels.render_sidebar(ui, availability);
    let rail = panels.sidebar_rect.unwrap();
    let export = panels.export_btn_rect.unwrap();
    let buttons = [
        Some(export),
        panels.toc_btn_rect,
        panels.story_btn_rect,
        panels.tools_btn_rect,
    ];
    assert_eq!(
        rail.right(),
        available.right(),
        "rail {rail:?}, export {export:?}"
    );
    assert_eq!(rail.width(), 32.0);
    assert!(ui.available_rect_before_wrap().right() <= rail.left());
    for button in buttons.into_iter().flatten() {
        assert!(rail.contains_rect(button), "{rail:?} clips {button:?}");
        assert!((button.center().x - rail.center().x).abs() <= 0.5);
    }
    export
}

#[test]
fn fullscreen_preview_rail_keeps_visible_click_targets_after_resize() {
    let mut app = test_app();
    app.state
        .document
        .open_documents
        .push(katana_core::document::Document::new_empty("file.md"));
    app.state.document.active_doc_idx = Some(0);
    let ctx = egui::Context::default();
    crate::svg_loader::KatanaSvgLoader::install(&ctx);
    crate::IconRegistry::install(&ctx);
    for full in [true, false, true] {
        app.pending_action = AppAction::None;
        let export = render(&ctx, &mut app, full, None);
        let point = export.right_center() - egui::vec2(2.0, 0.0);
        for down in [true, false] {
            render(&ctx, &mut app, full, Some((point, down)));
        }
        assert!(matches!(app.pending_action, AppAction::ToggleExportPanel));
    }
}
