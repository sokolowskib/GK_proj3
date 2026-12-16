#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Space {
    Rgb,
    Hsv,
    Lab,
    OkLab,
}

impl Space {
    pub const ALL: [Space; 4] = [Space::Rgb, Space::Hsv, Space::Lab, Space::OkLab];

    pub fn name(self) -> &'static str {
        match self {
            Space::Rgb => "RGB",
            Space::Hsv => "HSV",
            Space::Lab => "Lab",
            Space::OkLab => "OkLab",
        }
    }
}

type Color = [f32; 3];
type Matrix = [[f32; 3]; 3];

pub fn interpolate(a: [u8; 3], b: [u8; 3], space: Space, t: f32) -> [u8; 3] {
    let mut ca = to_space(space, a.map(|v| v as f32 / 255.0));
    let mut cb = to_space(space, b.map(|v| v as f32 / 255.0));

    // Szarość nie ma odcienia, więc bierzemy go z drugiego końca, żeby przejście nie zawracało przez czerwony.
    if space == Space::Hsv {
        if ca[1] == 0.0 {
            ca[0] = cb[0];
        }
        if cb[1] == 0.0 {
            cb[0] = ca[0];
        }
    }

    let c = std::array::from_fn(|i| ca[i] + t * (cb[i] - ca[i]));
    from_space(space, c).map(|v| (v * 255.0).round().clamp(0.0, 255.0) as u8)
}

fn to_space(space: Space, rgb: Color) -> Color {
    match space {
        Space::Rgb => rgb,
        Space::Hsv => rgb_to_hsv(rgb),
        Space::Lab => xyz_to_lab(mul(RGB_TO_XYZ, rgb.map(srgb_to_linear))),
        Space::OkLab => {
            let lms = mul(RGB_TO_LMS, rgb.map(srgb_to_linear));
            mul(LMS_TO_OKLAB, lms.map(f32::cbrt))
        }
    }
}

fn from_space(space: Space, c: Color) -> Color {
    match space {
        Space::Rgb => c,
        Space::Hsv => hsv_to_rgb(c),
        Space::Lab => mul(XYZ_TO_RGB, lab_to_xyz(c)).map(linear_to_srgb),
        Space::OkLab => {
            let lms = mul(OKLAB_TO_LMS, c).map(|v| v * v * v);
            mul(LMS_TO_RGB, lms).map(linear_to_srgb)
        }
    }
}

fn mul(m: Matrix, v: Color) -> Color {
    m.map(|row| row[0] * v[0] + row[1] * v[1] + row[2] * v[2])
}

fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(c: f32) -> f32 {
    if c <= 0.0031308 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

fn rgb_to_hsv([r, g, b]: Color) -> Color {
    let max = r.max(g).max(b);
    let d = max - r.min(g).min(b);
    let h = if d == 0.0 {
        0.0
    } else if max == r {
        60.0 * ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    let s = if max == 0.0 { 0.0 } else { d / max };
    [h, s, max]
}

fn hsv_to_rgb([h, s, v]: Color) -> Color {
    let c = v * s;
    let sector = h.rem_euclid(360.0) / 60.0;
    let x = c * (1.0 - (sector % 2.0 - 1.0).abs());
    let [r, g, b] = match sector as u32 {
        0 => [c, x, 0.0],
        1 => [x, c, 0.0],
        2 => [0.0, c, x],
        3 => [0.0, x, c],
        4 => [x, 0.0, c],
        _ => [c, 0.0, x],
    };
    let m = v - c;
    [r + m, g + m, b + m]
}

const RGB_TO_XYZ: Matrix = [
    [0.4124564, 0.3575761, 0.1804375],
    [0.2126729, 0.7151522, 0.0721750],
    [0.0193339, 0.1191920, 0.9503041],
];

const XYZ_TO_RGB: Matrix = [
    [3.2404542, -1.5371385, -0.4985314],
    [-0.9692660, 1.8760108, 0.0415560],
    [0.0556434, -0.2040259, 1.0572252],
];

const WHITE_D65: Color = [0.95047, 1.0, 1.08883];
const DELTA: f32 = 6.0 / 29.0;

fn lab_f(t: f32) -> f32 {
    if t > DELTA * DELTA * DELTA {
        t.cbrt()
    } else {
        t / (3.0 * DELTA * DELTA) + 4.0 / 29.0
    }
}

fn lab_f_inv(t: f32) -> f32 {
    if t > DELTA {
        t * t * t
    } else {
        3.0 * DELTA * DELTA * (t - 4.0 / 29.0)
    }
}

fn xyz_to_lab(xyz: Color) -> Color {
    let [fx, fy, fz] = std::array::from_fn(|i| lab_f(xyz[i] / WHITE_D65[i]));
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

fn lab_to_xyz([l, a, b]: Color) -> Color {
    let fy = (l + 16.0) / 116.0;
    let f = [fy + a / 500.0, fy, fy - b / 200.0];
    std::array::from_fn(|i| lab_f_inv(f[i]) * WHITE_D65[i])
}

// Macierze OkLab
const RGB_TO_LMS: Matrix = [
    [0.4122214708, 0.5363325363, 0.0514459929],
    [0.2119034982, 0.6806995451, 0.1073969566],
    [0.0883024619, 0.2817188376, 0.6299787005],
];

const LMS_TO_OKLAB: Matrix = [
    [0.2104542553, 0.7936177850, -0.0040720468],
    [1.9779984951, -2.4285922050, 0.4505937099],
    [0.0259040371, 0.7827717662, -0.8086757660],
];

const OKLAB_TO_LMS: Matrix = [
    [1.0, 0.3963377774, 0.2158037573],
    [1.0, -0.1055613458, -0.0638541728],
    [1.0, -0.0894841775, -1.2914855480],
];

const LMS_TO_RGB: Matrix = [
    [4.0767416621, -3.3077115913, 0.2309699292],
    [-1.2684380046, 2.6097574011, -0.3413193965],
    [-0.0041960863, -0.7034186147, 1.7076147010],
];

#[cfg(test)]
mod tests {
    use super::*;

    const COLORS: [[u8; 3]; 6] = [
        [255, 0, 0],
        [0, 255, 0],
        [0, 0, 255],
        [255, 255, 255],
        [0, 0, 0],
        [12, 200, 77],
    ];

    #[test]
    fn ends_of_interpolation_are_exact_colors() {
        for space in Space::ALL {
            for a in COLORS {
                for b in COLORS {
                    assert_eq!(interpolate(a, b, space, 0.0), a, "{space:?} {a:?}");
                    assert_eq!(interpolate(a, b, space, 1.0), b, "{space:?} {b:?}");
                }
            }
        }
    }

    #[test]
    fn white_in_lab_and_oklab() {
        let lab = to_space(Space::Lab, [1.0; 3]);
        let oklab = to_space(Space::OkLab, [1.0; 3]);
        assert!((lab[0] - 100.0).abs() < 0.01 && lab[1].abs() < 0.01 && lab[2].abs() < 0.01);
        assert!((oklab[0] - 1.0).abs() < 0.001 && oklab[1].abs() < 0.001 && oklab[2].abs() < 0.001);
    }
}
