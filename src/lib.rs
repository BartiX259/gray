use std::cell::RefCell;
use crate::types::{config::{DivConfig, LabelConfig}, node::{Node, Div, Label}};

pub mod types;
mod macros;


pub struct Context {
    nodes: Vec<Node>,
    parent_stack: Vec<usize>,
    reverse_bfs_order: Vec<usize>
}

impl Context {
    pub fn new() -> Self {
        // Initialize with root div
        Self { nodes: vec![Node::Div(Div { ..Default::default() })], parent_stack: vec![0], reverse_bfs_order: vec![] }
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
        self.reverse_bfs_order.push(id);
    }
    pub fn label(&mut self, cfg: LabelConfig) {
        let id = self.nodes.len();
        let parent_id = self.parent_stack[self.parent_stack.len() - 1];
        let parent = &mut self.nodes[parent_id];
        parent.add_child(id);
        self.nodes.push(Node::Label(Label { cfg, parent: parent_id, ..Default::default() }));
        self.reverse_bfs_order.push(id);
    }

    pub fn build(&mut self) {
        self.reverse_walk(|node, parent| {
            Self::fit_size_x(node, parent);
        });
        self.print_result();
    }

    fn fit_size_x(node: &mut Node, parent: &mut Node) {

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
    where F: FnMut(&mut Node, &mut Node) 
    {
        for i in (0..self.reverse_bfs_order.len()).rev() {
            let id = self.reverse_bfs_order[i];
            let parent_id = self.nodes[id].parent();
            if id == parent_id { continue; }
            let (child, parent) = if id < parent_id {
                let (left, right) = self.nodes.split_at_mut(parent_id);
                (&mut left[id], &mut right[0])
            } else {
                let (left, right) = self.nodes.split_at_mut(id);
                (&mut right[0], &mut left[parent_id])
            };
            f(child, parent);
        }
    }
    fn reverse_walk<F>(&mut self, mut f: F) 
    where F: FnMut(&mut Node, &mut Node) 
    {
        for i in 0..self.reverse_bfs_order.len() {
            let id = self.reverse_bfs_order[i];
            let parent_id = self.nodes[id].parent();
            if id == parent_id { continue; }
            let (child, parent) = if id < parent_id {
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
