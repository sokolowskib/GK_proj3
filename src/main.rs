use eframe::egui;
use proj3::app::App;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1200.0, 700.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Filtr barw",
        options,
        Box::new(|_cc| Ok(Box::new(App::default()))),
    )
}
