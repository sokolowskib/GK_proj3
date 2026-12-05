use eframe::egui;
use egui_plot::Bar;

use crate::histogram::Histogram;

pub fn make_bars(vec: &Vec<u32>) -> Vec<Bar> {
    vec.iter()
        .enumerate()
        .map(|(i, &val)| Bar::new(i as f64, val as f64))
        .collect()
}

fn plot(ui: &mut egui::Ui, name: &str, data: &Vec<u32>, color: egui::Color32) {
    let hist = make_bars(data);

    let chart = egui_plot::BarChart::new(name, hist).color(color);

    let id = format!("hist_{name}");
    egui_plot::Plot::new(id)
        .height(150.0)
        .allow_zoom(false)
        .allow_drag(false)
        .allow_scroll(false)
        .default_x_bounds(0.0, 255.0)
        .show(ui, |plot_ui| plot_ui.bar_chart(chart));
}

pub fn show(ui: &mut egui::Ui, histogram: Option<&Histogram>) {
    egui::Panel::right("histogramy")
        .min_size(250.0)
        .show(ui, |ui| {
            if let Some(h) = histogram {
                plot(ui, "R", &h.r, egui::Color32::RED);
                plot(ui, "G", &h.g, egui::Color32::GREEN);
                plot(ui, "B", &h.b, egui::Color32::BLUE);
            }
        });
}
