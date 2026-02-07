use crate::types::color::Color;

#[derive(Debug, Default, Clone)]
pub enum Size {
    #[default]
    Fit,
    Grow,
    Fixed(usize),
    Percent(f32)
}
#[derive(Debug, Default)]
pub enum Align {
    #[default]
    TopLeft,
    Top,
    TopRight,
    Left,
    Center,
    Right,
    BotLeft,
    Bot,
    BotRight,
}
#[derive(Debug, Default)]
pub enum Dir {
    #[default]
    Horizontal,
    Vertical,
}
#[derive(Debug, Default)]
pub struct DivConfig {
    pub w: Size,
    pub h: Size,
    pub gap: usize,
    pub align: Align,
    pub dir: Dir,
    pub bg: Color,
    pub minw: Option<usize>,
    pub minh: Option<usize>,
    pub maxw: Option<usize>,
    pub maxh: Option<usize>,
    pub pt: usize,
    pub pb: usize,
    pub pl: usize,
    pub pr: usize,
}

#[derive(Debug, Default)]
pub enum Overflow {
    #[default]
    Wrap,
    Truncate,
    Ellipsis
}
#[derive(Debug, Default)]
pub struct LabelConfig {
    pub text: String,
    pub fg: Color,
    pub bg: Color,
    pub overflow: Overflow
}
