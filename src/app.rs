use crate::histogram;
use eframe::egui::TextureHandle;
use image::RgbaImage;

use crate::modes::{EditMode, FilterMode};
use eframe::egui;

pub struct App {
    edit_mode: EditMode,
    filter_mode: FilterMode,
    radius: u64,
    control_points: Vec<(u32, u32)>,
    pixels: Option<RgbaImage>,
    texture_handle: Option<TextureHandle>,
    r: Option<Vec<u32>>,
    g: Option<Vec<u32>>,
    b: Option<Vec<u32>>,
}
impl Default for App {
    fn default() -> Self {
        Self {
            edit_mode: EditMode::Whole,
            filter_mode: FilterMode::Null,
            radius: 50,
            control_points: vec![(0, 0), (255, 255)],
            pixels: None,
            texture_handle: None,
            r: None,
            g: None,
            b: None,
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
                            match image::open(&path) {
                                Ok(image) => {
                                    // same pixele, RgbaImage
                                    let pixels = image.to_rgba8();
                                    //uchwyt na obraz zrenderowany przez gpu
                                    self.texture_handle = Some(ui.ctx().load_texture(
                                        "obraz",
                                        egui::ColorImage::from_rgba_unmultiplied(
                                            [pixels.width() as usize, pixels.height() as usize],
                                            pixels.as_raw(),
                                        ),
                                        egui::TextureOptions::default(),
                                    ));
                                    let (r, g, b) = histogram::create(&pixels);
                                    self.r = Some(r);
                                    self.g = Some(g);
                                    self.b = Some(b);
                                    self.pixels = Some(pixels);
                                }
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
                println!("zastosuj!");
            }
        });

        egui::Panel::right("histogramy")
            .min_size(250.0)
            .show(ui, |ui| {
                if let Some(r) = &self.r
                    && let Some(g) = &self.g
                    && let Some(b) = &self.b
                {
                    let r_hist = histogram::make_bars(r);
                    let g_hist = histogram::make_bars(g);
                    let b_hist = histogram::make_bars(b);

                    let r_chart = egui_plot::BarChart::new("R", r_hist).color(egui::Color32::RED);
                    let g_chart = egui_plot::BarChart::new("G", g_hist).color(egui::Color32::GREEN);
                    let b_chart = egui_plot::BarChart::new("B", b_hist).color(egui::Color32::BLUE);
                    egui_plot::Plot::new("hist_r")
                        .height(150.0)
                        .allow_zoom(false)
                        .allow_drag(false)
                        .allow_scroll(false)
                        .default_x_bounds(0.0, 255.0)
                        .show(ui, |plot_ui| plot_ui.bar_chart(r_chart));

                    egui_plot::Plot::new("hist_g")
                        .height(150.0)
                        .allow_zoom(false)
                        .allow_drag(false)
                        .allow_scroll(false)
                        .default_x_bounds(0.0, 255.0)
                        .show(ui, |plot_ui| plot_ui.bar_chart(g_chart));

                    egui_plot::Plot::new("hist_b")
                        .height(150.0)
                        .allow_zoom(false)
                        .allow_drag(false)
                        .allow_scroll(false)
                        .default_x_bounds(0.0, 255.0)
                        .show(ui, |plot_ui| plot_ui.bar_chart(b_chart));
                }
            });

        egui::CentralPanel::default_margins().show(ui, |ui| {
            if let Some(tex) = &self.texture_handle {
                ui.add(egui::Image::new(tex).shrink_to_fit());
            } else {
                ui.label("brak obrazu");
            }
        });
    }
}
