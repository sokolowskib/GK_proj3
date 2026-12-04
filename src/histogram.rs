use egui_plot::Bar;
use image::RgbaImage;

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

pub fn make_bars(vec: &Vec<u32>) -> Vec<Bar> {
    vec.iter()
        .enumerate()
        .map(|(i, &val)| Bar::new(i as f64, val as f64))
        .collect()
}
