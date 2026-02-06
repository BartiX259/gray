use crate::types::config::{DivConfig, LabelConfig};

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
    pub width: usize
}

#[derive(Debug, Default)]
pub struct Label {
    pub cfg: LabelConfig,
    pub parent: usize,
    pub width: usize
}

impl Node {
    pub fn parent(&self) -> usize {
        match self {
            Node::Div(d) => d.parent,
            Node::Label(l) => l.parent,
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
}
