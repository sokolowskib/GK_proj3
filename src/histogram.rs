use egui_plot::Bar;
use image::RgbaImage;

pub struct Histogram {
    pub r: Vec<u32>,
    pub g: Vec<u32>,
    pub b: Vec<u32>,
}

impl Histogram {
    pub fn create(tex: &RgbaImage) -> (Vec<u32>, Vec<u32>, Vec<u32>) {
        let mut r = vec![0; 256];
        let mut g = vec![0; 256];
        let mut b = vec![0; 256];

        for p in tex.pixels() {
            let [rv, gv, bv, _] = p.0;

            r[rv as usize] += 1;
            g[gv as usize] += 1;
            b[bv as usize] += 1;
        }

        (r, g, b)
    }
    pub fn new(tex: &RgbaImage) -> Histogram {
        let (r, g, b) = Self::create(tex);
        Histogram { r, g, b }
    }
}
