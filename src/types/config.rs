use crate::types::color::Color;

#[derive(Debug, Default, Clone)]
pub enum Size {
    #[default]
    Fit,
    Grow,
    Fixed(usize),
    Percent(f32)
}
#[derive(Debug, Default, Clone)]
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
#[derive(Debug)]
pub struct DivConfig {
    pub w: Size,
    pub h: Size,
    pub gap: i32,
    pub align: Align,
    pub dir: Dir,
    pub bg: Color,
    pub minw: i32,
    pub minh: i32,
    pub maxw: i32,
    pub maxh: i32,
    pub pt: i32,
    pub pb: i32,
    pub pl: i32,
    pub pr: i32,
    pub p: i32,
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
    pub overflow: Overflow
}

impl Default for DivConfig {
    fn default() -> Self {
        Self {
            w: Default::default(),
            h: Default::default(),
            gap: 0,
            align: Default::default(),
            dir: Default::default(),
            bg: Default::default(),
            minw: i32::MAX,
            minh: i32::MAX,
            maxw: i32::MAX, 
            maxh: i32::MAX,
            pt: 0,
            pb: 0,
            pl: 0,
            pr: 0,
            p: 0,
        }
    }
}
