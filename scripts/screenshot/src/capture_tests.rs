use super::{PngBounds, ScreenshotCapture};
use image::{Rgba, RgbaImage};

const IMAGE_WIDTH: u32 = 10;
const IMAGE_HEIGHT: u32 = 8;
const RGB_CHANNELS: usize = 3;
const COLOR: [u8; RGB_CHANNELS] = [31, 95, 139];
const BLACK: [u8; 4] = [0, 0, 0, 255];
const UPPER_LIMIT: u32 = 5;
const LOWER_START: u32 = 5;
const LOWER_END: u32 = 8;
const LOWER_X_START: u32 = 7;
const LOWER_X_END: u32 = 10;

#[test]
fn screenshot_change_assertion_counts_changed_pixels() {
    let root = tempfile::tempdir().unwrap();
    let baseline = root.path().join("baseline.png");
    let current = root.path().join("current.png");
    RgbaImage::from_pixel(2, 2, Rgba([0, 0, 0, 255]))
        .save(&baseline)
        .unwrap();
    let mut changed = RgbaImage::from_pixel(2, 2, Rgba([0, 0, 0, 255]));
    changed.put_pixel(1, 1, Rgba([255, 255, 255, 255]));
    changed.save(&current).unwrap();

    assert_eq!(
        ScreenshotCapture::assert_png_changed(&baseline, &current, 1).unwrap(),
        1
    );
    assert!(ScreenshotCapture::assert_png_changed(&baseline, &current, 2).is_err());
}

#[test]
fn screenshot_rgb_assertion_counts_only_pixels_within_tolerance() {
    let root = tempfile::tempdir().unwrap();
    let screenshot = root.path().join("state.png");
    let mut image = RgbaImage::from_pixel(2, 2, Rgba([10, 20, 30, 255]));
    image.put_pixel(1, 1, Rgba([12, 18, 31, 255]));
    image.save(&screenshot).unwrap();

    assert_eq!(
        ScreenshotCapture::assert_png_contains_rgb(&screenshot, [10, 20, 30], 2, 4).unwrap(),
        4
    );
    assert!(ScreenshotCapture::assert_png_contains_rgb(&screenshot, [10, 20, 30], 0, 4).is_err());
}

#[test]
fn in_memory_color_region_locator_matches_the_png_locator() {
    let mut image = RgbaImage::from_pixel(8, 6, Rgba([0, 0, 0, 255]));
    for y in 1..4 {
        for x in 2..6 {
            image.put_pixel(x, y, Rgba([31, 95, 139, 255]));
        }
    }

    assert_eq!(
        ScreenshotCapture::locate_largest_color_region_in_image(&image, [31, 95, 139], 0, 4, None)
            .unwrap(),
        super::ColorRegion {
            min_x: 2,
            max_x: 5,
            min_y: 1,
            max_y: 3,
            center_x: 3,
            center_y: 2,
            pixels: 12,
        }
    );
}

#[test]
fn color_region_locator_limits_search_to_requested_bounds() {
    let image = bounded_region_image();
    assert_eq!(
        ScreenshotCapture::locate_largest_color_region_in_image(
            &image,
            [31, 95, 139],
            0,
            4,
            Some(PngBounds {
                x: 6,
                y: 4,
                width: 4,
                height: 4,
            }),
        )
        .unwrap(),
        super::ColorRegion {
            min_x: 7,
            max_x: 9,
            min_y: 5,
            max_y: 7,
            center_x: 8,
            center_y: 6,
            pixels: 9,
        }
    );
}

fn bounded_region_image() -> RgbaImage {
    let mut image = RgbaImage::from_pixel(IMAGE_WIDTH, IMAGE_HEIGHT, Rgba(BLACK));
    for y in 0..UPPER_LIMIT {
        for x in 0..UPPER_LIMIT {
            image.put_pixel(
                x,
                y,
                Rgba([COLOR[0], COLOR[1], COLOR[2], BLACK[RGB_CHANNELS]]),
            );
        }
    }
    for y in LOWER_START..LOWER_END {
        for x in LOWER_X_START..LOWER_X_END {
            image.put_pixel(
                x,
                y,
                Rgba([COLOR[0], COLOR[1], COLOR[2], BLACK[RGB_CHANNELS]]),
            );
        }
    }
    image
}

#[test]
fn color_region_locator_rejects_invalid_search_bounds() {
    let image = RgbaImage::from_pixel(BOUNDS_WIDTH, BOUNDS_HEIGHT, Rgba([31, 95, 139, 255]));
    for bounds in invalid_bounds() {
        assert!(
            ScreenshotCapture::locate_largest_color_region_in_image(
                &image,
                [31, 95, 139],
                0,
                1,
                Some(bounds)
            )
            .is_err()
        );
    }
}

const INVALID_BOUND_COUNT: usize = 3;
const BOUNDS_WIDTH: u32 = 8;
const BOUNDS_HEIGHT: u32 = 6;

fn invalid_bounds() -> [PngBounds; INVALID_BOUND_COUNT] {
    [
        PngBounds {
            x: 0,
            y: 0,
            width: 0,
            height: 1,
        },
        PngBounds {
            x: BOUNDS_WIDTH - 1,
            y: BOUNDS_HEIGHT - 1,
            width: 2,
            height: 1,
        },
        PngBounds {
            x: u32::MAX,
            y: 0,
            width: 1,
            height: 1,
        },
    ]
}
