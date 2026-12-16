use std::path::Path;

use eframe::egui;
use image::RgbaImage;

use crate::histogram::Histogram;

pub struct LoadedImage {
    original: RgbaImage,
    pixels: RgbaImage,
    tex: egui::TextureHandle,
    histogram: Histogram,
}

pub fn render_egui_image(pixels: &RgbaImage) -> egui::ColorImage {
    egui::ColorImage::from_rgba_unmultiplied(
        [pixels.width() as usize, pixels.height() as usize],
        pixels.as_raw(),
    )
}

impl LoadedImage {
    pub fn open(path: &Path, ctx: &egui::Context) -> Result<Self, image::ImageError> {
        Ok(Self::new(image::open(path)?.to_rgba8(), ctx))
    }
    pub fn new(pixels: RgbaImage, ctx: &egui::Context) -> Self {
        let egui_image = render_egui_image(&pixels);
        let tex = ctx.load_texture("obraz", egui_image, egui::TextureOptions::default());
        let histogram = Histogram::new(&pixels);
        Self {
            original: pixels.clone(),
            pixels,
            tex,
            histogram,
        }
    }
    pub fn texture(&self) -> &egui::TextureHandle {
        &self.tex
    }
    pub fn histogram(&self) -> &Histogram {
        &self.histogram
    }
    pub fn apply(&mut self, lut: &[u8; 256]) {
        for (result, original) in self.pixels.pixels_mut().zip(self.original.pixels()) {
            for c in 0..3 {
                result.0[c] = lut[original.0[c] as usize];
            }
        }
        self.tex.set(
            render_egui_image(&self.pixels),
            egui::TextureOptions::default(),
        );
        self.histogram = Histogram::new(&self.pixels);
    }
    pub fn apply_in_brush(&mut self, x: u32, y: u32, r: u32, lut: &[u8; 256]) {
        let left = x.saturating_sub(r);
        let right = (x + r).min(self.pixels.width() - 1);
        let top = y.saturating_sub(r);
        let bottom = (y + r).min(self.pixels.height() - 1);

        for px in left..=right {
            for py in top..=bottom {
                let dx = px.abs_diff(x);
                let dy = py.abs_diff(y);
                if dx * dx + dy * dy <= r * r {
                    let src = self.original.get_pixel(px, py);
                    let dst = self.pixels.get_pixel_mut(px, py);
                    for c in 0..3 {
                        dst.0[c] = lut[src.0[c] as usize];
                    }
                }
            }
        }

        self.tex.set(
            render_egui_image(&self.pixels),
            egui::TextureOptions::default(),
        );
        self.histogram = Histogram::new(&self.pixels);
    }
}
