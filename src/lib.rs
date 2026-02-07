use std::cell::RefCell;
use crate::types::{config::{Dir, DivConfig, LabelConfig, Size}, node::{Div, Label, Node}};

pub mod types;
mod macros;


pub struct Context {
    nodes: Vec<Node>,
    parent_stack: Vec<usize>,
    reverse_walk_order: Vec<usize>
}

impl Context {
    pub fn new(w: usize, h: usize) -> Self {
        // Initialize with root div
        Self { nodes: vec![Node::Div(Div { cfg: DivConfig { w: Size::Fixed(w), h: Size::Fixed(h), ..Default::default() }, ..Default::default() })], parent_stack: vec![0], reverse_walk_order: vec![] }
    }
    pub fn begin_div(&mut self, cfg: DivConfig) {
        let id = self.nodes.len();
        let parent_id = self.parent_stack[self.parent_stack.len() - 1];
        let parent = &mut self.nodes[parent_id];
        parent.add_child(id);
        self.nodes.push(Node::Div(Div { cfg, parent: parent_id, ..Default::default() }));
        self.parent_stack.push(id);
    }
    pub fn end_div(&mut self) {
        let id = self.parent_stack.pop().unwrap();
        self.reverse_walk_order.push(id);
    }
    pub fn label(&mut self, cfg: LabelConfig) {
        let id = self.nodes.len();
        let parent_id = self.parent_stack[self.parent_stack.len() - 1];
        let parent = &mut self.nodes[parent_id];
        parent.add_child(id);
        self.nodes.push(Node::Label(Label { cfg, parent: parent_id, ..Default::default() }));
        self.reverse_walk_order.push(id);
    }

    pub fn build(&mut self) {
        self.reverse_walk_order.push(0);
        self.reverse_walk(Self::fit_width);
        self.walk(Self::grow_width);
        self.print_result();
    }

    fn fit_width(node: &mut Node, parent: &mut Node) {
        let mut add_width = 0;
        let (_, _, pl, pr) = node.padding();
        add_width += pl + pr;
        if let Dir::Horizontal = node.dir() {
            add_width += (node.children().len().max(1) - 1) * node.child_gap();
        }
        node.set_width(node.width() + add_width);
        if let Size::Fixed(w) = node.cfg_width() {
            node.set_width(node.width().max(w));
        }
        if let Dir::Horizontal = parent.dir() {
            parent.set_width(parent.width() + node.width());
        } else {
            parent.set_width(parent.width().max(node.width()));
        }
    }

    fn grow_width(node: &mut Node, mut children: Vec<&mut Node>) {
        let growable_indices: Vec<usize> = children.iter()
            .enumerate()
            .filter(|(_, c)| matches!(c.cfg_width(), Size::Grow))
            .map(|(i, _)| i)
            .collect();
        if growable_indices.is_empty() {
            return;
        }
        if let Dir::Vertical = node.dir() {
            let width = node.width();
            for &i in &growable_indices {
                children[i].set_width(width);
            }
            return;
        }
        let mut remaining = node.width();
        let (_, _, pl, pr) = node.padding();
        remaining -= pl + pr;
        remaining -= (children.len() - 1) * node.child_gap();
        let child_width: usize = children.iter().map(|c| c.width()).sum();
        remaining -= child_width;
        while remaining > 0 {
            let mut smallest = usize::MAX;
            let mut second_smallest = usize::MAX;
            for &i in &growable_indices {
                let growable = &children[i];
                let width = growable.width();
                if width < smallest {
                    second_smallest = smallest;
                    smallest = width;
                } else if width < second_smallest {
                    second_smallest = width;
                }
            }
            let add_width = (second_smallest - smallest).min(remaining / growable_indices.len());
            for &i in &growable_indices {
                let growable = &children[i];
                let width = growable.width();
                if width == smallest {
                    children[i].set_width(width + add_width);
                    remaining -= add_width;
                }
            }
        }
    }

    fn print_result(&self) {
        let mut parent_stack = vec![self.nodes.len()];
        let mut indent = 0;
        for i in 0..self.nodes.len() {
            let node = &self.nodes[i];
            for _ in 0..indent {
                print!("  ");
            }
            match node {
                Node::Div(_) => print!("Div"),
                Node::Label(_) => print!("Label")
            }
            print!(" width {}", node.width());
            let len = node.children().len();
            if len == 0 {
                println!();
            }
            let mut remaining = parent_stack.pop().unwrap();
            while remaining == 0 {
                for _ in 0..indent {
                    print!("  ");
                }
                println!("}}");
                indent -= 1;
                remaining = parent_stack.pop().unwrap_or(usize::MAX);
            }
            if remaining != usize::MAX {
                remaining -= 1;
                parent_stack.push(remaining);
            }
            if len > 0 {
                println!(" {{");
                indent += 1;
                parent_stack.push(len);
            }
        }
        for _ in 0..parent_stack.len() - 1 {
            indent -= 1;
            for _ in 0..indent {
                print!("  ");
            }
            println!("}}");
        }
    }
}

// Black magic until end of file

thread_local! {
    static CURRENT_CTX: RefCell<Option<Context>> = RefCell::new(None);
}
impl Context {
    pub fn scoped<F, R>(mut ctx: Context, f: F) -> (Context, R) 
    where F: FnOnce() -> R 
    {
        CURRENT_CTX.with(|slot| *slot.borrow_mut() = Some(ctx));
        let result = f();
        let finished_ctx = CURRENT_CTX.with(|slot| slot.borrow_mut().take().unwrap());
        (finished_ctx, result)
    }
    pub fn with_current<F, R>(f: F) -> R 
    where F: FnOnce(&mut Context) -> R 
    {
        CURRENT_CTX.with(|slot| {
            let mut opt = slot.borrow_mut();
            let ctx = opt.as_mut().expect("Macro called outside of gray! block");
            f(ctx)
        })
    }
    fn walk<F>(&mut self, mut f: F) 
    where F: FnMut(&mut Node, Vec<&mut Node>) 
    {
        let ptr = self.nodes.as_mut_ptr();
        for &id in self.reverse_walk_order.iter().rev() {
            unsafe {
                let node = &mut *ptr.add(id);
                let children: Vec<&mut Node> = node.children()
                    .iter()
                    .map(|&child_id| &mut *ptr.add(child_id))
                    .collect();
                f(node, children);
            }
        }
    }
    fn reverse_walk<F>(&mut self, mut f: F) 
    where F: FnMut(&mut Node, &mut Node) 
    {
        let mut tmp_parent = Node::Div(Div { ..Default::default() });
        for i in 0..self.reverse_walk_order.len() {
            let id = self.reverse_walk_order[i];
            let parent_id = self.nodes[id].parent();
            let (child, parent) = if id == parent_id {
                (&mut self.nodes[id], &mut tmp_parent)
            } else if id < parent_id {
                let (left, right) = self.nodes.split_at_mut(parent_id);
                (&mut left[id], &mut right[0])
            } else {
                let (left, right) = self.nodes.split_at_mut(id);
                (&mut right[0], &mut left[parent_id])
            };
            f(child, parent);
        }
    }
}
