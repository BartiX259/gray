use gray::types::config::{Dir, Overflow, Size};
use gray::{gray, div, label};
use gray::types::color::Color;
use std::{thread, time};

fn main() {
    let mut size = 0;
    let mut increasing = true;
    loop {
        let mut ctx = gray!(w: 50, h: 30 => {
            div!(w: Size::Fixed(size), h: Size::Grow, bg: Color::Red => {
                label!(text: "I am using the library!", overflow: Overflow::Wrap);
                div!(w: Size::Grow, h: Size::Grow, bg: Color::Blue, minw: 10, maxw: 14 => {
                    label!(text: "Nested");
                });
            });
            div!(w: Size::Grow, h: Size::Grow, dir: Dir::Vertical => {
                div!(w: Size::Grow, h: Size::Grow, bg: Color::Green, minh: 20);
                div!(w: Size::Grow, h: Size::Grow, bg: Color::Yellow);
                div!(w: Size::Grow, h: Size::Grow, bg: Color::Magenta, maxh: 2);
            });
        });
        let buf = ctx.screen_buffer();
        let str = buf.flush_to_string();
        // ctx.print_result();
        println!("{}", str);
        thread::sleep(time::Duration::from_millis(100));
        if increasing {
            size += 1;
            if size == 50 {
                increasing = false;
            }
        } else {
            size -= 1;
            if size == 0 {
                increasing = true;
            }
        }
    }
}
