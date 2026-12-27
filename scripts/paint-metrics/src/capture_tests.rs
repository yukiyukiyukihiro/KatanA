use super::PaintMetrics;

const MULTILINE_LABEL: &str = "alpha\nbeta";
const SPACED_LABEL: &str = "a b";
const TEST_WIDTH: f32 = 300.0;
const TEST_HEIGHT: f32 = 200.0;
const TEST_OFFSET_X: f32 = 17.0;
const TEST_OFFSET_Y: f32 = 23.0;
const ROTATED_WIDTH: f32 = 200.0;
const ROTATED_HEIGHT: f32 = 100.0;

#[test]
fn captures_real_multiline_text_mesh_and_origin() {
    let ctx = egui::Context::default();
    let input = test_input();
    let mut first_output = render_frame(&ctx, input.clone());
    first_output.textures_delta.clear();
    /* WHY: A second real frame materializes deferred font/layout state. */
    let mut output = ctx.run_ui(input, |ui| {
        egui::Area::new(egui::Id::unique("offset"))
            .fixed_pos(egui::pos2(TEST_OFFSET_X, TEST_OFFSET_Y))
            .show(ui.ctx(), |ui| {
                ui.label(MULTILINE_LABEL);
                ui.label(SPACED_LABEL);
            });
    });
    let value = PaintMetrics::capture(&output);
    output.textures_delta.clear();
    assert_multiline_shape(&value);
    assert_spaced_shape(&value);
    assert!(
        PaintMetrics::capture(&egui::FullOutput::default())["text_shapes"]
            .as_array()
            .expect("text shapes")
            .is_empty()
    );
}

fn test_input() -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::pos2(0.0, 0.0),
            egui::vec2(TEST_WIDTH, TEST_HEIGHT),
        )),
        ..Default::default()
    }
}

fn render_frame(ctx: &egui::Context, input: egui::RawInput) -> egui::FullOutput {
    ctx.run_ui(input, |ui| {
        egui::Area::new(egui::Id::unique("offset"))
            .fixed_pos(egui::pos2(TEST_OFFSET_X, TEST_OFFSET_Y))
            .show(ui.ctx(), |ui| {
                ui.label(MULTILINE_LABEL);
                ui.label(SPACED_LABEL);
            });
    })
}

fn assert_multiline_shape(value: &serde_json::Value) {
    let shapes = value["text_shapes"].as_array().expect("text shapes");
    let shape = shapes
        .iter()
        .find(|shape| shape["text"] == MULTILINE_LABEL)
        .expect("label");
    assert_eq!(shape["origin"]["x"], TEST_OFFSET_X);
    let rows = shape["rows"].as_array().expect("rows");
    assert!(rows.len() >= 2);
    let first = rows[0]["glyphs"][0]["baseline"]["y"]
        .as_f64()
        .expect("first baseline");
    let second = rows[1]["glyphs"][0]["baseline"]["y"]
        .as_f64()
        .expect("second baseline");
    assert!(first > f64::from(TEST_OFFSET_Y) && second > first);
    assert!(shape["mesh_bounds"].is_object());
    assert!(shape["rows"][0]["glyphs"][0]["glyph_band"].is_object());
}

fn assert_spaced_shape(value: &serde_json::Value) {
    let shape = value["text_shapes"]
        .as_array()
        .expect("text shapes")
        .iter()
        .find(|shape| shape["text"] == SPACED_LABEL)
        .expect("spaced label");
    assert_eq!(shape["rows"][0]["glyphs"][1]["char"], " ");
    assert!(shape["rows"][0]["glyphs"][1]["glyph_band"].is_null());
}

#[test]
fn rotated_text_fails_closed() {
    let ctx = egui::Context::default();
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(ROTATED_WIDTH, ROTATED_HEIGHT),
            )),
            ..Default::default()
        },
        |ui| {
            let galley = ui.ctx().fonts_mut(|fonts| {
                fonts.layout_no_wrap(
                    "rotated".to_owned(),
                    egui::FontId::proportional(14.0),
                    egui::Color32::WHITE,
                )
            });
            ui.painter().add(
                egui::epaint::TextShape::new(egui::pos2(5.0, 7.0), galley, egui::Color32::WHITE)
                    .with_angle(0.25),
            );
        },
    );
    let value = PaintMetrics::capture(&output);
    output.textures_delta.clear();
    let shape = &value["text_shapes"][0];
    assert_eq!(shape["coordinate_status"], "unsupported_rotation");
    assert!(shape.get("origin").is_none());
}
