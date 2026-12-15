use eframe::egui;

const README: &str = include_str!("../../README.md");

// Uproszczony Markdown wystarcza do README, więc nie dokładamy biblioteki do renderowania.
pub fn show(ctx: &egui::Context, open: &mut bool) {
    egui::Window::new("Pomoc")
        .open(open)
        .default_size([600.0, 500.0])
        .vscroll(true)
        .show(ctx, |ui| {
            let mut in_code = false;
            for line in README.lines() {
                if line.starts_with("```") {
                    in_code = !in_code;
                } else if in_code {
                    ui.monospace(line);
                } else if let Some(text) = line.strip_prefix("### ") {
                    ui.strong(text);
                } else if let Some(text) = line
                    .strip_prefix("## ")
                    .or_else(|| line.strip_prefix("# "))
                {
                    ui.add_space(8.0);
                    ui.heading(text);
                } else if line.is_empty() {
                    ui.add_space(4.0);
                } else {
                    let text = line.replace("**", "").replace('`', "");
                    match text.strip_prefix("- ") {
                        Some(item) => ui.label(format!("• {item}")),
                        None => ui.label(text),
                    };
                }
            }
        });
}
