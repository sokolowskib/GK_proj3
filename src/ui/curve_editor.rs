use std::f32::INFINITY;

use eframe::egui::{self, Pos2};

use crate::lut;

pub fn show(
    ui: &mut egui::Ui,
    control_points: &mut Vec<(u32, u32)>,
    idx: &mut Option<usize>,
) -> bool {
    let mut changed = false;
    let (response, painter): (egui::Response, egui::Painter) =
        ui.allocate_painter(egui::vec2(256.0, 256.0), egui::Sense::click_and_drag());

    if response.drag_started() {
        if let Some(pos) = response.interact_pointer_pos() {
            let mut best_dist = INFINITY;

            for (i, (x, y)) in control_points.iter().enumerate() {
                let other_pos = plot_to_screen(*x as f32, *y as f32, &response);
                let dist = pos.distance(other_pos);
                if dist < best_dist && dist < 14.0 {
                    best_dist = dist;
                    *idx = Some(i);
                }
            }
        }
    }

    if response.dragged() {
        if let Some(i) = idx {
            if let Some(pos) = response.interact_pointer_pos() {
                let (x, y) = screen_to_plot(pos, &response);
                control_points[*i] = (x, y);
                changed = true;
            }
        }
    }

    if response.drag_stopped() {
        *idx = None;
    }

    painter.rect_stroke(
        response.rect,
        0.0,
        (1.0, egui::Color32::GRAY),
        egui::StrokeKind::Inside,
    );
    let curve = lut::from_bezier(control_points);
    let curve_vec: Vec<(usize, u8)> = curve
        .into_iter()
        .enumerate()
        .map(|(i, val)| (i, val))
        .collect();

    let positions: Vec<Pos2> = curve_vec
        .iter()
        .map(|(x, y)| plot_to_screen(*x as f32, *y as f32, &response))
        .collect();

    painter.line(positions, (2.0, egui::Color32::WHITE));
    for (x, y) in control_points {
        let position = plot_to_screen(*x as f32, *y as f32, &response);
        painter.circle_filled(position, 4.0, egui::Color32::RED);
    }
    changed
}

fn plot_to_screen(x: f32, y: f32, response: &egui::Response) -> Pos2 {
    response
        .rect
        .lerp_inside(egui::vec2(x / 255.0, 1.0 - y / 255.0))
}

fn screen_to_plot(pos: Pos2, response: &egui::Response) -> (u32, u32) {
    let coords = (pos - response.rect.min) / response.rect.size();
    let x = (coords[0] * 255.0).round().clamp(0.0, 255.0);
    let y = ((1.0 - coords[1]) * 255.0).round().clamp(0.0, 255.0);
    (x as u32, y as u32)
}
