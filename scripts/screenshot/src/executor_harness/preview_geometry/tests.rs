use super::*;

#[test]
fn overlay_measurement_requires_content_in_the_exact_frame() {
    let mut overlays = PreviewOverlayInspection {
        completed_ui_frame_nr: Some(4),
        ..Default::default()
    };
    assert!(!clean_overlay_pass(&overlays, 4));
    overlays.markdown_section_renders = 1;
    assert!(!clean_overlay_pass(&overlays, 5));
    assert!(clean_overlay_pass(&overlays, 4));
    overlays.local_image_hover_background_renders = 1;
    assert!(!clean_overlay_pass(&overlays, 4));
}

#[test]
fn physical_crop_rejects_a_clipped_viewport() {
    let image = image::RgbaImage::new(100, 80);
    let expected = Viewport {
        width: 50,
        height: 40,
    };
    let viewport = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(50.0, 40.0));
    let crop = checked_crop(viewport, &image, &expected).expect("unclipped");
    assert_eq!((crop.width, crop.height), image.dimensions());
    assert!(checked_crop(viewport.translate(egui::vec2(1.0, 0.0)), &image, &expected).is_err());
}
