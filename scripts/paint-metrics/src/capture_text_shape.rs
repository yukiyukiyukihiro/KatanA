use egui::{Pos2, Rect, epaint::Shape};
use serde_json::{Value, json};

pub(crate) struct TextShapeCapture;

impl TextShapeCapture {
    pub(crate) fn finite(value: f32) -> Option<f32> {
        value.is_finite().then_some(value)
    }
}

fn pos(pos: Pos2) -> Value {
    json!({ "x": TextShapeCapture::finite(pos.x), "y": TextShapeCapture::finite(pos.y) })
}

fn rect(rect: Rect) -> Value {
    json!({
        "min": pos(rect.min),
        "max": pos(rect.max),
        "width": TextShapeCapture::finite(rect.width()),
        "height": TextShapeCapture::finite(rect.height()),
    })
}

fn mesh_band_for_range(
    row: &egui::epaint::text::PlacedRow,
    origin: Pos2,
    range: std::ops::Range<usize>,
) -> Value {
    let vertices = &row.visuals.mesh.vertices;
    let mut bounds = Rect::NOTHING;
    let mut has_vertex = false;
    for vertex in vertices.get(range).into_iter().flatten() {
        if vertex.pos.x.is_finite() && vertex.pos.y.is_finite() {
            let p = vertex.pos + origin.to_vec2();
            bounds = if has_vertex {
                bounds.union(Rect::from_min_max(p, p))
            } else {
                has_vertex = true;
                Rect::from_min_max(p, p)
            };
        }
    }
    if has_vertex {
        rect(bounds)
    } else {
        Value::Null
    }
}

fn text_shape(shape: &egui::epaint::TextShape, clip_rect: Rect) -> Value {
    let galley = &shape.galley;
    if shape.angle != 0.0 {
        return rotated_text(galley, clip_rect, shape.angle);
    }
    let rows = galley
        .rows
        .iter()
        .map(|row| row_value(row, shape.pos))
        .collect::<Vec<_>>();
    let sections = galley
        .job
        .sections
        .iter()
        .map(section_value)
        .collect::<Vec<_>>();
    json!({
        "text": galley.job.text,
        "origin": pos(shape.pos),
        "clip_rect": rect(clip_rect),
        "galley_rect": rect(galley.rect.translate(shape.pos.to_vec2())),
        "mesh_bounds": rect(galley.mesh_bounds.translate(shape.pos.to_vec2())),
        "rows": rows,
        "sections": sections,
    })
}

fn rotated_text(galley: &egui::epaint::text::Galley, clip_rect: Rect, angle: f32) -> Value {
    json!({ "text": galley.job.text, "clip_rect": rect(clip_rect),
        "angle": TextShapeCapture::finite(angle), "coordinate_status": "unsupported_rotation" })
}

fn row_value(row: &egui::epaint::text::PlacedRow, origin: Pos2) -> Value {
    let row_origin = origin + row.pos.to_vec2();
    let glyphs = row.glyphs.iter().enumerate().map(|(i, glyph)| {
        let start = glyph.first_vertex as usize;
        let end = row.glyphs.get(i + 1).map_or(row.visuals.glyph_vertex_range.end,
            |next| next.first_vertex as usize);
        let range = start.max(row.visuals.glyph_vertex_range.start)..end.min(row.visuals.glyph_vertex_range.end);
        json!({ "char": glyph.chr.to_string(), "baseline": pos(origin + row.pos.to_vec2() + glyph.pos.to_vec2()),
            "baseline_offset_from_row_top": TextShapeCapture::finite(glyph.pos.y),
            "advance_width": TextShapeCapture::finite(glyph.advance_width),
            "line_height": TextShapeCapture::finite(glyph.line_height),
            "font_height": TextShapeCapture::finite(glyph.font_height),
            "font_ascent": TextShapeCapture::finite(glyph.font_ascent),
            "font_face_height": TextShapeCapture::finite(glyph.font_face_height),
            "glyph_band": mesh_band_for_range(row, row_origin, range) })
    }).collect::<Vec<_>>();
    json!({ "text": row.text(), "pos": pos(row_origin),
        "rect": rect(row.rect().translate(origin.to_vec2())),
        "mesh_bounds": mesh_band_for_range(row, row_origin, row.visuals.glyph_vertex_range.clone()),
        "ends_with_newline": row.ends_with_newline, "glyphs": glyphs })
}

fn section_value(section: &egui::epaint::text::LayoutSection) -> Value {
    json!({ "byte_start": section.byte_range.start.0, "byte_end": section.byte_range.end.0,
        "leading_space": TextShapeCapture::finite(section.leading_space),
        "font_size": TextShapeCapture::finite(section.format.font_id.size),
        "font_family": format!("{:?}", section.format.font_id.family),
        "line_height": section.format.line_height.and_then(TextShapeCapture::finite) })
}

impl TextShapeCapture {
    pub(crate) fn visit(shape: &Shape, clip_rect: Rect, texts: &mut Vec<Value>) {
        match shape {
            Shape::Vec(shapes) => shapes
                .iter()
                .for_each(|shape| Self::visit(shape, clip_rect, texts)),
            Shape::Text(shape) => texts.push(text_shape(shape, clip_rect)),
            _ => {}
        }
    }
}
