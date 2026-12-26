use anyhow::{Context, Result};
use serde::Deserialize;
use std::path::Path;

const RGB_CHANNELS: usize = 3;
const ALPHA_CHANNEL: usize = RGB_CHANNELS;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColorRegion {
    pub min_x: u32,
    pub max_x: u32,
    pub min_y: u32,
    pub max_y: u32,
    pub center_x: u32,
    pub center_y: u32,
    pub pixels: u64,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
pub struct PngBounds {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

pub struct ScreenshotCapture;

impl ScreenshotCapture {
    pub fn assert_png_changed(baseline: &Path, current: &Path, minimum: u64) -> Result<u64> {
        let baseline_image = image::open(baseline)?.to_rgba8();
        let current_image = image::open(current)?.to_rgba8();
        anyhow::ensure!(
            baseline_image.dimensions() == current_image.dimensions(),
            "screenshot dimensions differ: {} is {:?}, {} is {:?}",
            baseline.display(),
            baseline_image.dimensions(),
            current.display(),
            current_image.dimensions()
        );
        let changed = baseline_image
            .pixels()
            .zip(current_image.pixels())
            .filter(|(before, after)| before != after)
            .count() as u64;
        anyhow::ensure!(
            changed >= minimum,
            "screenshot change was too small: {changed} changed pixels, expected at least {minimum}"
        );
        Ok(changed)
    }

    pub fn assert_png_contains_rgb(
        screenshot: &Path,
        expected: [u8; RGB_CHANNELS],
        tolerance: u8,
        minimum: u64,
    ) -> Result<u64> {
        let image = image::open(screenshot)?.to_rgba8();
        let matching = image
            .pixels()
            .filter(|pixel| {
                pixel[ALPHA_CHANNEL] > 0
                    && pixel[0].abs_diff(expected[0]) <= tolerance
                    && pixel[1].abs_diff(expected[1]) <= tolerance
                    && pixel[2].abs_diff(expected[2]) <= tolerance
            })
            .count() as u64;
        anyhow::ensure!(
            matching >= minimum,
            "screenshot {} contains {matching} pixels near rgb({},{},{}), expected at least {minimum}",
            screenshot.display(),
            expected[0],
            expected[1],
            expected[2]
        );
        Ok(matching)
    }

    pub fn locate_largest_color_region_in_image(
        image: &image::RgbaImage,
        expected: [u8; RGB_CHANNELS],
        tolerance: u8,
        minimum: u64,
        search_bounds: Option<PngBounds>,
    ) -> Result<ColorRegion> {
        anyhow::ensure!(minimum > 0, "color region minimum must be positive");
        let bounds = color_search_bounds(image, search_bounds)?;
        let width = image.width();
        let height = image.height();
        let mut visited = vec![false; width as usize * height as usize];
        let search = MatchingColorSearch {
            image,
            expected,
            tolerance,
            width,
            bounds,
        };

        find_largest_region(&search, &mut visited, minimum)
            .context("rendered image has no matching RGB region")
    }
}

fn find_largest_region(
    search: &MatchingColorSearch<'_>,
    visited: &mut [bool],
    minimum: u64,
) -> Option<ColorRegion> {
    let mut largest: Option<ColorRegion> = None;
    for y in search.bounds.min_y..search.bounds.max_y {
        for x in search.bounds.min_x..search.bounds.max_x {
            let index = pixel_index(search.width, x, y);
            if visited[index]
                || !matches_rgb(
                    search.image.get_pixel(x, y),
                    search.expected,
                    search.tolerance,
                )
            {
                continue;
            }
            visited[index] = true;
            let region = consume_region(search, &mut vec![(x, y)], visited, (x, y));
            if region.pixels >= minimum
                && largest
                    .as_ref()
                    .is_none_or(|current| region.pixels > current.pixels)
            {
                largest = Some(region);
            }
        }
    }
    largest
}

fn consume_region(
    search: &MatchingColorSearch<'_>,
    pending: &mut Vec<(u32, u32)>,
    visited: &mut [bool],
    start: (u32, u32),
) -> ColorRegion {
    let mut region = RegionAccumulator::new(start);
    while let Some((x, y)) = pending.pop() {
        region.add(x, y);
        for (nx, ny) in [
            (x.saturating_sub(1), y),
            (x + 1, y),
            (x, y.saturating_sub(1)),
            (x, y + 1),
        ] {
            search.enqueue_neighbor(nx, ny, visited, pending);
        }
    }
    region.finish()
}

#[derive(Debug, Clone, Copy)]
struct ColorSearchBounds {
    min_x: u32,
    max_x: u32,
    min_y: u32,
    max_y: u32,
}
