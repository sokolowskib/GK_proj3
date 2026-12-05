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
        let pixels = image::open(path)?.to_rgba8();
        let egui_image = render_egui_image(&pixels);
        let tex = ctx.load_texture("obraz", egui_image, egui::TextureOptions::default());
        let histogram = Histogram::new(&pixels);
        Ok(Self {
            original: pixels.clone(),
            pixels,
            tex,
            histogram,
        })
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
}
