use ab_glyph::{Font, FontRef, OutlinedGlyph, ScaleFont, point};
use image::RgbaImage;

// Czcionka wbudowana w egui, więc nie trzymamy osobnego pliku TTF w repo.
const FONT: &[u8] = epaint_default_fonts::UBUNTU_LIGHT;

pub fn draw_text(img: &mut RgbaImage, text: &str, left: f32, center_y: f32, size: f32, color: [u8; 3]) {
    let font = FontRef::try_from_slice(FONT).expect("czcionka egui jest poprawnym plikiem TTF");
    let scaled = font.as_scaled(size);

    let mut pen_x = left;
    let glyphs: Vec<OutlinedGlyph> = text
        .chars()
        .filter_map(|c| {
            let mut glyph = scaled.scaled_glyph(c);
            glyph.position = point(pen_x, 0.0);
            pen_x += scaled.h_advance(glyph.id);
            scaled.outline_glyph(glyph)
        })
        .collect();

    let Some(top) = glyphs.iter().map(|g| g.px_bounds().min.y).reduce(f32::min) else {
        return;
    };
    let bottom = glyphs.iter().map(|g| g.px_bounds().max.y).fold(top, f32::max);
    let shift_y = (center_y - (top + bottom) / 2.0).round();

    for glyph in &glyphs {
        let bounds = glyph.px_bounds();
        glyph.draw(|gx, gy, coverage| {
            let x = bounds.min.x as i64 + gx as i64;
            let y = (bounds.min.y + shift_y) as i64 + gy as i64;
            if x < 0 || y < 0 || x >= img.width() as i64 || y >= img.height() as i64 {
                return;
            }
            let pixel = img.get_pixel_mut(x as u32, y as u32);
            for c in 0..3 {
                let blended = pixel.0[c] as f32 * (1.0 - coverage) + color[c] as f32 * coverage;
                pixel.0[c] = blended.round() as u8;
            }
        });
    }
}
