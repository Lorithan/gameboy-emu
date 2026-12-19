const SCREEN_WIDTH: f32 = 160.0;
const SCREEN_HEIGHT: f32 = 144.0;

pub fn largest_scale(usable: (u32, u32), borders: (u16, u16, u16, u16), density: f32) -> u8 {
    let w = usable
        .0
        .saturating_sub(borders.1 as u32)
        .saturating_sub(borders.3 as u32);
    let h = usable
        .1
        .saturating_sub(borders.0 as u32)
        .saturating_sub(borders.2 as u32);

    let pixel_w = w as f32 * density;
    let pixel_h = h as f32 * density;

    let scale_w = (pixel_w / SCREEN_WIDTH).floor() as u8;
    let scale_h = (pixel_h / SCREEN_HEIGHT).floor() as u8;

    u8::clamp(u8::min(scale_w, scale_h), 2, 10)
}

pub fn window_size(scale: u8, density: f32) -> (u32, u32) {
    let w = (SCREEN_WIDTH * scale as f32 / density).round() as u32;
    let h = (SCREEN_HEIGHT * scale as f32 / density).round() as u32;
    (w, h)
}

pub fn current_scale((w, h): (u32, u32), fullscreen: bool, saved: u8) -> Option<u8> {
    let screen_width = SCREEN_WIDTH as u32;
    let screen_height = SCREEN_HEIGHT as u32;
    if fullscreen {
        return Some(saved);
    }

    let w_scale = w / screen_width;
    let h_scale = h / screen_height;

    if w_scale == h_scale
        && (w % screen_width == 0 && h % screen_height == 0)
        && w_scale > 1
        && w_scale < 11
    {
        Some(w_scale as u8)
    } else {
        None
    }
}

/// The GUI's scale for a drawable area in pixels: the whole scale the game
/// image is drawn at, at least 1, over 4. A 4x window keeps the GUI's
/// original size, and the GUI keeps its share of the window at any size.
pub fn gui_scale((w, h): (u32, u32)) -> f32 {
    let image = u32::min(w / SCREEN_WIDTH as u32, h / SCREEN_HEIGHT as u32).max(1);
    image as f32 / 4.0
}

#[cfg(test)]
mod tests;
