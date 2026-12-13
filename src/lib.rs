use crate::types::{
    config::{Align, Dir, DivConfig, LabelConfig, Overflow, Size},
    node::{Div, Label, Node},
    render::{Pixel, ScreenBuffer},
};
use std::cell::RefCell;

mod macros;
pub mod types;

pub struct Layout {
    nodes: Vec<Node>,
    parent_stack: Vec<usize>,
    reverse_walk_order: Vec<usize>,
}

impl Layout {
    pub fn new(w: usize, h: usize) -> Self {
        // Initialize with root div
        Self {
            nodes: vec![Node::Div(Div {
                cfg: DivConfig {
                    w: Size::Fixed(w),
                    h: Size::Fixed(h),
                    ..Default::default()
                },
                ..Default::default()
            })],
            parent_stack: vec![0],
            reverse_walk_order: vec![],
        }
    }
    pub fn begin_div(&mut self, cfg: DivConfig) {
        let id = self.nodes.len();
        let parent_id = self.parent_stack[self.parent_stack.len() - 1];
        let parent = &mut self.nodes[parent_id];
        parent.add_child(id);
        self.nodes.push(Node::Div(Div {
            cfg,
            parent: parent_id,
            ..Default::default()
        }));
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
        self.nodes.push(Node::Label(Label {
            cfg,
            parent: parent_id,
            ..Default::default()
        }));
        self.reverse_walk_order.push(id);
    }

    pub fn build(&mut self) {
        self.reverse_walk_order.push(0);
        self.reverse_walk(Self::fit_width);
        self.walk(Self::grow_width);
        self.reverse_walk(Self::wrap_text);
        self.reverse_walk(Self::fit_height);
        self.walk(Self::grow_height);
        self.walk(Self::positions);
    }

    fn fit_width(node: &mut Node, parent: &mut Node) {
        if let Size::Fixed(w) = node.cfg_width() {
            node.set_width(w);
            node.set_min_width(w);
            node.set_max_width(w);
        } else {
            let mut add_width = 0;
            let (_, _, pl, pr) = node.padding();
            add_width += pl + pr;
            if let Dir::Horizontal = node.dir() {
                add_width += (node.children().len().max(1) - 1) * node.child_gap();
            }
            node.set_width(node.width() + add_width);
        }
        let min_width = node.cfg_min_width();
        if min_width != usize::MAX {
            node.set_min_width(min_width);
            if min_width > node.width() {
                node.set_width(min_width);
            }
        }
        let max_width = node.cfg_max_width();
        if max_width != usize::MAX {
            node.set_max_width(max_width);
            if max_width < node.width() {
                node.set_width(max_width);
            }
        } else if matches!(node.cfg_width(), Size::Grow | Size::Percent(_)) {
            node.set_max_width(usize::MAX);
        }
        if let Dir::Horizontal = parent.dir() {
            parent.set_width(parent.width() + node.width());
            parent.set_min_width(parent.min_width() + node.min_width());
            parent.set_max_width(parent.max_width().saturating_add(node.max_width()));
        } else {
            parent.set_width(parent.width().max(node.width()));
            parent.set_min_width(parent.min_width().max(node.min_width()));
            parent.set_max_width(parent.max_width().max(node.max_width()));
        }
    }

    fn fit_height(node: &mut Node, parent: &mut Node) {
        if let Size::Fixed(h) = node.cfg_height() {
            node.set_height(h);
            node.set_min_height(h);
            node.set_max_height(h);
        } else {
            let mut add_height = 0;
            let (pt, pb, _, _) = node.padding();
            add_height += pt + pb;
            if let Dir::Vertical = node.dir() {
                add_height += (node.children().len().max(1) - 1) * node.child_gap();
            }
            node.set_height(node.height() + add_height);
        }
        let min_height = node.cfg_min_height();
        if min_height != usize::MAX {
            node.set_min_height(min_height);
            if min_height > node.height() {
                node.set_height(min_height);
            }
        }
        let max_height = node.cfg_max_height();
        if max_height != usize::MAX {
            node.set_max_height(max_height);
            if max_height < node.height() {
                node.set_height(max_height);
            }
        } else if matches!(node.cfg_height(), Size::Grow | Size::Percent(_)) {
            node.set_max_height(usize::MAX);
        }
        if let Dir::Vertical = parent.dir() {
            parent.set_height(parent.height() + node.height());
            parent.set_min_height(parent.min_height() + node.min_height());
            parent.set_max_height(parent.max_height().saturating_add(node.max_height()));
        } else {
            parent.set_height(parent.height().max(node.height()));
            parent.set_min_height(parent.min_height().max(node.min_height()));
            parent.set_max_height(parent.max_height().max(node.max_height()));
        }
    }

    fn grow_width(node: &mut Node, mut children: Vec<&mut Node>) {
        let (_, _, pl, pr) = node.padding();
        let total_child_gap = (children.len().max(1) - 1) * node.child_gap();
        for i in 0..children.len() {
            if let Size::Percent(p) = children[i].cfg_width() {
                let width = node.width().saturating_sub(pl + pr + total_child_gap);
                let new = (width as f32 * p) as usize;
                children[i].set_width(new);
                children[i].set_min_width(new);
                children[i].set_max_width(new);
            }
        }
        let mut growable_indices: Vec<usize> = children
            .iter()
            .enumerate()
            .filter(|(_, c)| c.max_width() > c.width())
            .map(|(i, _)| i)
            .collect();
        let mut shrinkable_indices: Vec<usize> = children
            .iter()
            .enumerate()
            .filter(|(_, c)| c.min_width() < c.width())
            .map(|(i, _)| i)
            .collect();
        if let Dir::Vertical = node.dir() {
            let width = node.width().saturating_sub(pl + pr);
            for &i in &growable_indices {
                let maxw = children[i].max_width();
                children[i].set_width(width.min(maxw));
            }
            for &i in &shrinkable_indices {
                let cw = children[i].width();
                children[i].set_width(cw.min(width));
            }
            for i in 0..children.len() {
                if width < children[i].min_width() {
                    children[i].set_width(0);
                }
            }
            return;
        }
        let mut remaining: isize = node.width() as isize;
        remaining -= (pl + pr) as isize;
        remaining -= total_child_gap as isize;
        let child_width: usize = children.iter().map(|c| c.width()).sum();
        remaining -= child_width as isize;
        let mut last_remaining = remaining;
        while remaining > 0 && !growable_indices.is_empty() {
            let mut smallest = usize::MAX;
            let mut second_smallest = usize::MAX;
            let mut count_smallest = 0;
            for &i in &growable_indices {
                let growable = &children[i];
                let width = growable.width();
                if width < smallest {
                    second_smallest = smallest;
                    smallest = width;
                    count_smallest = 1;
                } else if width < second_smallest {
                    second_smallest = width;
                } else if width == smallest {
                    count_smallest += 1;
                }
            }
            let add_width = (second_smallest - smallest).min(remaining as usize / count_smallest);
            if add_width == 0 {
                for &i in &growable_indices {
                    let cw = children[i].width();
                    if remaining > 0 && cw == smallest && cw < children[i].max_width() {
                        children[i].set_width(cw + 1);
                        remaining -= 1;
                    }
                }
            }
            let mut to_remove = vec![];
            for j in 0..growable_indices.len() {
                let i = growable_indices[j];
                let growable = &children[i];
                let width = growable.width();
                if width == smallest {
                    let max_width = growable.max_width();
                    if max_width <= width + add_width {
                        children[i].set_width(max_width);
                        remaining -= (max_width - width) as isize;
                        to_remove.push(j);
                    } else {
                        children[i].set_width(width + add_width);
                        remaining -= add_width as isize;
                    }
                }
            }
            for j in to_remove.iter().rev() {
                growable_indices.swap_remove(*j);
            }
            if last_remaining == remaining {
                break;
            }
            last_remaining = remaining;
        }
        while remaining < 0 && !shrinkable_indices.is_empty() {
            let mut largest = 0;
            let mut second_largest = 0;
            let mut count_largest = 0;
            for &i in &shrinkable_indices {
                let growable = &children[i];
                let width = growable.width();
                if width > largest {
                    second_largest = largest;
                    largest = width;
                    count_largest = 1;
                } else if width > second_largest {
                    second_largest = width;
                } else if width == largest {
                    count_largest += 1;
                }
            }
            if largest == 0 {
                break;
            }
            let sub_width = (largest - second_largest).min((-remaining) as usize / count_largest);
            if sub_width == 0 {
                for &i in &shrinkable_indices {
                    let cw = children[i].width();
                    if remaining < 0 && cw == largest && cw > children[i].min_width() {
                        children[i].set_width(cw - 1);
                        remaining += 1;
                    }
                }
            }
            let mut to_remove = vec![];
            for j in 0..shrinkable_indices.len() {
                let i = shrinkable_indices[j];
                let growable = &children[i];
                let width = growable.width();
                if width == largest {
                    let min_width = growable.min_width();
                    if min_width >= width - sub_width {
                        children[i].set_width(min_width);
                        remaining += (width - min_width) as isize;
                        to_remove.push(j);
                    } else {
                        children[i].set_width(width - sub_width);
                        remaining += sub_width as isize;
                    }
                }
            }
            for j in to_remove.iter().rev() {
                shrinkable_indices.swap_remove(*j);
            }
            if last_remaining == remaining {
                break;
            }
            last_remaining = remaining;
        }
        // If children are too big, hide the smallest one until they fit
        while remaining < 0 {
            let mut smallest = usize::MAX;
            let mut smallest_idx = 0;
            for i in 0..children.len() {
                let w = children[i].width();
                if w == 0 {
                    continue;
                }
                if w < smallest {
                    smallest = w;
                    smallest_idx = i;
                }
            }
            if smallest == usize::MAX {
                break;
            }
            children[smallest_idx].set_width(0);
            children[smallest_idx].set_height(0);
            remaining += smallest as isize;
        }
    }

fn wrap_text(node: &mut Node, _parent: &mut Node) {
        let Node::Label(l) = node else {
            return;
        };
        if l.width == 0 {
            l.lines = Vec::new();
            l.height = 0;
            return;
        }
        if matches!(l.cfg.overflow, Overflow::Truncate | Overflow::Ellipsis) {
            let Some(line) = l.cfg.text.lines().next() else {
                l.lines = Vec::new();
                l.height = 0;
                l.width = 0;
                return;
            };
            if line.chars().count() <= l.width {
                l.lines.push(line.to_string());
            } else if let Overflow::Truncate = l.cfg.overflow {
                l.lines.push(line.chars().take(l.width).collect());
            } else if let Overflow::Ellipsis = l.cfg.overflow {
                let mut str: String = if l.width > 3 {
                    line.chars().take(l.width - 3).collect()
                } else {
                    String::new()
                };
                str.push_str(&".".repeat(l.width.min(3)));
                l.lines.push(str);
            }
            l.height = 1;
            return;
        }
        for line in l.cfg.text.lines() {
            if line.chars().count() <= l.width {
                l.lines.push(line.to_string());
                continue;
            }
            let mut new_line = String::new();
            for word in line.split_whitespace() {
                let word_len = word.chars().count();
                if word_len + new_line.chars().count() > l.width {
                    if !new_line.is_empty() {
                        let trimmed_len = new_line.trim_end().len();
                        new_line.truncate(trimmed_len);
                        l.lines.push(new_line);
                        new_line = String::new();
                    }
                    if word_len <= l.width {
                        new_line.push_str(word);
                        new_line.push(' ');
                    } else {
                        let mut char_iter = word.chars().peekable();
                        while char_iter.peek().is_some() {
                            let chunk: String = char_iter.by_ref().take(l.width).collect();
                            if char_iter.peek().is_some() {
                                l.lines.push(chunk);
                            } else {
                                new_line = chunk.clone();
                            }
                        }
                    }
                    continue;
                }
                new_line.push_str(word);
                new_line.push(' ');
            }
            if !new_line.is_empty() {
                let trimmed_len = new_line.trim_end().len();
                new_line.truncate(trimmed_len);
                l.lines.push(new_line);
            }
        }
        l.height = l.lines.len();
        l.max_height = l.lines.len();
    }

    fn grow_height(node: &mut Node, mut children: Vec<&mut Node>) {
        let (pt, pb, _, _) = node.padding();
        let total_child_gap = (children.len().max(1) - 1) * node.child_gap();
        for i in 0..children.len() {
            if let Size::Percent(p) = children[i].cfg_height() {
                let height = node.height().saturating_sub(pt + pb + total_child_gap);
                let new = (height as f32 * p) as usize;
                children[i].set_height(new);
                children[i].set_min_height(new);
                children[i].set_max_height(new);
            }
        }
        let mut growable_indices: Vec<usize> = children
            .iter()
            .enumerate()
            .filter(|(_, c)| c.max_height() > c.height())
            .map(|(i, _)| i)
            .collect();
        let mut shrinkable_indices: Vec<usize> = children
            .iter()
            .enumerate()
            .filter(|(_, c)| c.min_height() < c.height())
            .map(|(i, _)| i)
            .collect();
        if let Dir::Horizontal = node.dir() {
            let height = node.height().saturating_sub(pt + pb);
            for &i in &growable_indices {
                let maxh = children[i].max_height();
                children[i].set_height(height.min(maxh));
            }
            for &i in &shrinkable_indices {
                let h = children[i].height();
                children[i].set_height(h.min(height));
            }
            for i in 0..children.len() {
                if height < children[i].min_height() {
                    children[i].set_height(0);
                }
            }
            return;
        }
        let mut remaining: isize = node.height() as isize;
        remaining -= (pt + pb) as isize;
        remaining -= total_child_gap as isize;
        let child_height: usize = children.iter().map(|c| c.height()).sum();
        remaining -= child_height as isize;
        let mut last_remaining = remaining;
        while remaining > 0 && !growable_indices.is_empty() {
            let mut smallest = usize::MAX;
            let mut second_smallest = usize::MAX;
            let mut count_smallest = 0;
            for &i in &growable_indices {
                let growable = &children[i];
                let height = growable.height();
                if height < smallest {
                    second_smallest = smallest;
                    smallest = height;
                    count_smallest = 1;
                } else if height < second_smallest {
                    second_smallest = height;
                } else if height == smallest {
                    count_smallest += 1;
                }
            }
            let add_height = (second_smallest - smallest).min(remaining as usize / count_smallest);
            if add_height == 0 {
                for &i in &growable_indices {
                    let ch = children[i].height();
                    if remaining > 0 && ch == smallest && ch < children[i].max_height() {
                        children[i].set_height(ch + 1);
                        remaining -= 1;
                    }
                }
            }
            let mut to_remove = vec![];
            for j in 0..growable_indices.len() {
                let i = growable_indices[j];
                let growable = &children[i];
                let height = growable.height();
                if height == smallest {
                    let max_height = growable.max_height();
                    if max_height <= height + add_height {
                        children[i].set_height(max_height);
                        remaining -= (max_height - height) as isize;
                        to_remove.push(j);
                    } else {
                        children[i].set_height(height + add_height);
                        remaining -= add_height as isize;
                    }
                }
            }
            for j in to_remove.iter().rev() {
                growable_indices.swap_remove(*j);
            }
            if last_remaining == remaining {
                break;
            }
            last_remaining = remaining;
        }
        while remaining < 0 && !shrinkable_indices.is_empty() {
            let mut largest = 0;
            let mut second_largest = 0;
            let mut count_largest = 0;
            for &i in &shrinkable_indices {
                let growable = &children[i];
                let height = growable.height();
                if height > largest {
                    second_largest = largest;
                    largest = height;
                    count_largest = 1;
                } else if height > second_largest {
                    second_largest = height;
                } else if height == largest {
                    count_largest += 1;
                }
            }
            if largest == 0 {
                break;
            }
            let sub_height = (largest - second_largest).min((-remaining) as usize / count_largest);
            if sub_height == 0 {
                for &i in &shrinkable_indices {
                    let cw = children[i].height();
                    if remaining < 0 && cw == largest && cw > children[i].min_height() {
                        children[i].set_height(cw - 1);
                        remaining += 1;
                    }
                }
            }
            let mut to_remove = vec![];
            for j in 0..shrinkable_indices.len() {
                let i = shrinkable_indices[j];
                let growable = &children[i];
                let height = growable.height();
                if height == largest {
                    let min_height = growable.min_height();
                    if min_height >= height - sub_height {
                        children[i].set_height(min_height);
                        remaining += (height - min_height) as isize;
                        to_remove.push(j);
                    } else {
                        children[i].set_height(height - sub_height);
                        remaining += sub_height as isize;
                    }
                }
            }
            for j in to_remove.iter().rev() {
                shrinkable_indices.swap_remove(*j);
            }
            if last_remaining == remaining {
                break;
            }
            last_remaining = remaining;
        }
        // If children are too big, hide the smallest one until they fit
        while remaining < 0 {
            let mut smallest = usize::MAX;
            let mut smallest_idx = 0;
            for i in 0..children.len() {
                let h = children[i].height();
                if h == 0 {
                    continue;
                }
                if h < smallest {
                    smallest = h;
                    smallest_idx = i;
                }
            }
            if smallest == usize::MAX {
                break;
            }
            children[smallest_idx].set_width(0);
            children[smallest_idx].set_height(0);
            remaining += smallest as isize;
        }
    }

    fn positions(node: &mut Node, children: Vec<&mut Node>) {
        let (mut x, mut y) = node.pos();
        let (pt, pb, pl, pr) = node.padding();
        let child_gap = node.child_gap();
        let total_child_gap = (children.len().max(1) - 1) * child_gap;
        let dir = node.dir();
        x += pl;
        y += pt;
        let available_width = node.width().saturating_sub(pl + pr);
        if let Dir::Horizontal = dir {
            let child_width: usize = children.iter().map(|c| c.width()).sum();
            let remaining_width = available_width.saturating_sub(total_child_gap + child_width);
            match node.align() {
                Align::TopLeft | Align::Left | Align::BotLeft => (),
                Align::Top | Align::Center | Align::Bot => x += remaining_width / 2,
                Align::TopRight | Align::Right | Align::BotRight => x += remaining_width,
            }
        }
        let available_height = node.height().saturating_sub(pt + pb);
        if let Dir::Vertical = dir {
            let child_height: usize = children.iter().map(|c| c.height()).sum();
            let remaining_height = available_height.saturating_sub(total_child_gap + child_height);
            match node.align() {
                Align::TopLeft | Align::Top | Align::TopRight => (),
                Align::Left | Align::Center | Align::Right => y += remaining_height / 2,
                Align::BotLeft | Align::Bot | Align::BotRight => y += remaining_height,
            }
        }
        for child in children {
            child.set_pos(x, y);
            if let Dir::Horizontal = dir {
                match node.align() {
                    Align::TopLeft | Align::Top | Align::TopRight => (),
                    Align::Left | Align::Center | Align::Right => {
                        child.set_pos(x, y + (available_height.saturating_sub(child.height())) / 2)
                    }
                    Align::BotLeft | Align::Bot | Align::BotRight => {
                        child.set_pos(x, y + available_height.saturating_sub(child.height()))
                    }
                }
                x += child.width();
                x += child_gap;
            } else {
                match node.align() {
                    Align::TopLeft | Align::Left | Align::BotLeft => (),
                    Align::Top | Align::Center | Align::Bot => {
                        child.set_pos(x + (available_width.saturating_sub(child.width())) / 2, y)
                    }
                    Align::TopRight | Align::Right | Align::BotRight => {
                        child.set_pos(x + available_width.saturating_sub(child.width()), y)
                    }
                }
                y += child.height();
                y += child_gap;
            }
        }
    }

    pub fn screen_buffer(&mut self) -> ScreenBuffer {
        let root = &self.nodes[0];
        let mut buf = ScreenBuffer::new(root.width(), root.height());
        self.walk(|node, _| match node {
            Node::Div(d) => {
                for y in 0..d.height {
                    for x in 0..d.width {
                        buf.set_pixel(
                            x + d.x,
                            y + d.y,
                            Pixel {
                                bg: d.cfg.bg,
                                ..Default::default()
                            },
                        );
                    }
                }
            }
            Node::Label(l) => {
                for y in 0..l.height {
                    if y >= l.lines.len() {
                        break;
                    }
                    let mut line = l.lines[y].chars();
                    for x in 0..l.width {
                        let ch = line.next().unwrap_or(' ');
                        buf.set_pixel(
                            x + l.x,
                            y + l.y,
                            Pixel {
                                fg: l.cfg.fg,
                                bg: types::color::Color::None,
                                ch,
                            },
                        );
                    }
                }
            }
        });
        buf
    }

    pub fn print_result(&self) {
        let mut parent_stack = vec![self.nodes.len()];
        let mut indent = 0;
        for i in 0..self.nodes.len() {
            let node = &self.nodes[i];
            for _ in 0..indent {
                print!("  ");
            }
            match node {
                Node::Div(_) => print!("Div"),
                Node::Label(l) => print!("Label {:?}", l.lines),
            }
            print!(" width {}", node.width());
            print!(" height {}", node.height());
            print!(" pos {:?}", node.pos());
            print!(" minw {:?}", node.min_width());
            let maxw = node.max_width();
            if maxw >= usize::MAX - 1 {
                print!(" maxw inf");
            } else {
                print!(" maxw {:?}", maxw);
            }
            print!(" minh {:?}", node.min_height());
            let maxh = node.max_height();
            if maxh >= usize::MAX - 1 {
                print!(" maxh inf");
            } else {
                print!(" maxh {:?}", maxh);
            }
            let len = node.children().len();
            println!(" children {len}");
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

// Witchcraft until end of file

thread_local! {
    static CURRENT_LAYOUT: RefCell<Option<Layout>> = RefCell::new(None);
}
impl Layout {
    pub fn scoped<F, R>(layout: Layout, f: F) -> (Layout, R)
    where
        F: FnOnce() -> R,
    {
        CURRENT_LAYOUT.with(|slot| *slot.borrow_mut() = Some(layout));
        let result = f();
        let finished_layout = CURRENT_LAYOUT.with(|slot| slot.borrow_mut().take().unwrap());
        (finished_layout, result)
    }
    pub fn with_current<F, R>(f: F) -> R
    where
        F: FnOnce(&mut Layout) -> R,
    {
        CURRENT_LAYOUT.with(|slot| {
            let mut opt = slot.borrow_mut();
            let layout = opt.as_mut().expect("Macro called outside of gray! block");
            f(layout)
        })
    }
    fn walk<F>(&mut self, mut f: F)
    where
        F: FnMut(&mut Node, Vec<&mut Node>),
    {
        let ptr = self.nodes.as_mut_ptr();
        for &id in self.reverse_walk_order.iter().rev() {
            unsafe {
                let node = &mut *ptr.add(id);
                let children: Vec<&mut Node> = node
                    .children()
                    .iter()
                    .map(|&child_id| &mut *ptr.add(child_id))
                    .collect();
                f(node, children);
            }
        }
    }
    fn reverse_walk<F>(&mut self, mut f: F)
    where
        F: FnMut(&mut Node, &mut Node),
    {
        let mut tmp_parent = Node::Div(Div {
            ..Default::default()
        });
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
    pub fn walk_ref<F>(&self, mut f: F)
    where
        F: FnMut(&Node),
    {
        for &id in self.reverse_walk_order.iter().rev() {
            f(&self.nodes[id]);
        }
    }
}
