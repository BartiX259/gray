use crate::types::config::{Align, Dir, DivConfig, LabelConfig, Size};

#[derive(Debug)]
pub enum Node {
    Div(Div),
    Label(Label)
}

#[derive(Debug, Default)]
pub struct Div {
    pub cfg: DivConfig,
    pub parent: usize,
    pub children: Vec<usize>,
    pub width: usize,
    pub height: usize,
    pub x: usize,
    pub y: usize,
    pub min_width: usize,
    pub max_width: usize,
    pub min_height: usize,
    pub max_height: usize
}

#[derive(Debug, Default)]
pub struct Label {
    pub cfg: LabelConfig,
    pub parent: usize,
    pub width: usize,
    pub height: usize,
    pub lines: Vec<String>,
    pub x: usize,
    pub y: usize,
    pub min_width: usize,
    pub max_width: usize,
    pub min_height: usize,
    pub max_height: usize
}

fn i32_to_usize(i: i32) -> usize {
    if i == i32::MAX { usize::MAX } else { i as usize }
}
fn pad(p_dir: i32, p: i32) -> usize {
    if p_dir == 0 { p as usize } else { p_dir as usize }
}

impl Node {
    pub fn parent(&self) -> usize {
        match self {
            Node::Div(d) => d.parent,
            Node::Label(l) => l.parent,
        }
    }
    pub fn children(&self) -> &[usize] {
        match self {
            Node::Div(d) => &d.children,
            Node::Label(_) => &[],
        }
    }
    pub fn add_child(&mut self, child: usize) {
        match self {
            Node::Div(d) => d.children.push(child),
            _ => (),
        }
    }

    pub fn width(&self) -> usize {
        match self {
            Node::Div(d) => d.width,
            Node::Label(l) => l.width,
        }
    }
    pub fn set_width(&mut self, width: usize) {
        match self {
            Node::Div(d) => d.width = width,
            Node::Label(l) => l.width = width,
        }
    }
    pub fn min_width(&self) -> usize {
        match self {
            Node::Div(d) => d.min_width,
            Node::Label(l) => l.min_width,
        }
    }
    pub fn set_min_width(&mut self, min_width: usize) {
        match self {
            Node::Div(d) => d.min_width = min_width,
            Node::Label(l) => l.min_width = min_width,
        }
    }
    pub fn max_width(&self) -> usize {
        match self {
            Node::Div(d) => d.max_width,
            Node::Label(l) => l.max_width,
        }
    }
    pub fn set_max_width(&mut self, max_width: usize) {
        match self {
            Node::Div(d) => d.max_width = max_width,
            Node::Label(l) => l.max_width = max_width,
        }
    }
    pub fn height(&self) -> usize {
        match self {
            Node::Div(d) => d.height,
            Node::Label(l) => l.height,
        }
    }
    pub fn set_height(&mut self, height: usize) {
        match self {
            Node::Div(d) => d.height = height,
            Node::Label(l) => l.height = height,
        }
    }
    pub fn min_height(&self) -> usize {
        match self {
            Node::Div(d) => d.min_height,
            Node::Label(l) => l.min_height,
        }
    }
    pub fn set_min_height(&mut self, min_height: usize) {
        match self {
            Node::Div(d) => d.min_height = min_height,
            Node::Label(l) => l.min_height = min_height,
        }
    }
    pub fn max_height(&self) -> usize {
        match self {
            Node::Div(d) => d.max_height,
            Node::Label(l) => l.max_height,
        }
    }
    pub fn set_max_height(&mut self, max_height: usize) {
        match self {
            Node::Div(d) => d.max_height = max_height,
            Node::Label(l) => l.max_height = max_height,
        }
    }
    pub fn pos(&self) -> (usize, usize) {
        match self {
            Node::Div(d) => (d.x, d.y),
            Node::Label(l) => (l.x, l.y)
        }
    }
    pub fn set_pos(&mut self, x: usize, y: usize) {
        match self {
            Node::Div(d) => { d.x = x; d.y = y },
            Node::Label(l) => { l.x = x; l.y = y }
        }
    }

    pub fn dir(&self) -> &Dir {
        match self {
            Node::Div(d) => &d.cfg.dir,
            Node::Label(_) => &Dir::Horizontal,
        }
    }
    pub fn padding(&self) -> (usize, usize, usize, usize) {
        match self {
            Node::Div(d) => (pad(d.cfg.pt, d.cfg.p), pad(d.cfg.pb, d.cfg.p), pad(d.cfg.pl, d.cfg.p), pad(d.cfg.pr, d.cfg.p)),
            Node::Label(_) => (0, 0, 0, 0),
        }
    }
    pub fn child_gap(&self) -> usize {
        match self {
            Node::Div(d) => d.cfg.gap as usize,
            Node::Label(_) => 0,
        }
    }
    pub fn align(&self) -> Align {
        match self {
            Node::Div(d) => d.cfg.align.clone(),
            Node::Label(_) => Default::default()
        }
    }
    pub fn cfg_width(&self) -> Size {
        match self {
            Node::Div(d) => d.cfg.w.clone(),
            Node::Label(l) => Size::Fixed(l.cfg.text.len()),
        }
    }
    pub fn cfg_height(&self) -> Size {
        match self {
            Node::Div(d) => d.cfg.h.clone(),
            Node::Label(l) => Size::Fixed(l.height), // Text will be wrapped by the time this is called
        }
    }
    pub fn cfg_min_width(&self) -> usize {
        match self {
            Node::Div(d) => i32_to_usize(d.cfg.minw),
            Node::Label(l) => l.cfg.text.split_whitespace().map(|str| str.len()).max().unwrap_or(0)
        }
    }
    pub fn cfg_max_width(&self) -> usize {
        match self {
            Node::Div(d) => i32_to_usize(d.cfg.maxw),
            Node::Label(_) => usize::MAX // Max width gets set automatically
        }
    }
    pub fn cfg_min_height(&self) -> usize {
        match self {
            Node::Div(d) => i32_to_usize(d.cfg.minh),
            Node::Label(_) => 1
        }
    }
    pub fn cfg_max_height(&self) -> usize {
        match self {
            Node::Div(d) => i32_to_usize(d.cfg.maxh),
            Node::Label(_) => usize::MAX // Max height gets set automatically
        }
    }
}
