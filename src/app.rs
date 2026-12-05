use crate::loaded_image::LoadedImage;
use crate::lut;
use crate::ui::histograms;

use crate::modes::{EditMode, FilterMode};
use eframe::egui;

pub struct App {
    edit_mode: EditMode,
    filter_mode: FilterMode,
    radius: u64,
    control_points: Vec<(u32, u32)>,
    image: Option<LoadedImage>,
}
impl Default for App {
    fn default() -> Self {
        Self {
            edit_mode: EditMode::Whole,
            filter_mode: FilterMode::Null,
            radius: 50,
            control_points: vec![(0, 0), (255, 255)],
            image: None,
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, frame: &mut eframe::Frame) {
        egui::Panel::top("menu").show(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("Otwórz").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Obrazy", &["png", "jpg", "jpeg", "bmp"])
                            .pick_file()
                        {
                            match LoadedImage::open(&path, ui.ctx()) {
                                Ok(img) => self.image = Some(img),
                                Err(e) => eprintln!("{e}"),
                            }
                        }
                    }
                })
            });
        });

        egui::Panel::right("ustawienia").show(ui, |ui| {
            ui.heading("Tryb");
            ui.radio_value(&mut self.edit_mode, EditMode::Whole, "Cały obraz");
            ui.radio_value(&mut self.edit_mode, EditMode::Brush, "Pędzel");
            ui.add(egui::Slider::new(&mut self.radius, 5..=255).text("Promień"));
            ui.separator();
            ui.heading("Filtr");
            ui.radio_value(&mut self.filter_mode, FilterMode::Null, "Brak filtra");
            ui.radio_value(&mut self.filter_mode, FilterMode::Gamma, "Gamma");
            ui.radio_value(&mut self.filter_mode, FilterMode::Brightness, "Jasność");
            ui.radio_value(&mut self.filter_mode, FilterMode::Neg, "Negacja");
            ui.radio_value(
                &mut self.filter_mode,
                FilterMode::Contrast,
                "Zmiana kontrastu",
            );
            ui.radio_value(&mut self.filter_mode, FilterMode::Own, "Własna funkcja");
            ui.separator();
            if ui.button("Zastosuj").clicked() {
                if let Some(img) = &mut self.image {
                    img.apply(&lut::neg());
                }
            }
        });

        histograms::show(ui, self.image.as_ref().map(|img| img.histogram()));

        egui::CentralPanel::default_margins().show(ui, |ui| {
            if let Some(tex) = self.image.as_ref().map(|img| img.texture()) {
                ui.add(egui::Image::new(tex).shrink_to_fit());
            } else {
                ui.label("brak obrazu");
            }
        });
    }
}
