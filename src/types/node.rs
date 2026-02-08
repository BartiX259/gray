use crate::types::config::{Dir, DivConfig, LabelConfig, Size};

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
    pub min_height: usize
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
    pub min_height: usize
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
            Node::Div(d) => (d.cfg.pt as usize, d.cfg.pb as usize, d.cfg.pl as usize, d.cfg.pr as usize),
            Node::Label(_) => (0, 0, 0, 0),
        }
    }
    pub fn child_gap(&self) -> usize {
        match self {
            Node::Div(d) => d.cfg.gap as usize,
            Node::Label(_) => 0,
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
            Node::Div(d) => d.cfg.minw as usize,
            Node::Label(l) => l.cfg.text.split_whitespace().map(|str| str.len()).max().unwrap_or(0)
        }
    }
    pub fn cfg_min_height(&self) -> usize {
        match self {
            Node::Div(d) => d.cfg.minh as usize,
            Node::Label(_) => 1
        }
    }
}
