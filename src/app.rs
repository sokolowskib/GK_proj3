use crate::gradient;
use crate::loaded_image::LoadedImage;
use crate::lut;
use crate::ui::{curve_editor, help, histograms};

use crate::modes::{EditMode, FilterMode};
use eframe::egui;

pub struct App {
    edit_mode: EditMode,
    filter_mode: FilterMode,
    radius: u32,
    control_points: Vec<(u32, u32)>,
    image: Option<LoadedImage>,
    dragged_point: Option<usize>,
    help_open: bool,
}
impl Default for App {
    fn default() -> Self {
        Self {
            edit_mode: EditMode::Whole,
            filter_mode: FilterMode::Null,
            radius: 50,
            control_points: vec![(0, 0), (255, 255)],
            image: None,
            dragged_point: None,
            help_open: false,
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame) {
        if ui.input(|i| i.key_pressed(egui::Key::F1)) {
            self.help_open = !self.help_open;
        }

        egui::Panel::top("menu").show(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("Otwórz").clicked()
                        && let Some(path) = rfd::FileDialog::new()
                            .add_filter("Obrazy", &["png", "jpg", "jpeg", "bmp"])
                            .pick_file()
                    {
                        match LoadedImage::open(&path, ui.ctx()) {
                            Ok(img) => self.image = Some(img),
                            Err(e) => eprintln!("{e}"),
                        }
                    }
                    if ui.button("Generuj obraz").clicked() {
                        self.image = Some(LoadedImage::new(gradient::generate(), ui.ctx()));
                    }
                });
                if ui.button("Pomoc (F1)").clicked() {
                    self.help_open = true;
                }
            });
        });
        help::show(ui.ctx(), &mut self.help_open);

        let edit_mode = self.edit_mode.clone();
        egui::Panel::right("ustawienia").show(ui, |ui| {
            ui.heading("Tryb");
            ui.radio_value(&mut self.edit_mode, EditMode::Whole, "Cały obraz");
            ui.radio_value(&mut self.edit_mode, EditMode::Brush, "Pędzel");
            ui.add(egui::Slider::new(&mut self.radius, 5..=255).text("Promień"));
            if ui.button("Przywróć oryginał").clicked() {
                self.filter_mode = FilterMode::Null;
                self.control_points = self.filter_mode.control_points_from_filter().unwrap();
                if let Some(img) = &mut self.image {
                    img.apply(&lut::from_bezier(&self.control_points));
                }
            }

            if edit_mode != self.edit_mode
                && self.edit_mode == EditMode::Whole
                && let Some(img) = &mut self.image
            {
                img.apply(&lut::from_bezier(&self.control_points));
            }
            ui.separator();

            let old_filter = self.filter_mode.clone();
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
            if old_filter != self.filter_mode
                && let Some(points) = self.filter_mode.control_points_from_filter()
            {
                self.control_points = points;
                if let Some(img) = &mut self.image
                    && self.edit_mode == EditMode::Whole
                {
                    img.apply(&lut::from_bezier(&self.control_points));
                }
            }

            if curve_editor::show(ui, &mut self.control_points, &mut self.dragged_point) {
                self.filter_mode = FilterMode::Own;
                if let Some(img) = &mut self.image
                    && self.edit_mode == EditMode::Whole
                {
                    img.apply(&lut::from_bezier(&self.control_points));
                }
            }
        });

        histograms::show(ui, self.image.as_ref().map(|img| img.histogram()));

        egui::CentralPanel::default_margins().show(ui, |ui| {
            if let Some(tex) = self.image.as_ref().map(|img| img.texture()) {
                let response = ui.add(
                    egui::Image::new(tex)
                        .shrink_to_fit()
                        .sense(egui::Sense::click_and_drag()),
                );

                let [w, h] = tex.resolution();
                if self.edit_mode == EditMode::Brush
                    && let Some(pos) = response.hover_pos()
                {
                    let radius = self.radius as f32 * response.rect.width() / w as f32;
                    ui.painter()
                        .circle_stroke(pos, radius, (1.0, egui::Color32::WHITE));
                }

                if self.edit_mode == EditMode::Brush
                    && (response.dragged() || response.clicked())
                    && let Some(pos) = response.interact_pointer_pos()
                {
                    let sth = (pos - response.rect.min) / response.rect.size();
                    if sth.x > 0.0 && sth.x < 1.0 && sth.y > 0.0 && sth.y < 1.0 {
                        let pixel = ((sth.x * w as f32) as u32, (sth.y * h as f32) as u32);
                        if let Some(img) = &mut self.image {
                            img.apply_in_brush(
                                pixel.0,
                                pixel.1,
                                self.radius,
                                &lut::from_bezier(&self.control_points),
                            );
                        }
                    }
                }
            } else {
                ui.label("brak obrazu");
            }
        });
    }
}
