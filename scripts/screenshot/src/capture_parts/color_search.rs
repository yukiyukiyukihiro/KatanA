fn color_search_bounds(
    image: &image::RgbaImage,
    requested: Option<PngBounds>,
) -> Result<ColorSearchBounds> {
    let (image_width, image_height) = image.dimensions();
    let requested = requested.unwrap_or_else(|| full_image_bounds(image_width, image_height));
    let max_x = requested
        .x
        .checked_add(requested.width)
        .context("color search bounds overflow horizontally")?;
    let max_y = requested
        .y
        .checked_add(requested.height)
        .context("color search bounds overflow vertically")?;
    validate_bounds(requested, max_x, max_y, image_width, image_height)?;
    Ok(ColorSearchBounds {
        min_x: requested.x,
        max_x,
        min_y: requested.y,
        max_y,
    })
}

fn full_image_bounds(width: u32, height: u32) -> PngBounds {
    PngBounds {
        x: 0,
        y: 0,
        width,
        height,
    }
}

fn validate_bounds(
    requested: PngBounds,
    max_x: u32,
    max_y: u32,
    width: u32,
    height: u32,
) -> Result<()> {
    anyhow::ensure!(
        requested.width > 0 && requested.height > 0 && max_x <= width && max_y <= height,
        "color search bounds ({}, {}, {}, {}) are outside {}x{} image",
        requested.x,
        requested.y,
        requested.width,
        requested.height,
        width,
        height
    );
    Ok(())
}

fn pixel_index(width: u32, x: u32, y: u32) -> usize {
    (y * width + x) as usize
}

struct MatchingColorSearch<'a> {
    image: &'a image::RgbaImage,
    expected: [u8; RGB_CHANNELS],
    tolerance: u8,
    width: u32,
    bounds: ColorSearchBounds,
}

impl MatchingColorSearch<'_> {
    fn enqueue_neighbor(
        &self,
        x: u32,
        y: u32,
        visited: &mut [bool],
        pending: &mut Vec<(u32, u32)>,
    ) {
        let index = pixel_index(self.width, x, y);
        if x < self.bounds.min_x
            || x >= self.bounds.max_x
            || y < self.bounds.min_y
            || y >= self.bounds.max_y
            || visited[index]
            || !matches_rgb(self.image.get_pixel(x, y), self.expected, self.tolerance)
        {
            return;
        }
        visited[index] = true;
        pending.push((x, y));
    }
}

fn matches_rgb(pixel: &image::Rgba<u8>, expected: [u8; RGB_CHANNELS], tolerance: u8) -> bool {
    pixel[ALPHA_CHANNEL] > 0
        && pixel[0].abs_diff(expected[0]) <= tolerance
        && pixel[1].abs_diff(expected[1]) <= tolerance
        && pixel[2].abs_diff(expected[2]) <= tolerance
}

struct RegionAccumulator {
    min_x: u32,
    max_x: u32,
    min_y: u32,
    max_y: u32,
    pixels: u64,
}

impl RegionAccumulator {
    fn new((x, y): (u32, u32)) -> Self {
        Self {
            min_x: x,
            max_x: x,
            min_y: y,
            max_y: y,
            pixels: 0,
        }
    }
    fn add(&mut self, x: u32, y: u32) {
        self.pixels += 1;
        self.min_x = self.min_x.min(x);
        self.max_x = self.max_x.max(x);
        self.min_y = self.min_y.min(y);
        self.max_y = self.max_y.max(y);
    }
    fn finish(self) -> ColorRegion {
        ColorRegion {
            min_x: self.min_x,
            max_x: self.max_x,
            min_y: self.min_y,
            max_y: self.max_y,
            center_x: self.min_x + (self.max_x - self.min_x) / 2,
            center_y: self.min_y + (self.max_y - self.min_y) / 2,
            pixels: self.pixels,
        }
    }
}
