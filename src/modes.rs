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
