pub fn neg() -> [u8; 256] {
    std::array::from_fn(|i| (255 - i) as u8)
}

fn point_from_control_points(vec: &Vec<(u32, u32)>, t: f64) -> (f64, f64) {
    let mut control_points: Vec<(f64, f64)> = Vec::new();
    for (x, y) in vec.iter() {
        control_points.push((*x as f64, *y as f64));
    }

    while control_points.len() > 1 {
        control_points = control_points
            .windows(2)
            .map(|w| {
                let a = w[0];
                let b = w[1];
                let nx = (1.0 - t) * a.0 + t * b.0;
                let ny = (1.0 - t) * a.1 + t * b.1;
                (nx, ny)
            })
            .collect();
    }
    control_points[0]
}

const STEP_COUNT: u32 = 2048;

pub fn from_bezier(control_points: &Vec<(u32, u32)>) -> [u8; 256] {
    let mut arr: [u8; 256] = std::array::from_fn(|i| i as u8);
    for step in 0..=STEP_COUNT {
        let t: f64 = step as f64 / STEP_COUNT as f64;
        let (x, y) = point_from_control_points(control_points, t);
        let i = x.round().clamp(0.0, 255.0) as usize;
        let val = y.round().clamp(0.0, 255.0) as u8;
        arr[i] = val;
    }
    arr
}
