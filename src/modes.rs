#[derive(PartialEq, Clone, Debug)]
pub enum EditMode {
    Brush,
    Whole,
}

#[derive(PartialEq, Clone, Debug)]
pub enum FilterMode {
    Null,
    Gamma,
    Brightness,
    Neg,
    Contrast,
    Own,
}

impl FilterMode {
    pub fn control_points_from_filter(&self) -> Option<Vec<(u32, u32)>> {
        match self {
            FilterMode::Null => Some(vec![(0, 0), (255, 255)]),
            FilterMode::Gamma => Some(vec![(0, 0), (40, 140), (255, 255)]),
            FilterMode::Brightness => Some(vec![(0, 60), (195, 255), (255, 255)]),
            FilterMode::Neg => Some(vec![(0, 255), (255, 0)]),
            FilterMode::Contrast => Some(vec![(0, 0), (100, 40), (155, 215), (255, 255)]),
            FilterMode::Own => None,
        }
    }
}
