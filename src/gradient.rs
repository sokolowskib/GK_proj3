use image::{Rgba, RgbaImage};

use crate::color_spaces::{Space, interpolate};
use crate::text::draw_text;

const STEPS: u32 = 32;
const CELL_WIDTH: u32 = 20;
const STRIP_HEIGHT: u32 = 30;
const STRIP_GAP: u32 = 4;
const GROUP_GAP: u32 = 16;
const START_COLORS: [[u8; 3]; 3] = [[255, 0, 0], [0, 255, 0], [0, 0, 255]];
const END_COLOR: [u8; 3] = [255, 255, 255];
const LABEL_LEFT: u32 = 6;
const LABEL_SIZE: f32 = 18.0;

// Wagi jasności Y z macierzy RGB do XYZ, żeby napis był czytelny na kolorze startowym paska.
fn label_color([r, g, b]: [u8; 3]) -> [u8; 3] {
    let y = (0.2126 * r as f32 + 0.7152 * g as f32 + 0.0722 * b as f32) / 255.0;
    if y > 0.5 { [0, 0, 0] } else { [255, 255, 255] }
}

pub fn generate() -> RgbaImage {
    let strips = Space::ALL.len() as u32;
    let groups = START_COLORS.len() as u32;
    let group_height = strips * STRIP_HEIGHT + (strips - 1) * STRIP_GAP;
    let height = groups * group_height + (groups - 1) * GROUP_GAP;
    let mut img = RgbaImage::from_pixel(STEPS * CELL_WIDTH, height, Rgba([0, 0, 0, 255]));

    for (row, start) in START_COLORS.iter().enumerate() {
        let text_color = label_color(*start);
        for (col, space) in Space::ALL.iter().enumerate() {
            let top =
                row as u32 * (group_height + GROUP_GAP) + col as u32 * (STRIP_HEIGHT + STRIP_GAP);
            for step in 0..STEPS {
                let t = step as f32 / (STEPS - 1) as f32;
                let [r, g, b] = interpolate(*start, END_COLOR, *space, t);
                for x in step * CELL_WIDTH..(step + 1) * CELL_WIDTH {
                    for y in top..top + STRIP_HEIGHT {
                        img.put_pixel(x, y, Rgba([r, g, b, 255]));
                    }
                }
            }
            let middle = top as f32 + STRIP_HEIGHT as f32 / 2.0;
            draw_text(&mut img, space.name(), LABEL_LEFT as f32, middle, LABEL_SIZE, text_color);
        }
    }
    img
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_start_with_color_and_end_with_white() {
        let img = generate();
        let last_x = img.width() - 1;
        assert_eq!(img.get_pixel(0, 0).0, [255, 0, 0, 255]);
        assert_eq!(img.get_pixel(last_x, 0).0, [255, 255, 255, 255]);
        assert_eq!(img.get_pixel(0, img.height() - 1).0, [0, 0, 255, 255]);
        assert_eq!(img.get_pixel(0, STRIP_HEIGHT).0, [0, 0, 0, 255]);
    }

    fn label_rows(img: &RgbaImage, top: u32, is_text: impl Fn([u8; 4]) -> bool) -> Vec<u32> {
        (top..top + STRIP_HEIGHT)
            .filter(|&y| (LABEL_LEFT..4 * CELL_WIDTH).any(|x| is_text(img.get_pixel(x, y).0)))
            .collect()
    }

    #[test]
    fn label_is_drawn_in_middle_of_strip() {
        let img = generate();

        let white_rows = label_rows(&img, 0, |p| p[1] > 200);
        let center = (white_rows[0] + white_rows[white_rows.len() - 1]) as f32 / 2.0;
        assert!((center - STRIP_HEIGHT as f32 / 2.0).abs() <= 1.0, "środek napisu {center}");

        let strips = Space::ALL.len() as u32;
        let green_top = strips * STRIP_HEIGHT + (strips - 1) * STRIP_GAP + GROUP_GAP;
        assert!(!label_rows(&img, green_top, |p| p[0] < 60 && p[1] < 60).is_empty());
    }
}
