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

    if response.drag_started()
        && let Some(pos) = response.interact_pointer_pos()
    {
        *idx = nearest(control_points, pos, &response);
    }

    if response.dragged()
        && let Some(i) = idx
        && let Some(pos) = response.interact_pointer_pos()
    {
        let (x, y) = screen_to_plot(pos, &response);
        control_points[*i] = (x, y);
        changed = true;
    }
    if response.clicked()
        && let Some(pos) = response.interact_pointer_pos()
    {
        let (x, y) = screen_to_plot(pos, &response);
        let index_of_new_point = control_points.iter().position(|p| p.0 > x);
        if let Some(idx) = index_of_new_point {
            control_points.insert(idx, (x, y));
            changed = true;
        }
    }
    if response.secondary_clicked()
        && let Some(pos) = response.interact_pointer_pos()
    {
        let index_to_delete = nearest(control_points, pos, &response);
        if let Some(idx) = index_to_delete
            && (idx != 0 && idx != control_points.len() - 1)
        {
            control_points.remove(idx);
            changed = true;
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
    let curve_vec: Vec<(usize, u8)> = lut::from_bezier(control_points)
        .into_iter()
        .enumerate()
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

fn nearest(control_points: &[(u32, u32)], pos: Pos2, response: &egui::Response) -> Option<usize> {
    let mut best_dist = f32::INFINITY;
    let mut idx: Option<usize> = None;

    for (i, (x, y)) in control_points.iter().enumerate() {
        let other_pos = plot_to_screen(*x as f32, *y as f32, response);
        let dist = pos.distance(other_pos);
        if dist < best_dist && dist < 14.0 {
            best_dist = dist;
            idx = Some(i);
        }
    }
    idx
}
