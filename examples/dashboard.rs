use gray::types::config::{Align, Dir, Overflow, Size};
use gray::{gray, div, label};
use gray::types::color::Color;
use std::{thread, time};

const LOREM: &str = "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id est laborum.";

fn main() {
    let mut size = 0;
    let mut increasing = true;
    loop {
        let mut ctx = gray!(w: 50, h: 40 => {
            div!(dir: Dir::Vertical => {
                div!(w: Size::Grow, h: Size::Percent(0.5) => {
                    div!(w: Size::Fixed(size), h: Size::Grow, bg: Color::Red, gap: 1, p: 2 => {
                        label!(text: "I am using the library!", overflow: Overflow::Wrap);
                        div!(w: Size::Grow, h: Size::Grow, bg: Color::Blue, minw: 10, maxw: 16, align: Align::Center => {
                            label!(text: "Nested");
                        });
                    });
                    div!(w: Size::Grow, h: Size::Grow, dir: Dir::Vertical, align: Align::Center, gap: 1, p: 1, bg: Color::Blue  => {
                        div!(w: Size::Grow, h: Size::Grow, bg: Color::Green, minh: 10 => {
                            label!(LOREM);
                        });
                        div!(w: Size::Fixed(5), h: Size::Fixed(5), bg: Color::Yellow);
                        div!(w: Size::Grow, h: Size::Grow, bg: Color::Magenta, maxh: 2);
                    });
                    div!(w: Size::Grow, h: Size::Grow, gap: 3, maxw: 15 => {
                        div!(w: Size::Percent(0.3), h: Size::Grow, bg: Color::White);
                        div!(w: Size::Grow, h: Size::Grow, bg: Color::Black);
                    });
                });
                div!(w: Size::Grow, h: Size::Percent(0.5), dir: Dir::Vertical, maxw: 67 => {
                    div!(w: Size::Grow, h: Size::Fixed(size / 2), bg: Color::Red, gap: 1, p: 2, dir: Dir::Vertical => {
                        label!(text: "I am using the library!", overflow: Overflow::Wrap);
                        div!(w: Size::Grow, h: Size::Grow, bg: Color::Blue, minw: 10, align: Align::Center => {
                            label!(text: "Nested");
                        });
                    });
                    div!(w: Size::Grow, h: Size::Grow, align: Align::Center, gap: 1, p: 1, bg: Color::Blue  => {
                        div!(w: Size::Grow, h: Size::Grow, bg: Color::Green => {
                            label!(LOREM);
                        });
                        div!(w: Size::Fixed(5), h: Size::Fixed(5), bg: Color::Yellow);
                        div!(w: Size::Grow, h: Size::Grow, bg: Color::Magenta, maxh: 2, align: Align::BotRight => {
                            label!(text: "BotRight");
                        });
                    });
                    div!(w: Size::Grow, h: Size::Grow, gap: 3, dir: Dir::Vertical, maxh: 7 => {
                        div!(w: Size::Grow, h: Size::Percent(0.3), bg: Color::White);
                        div!(w: Size::Grow, h: Size::Grow, bg: Color::Black);
                    });
                });
            });
        });
        let buf = ctx.screen_buffer();
        let str = buf.flush_to_string();
        // println!("===");
        // ctx.print_result();
        println!("{}", str);
        thread::sleep(time::Duration::from_millis(100));
        if increasing {
            size += 1;
            if size == 40 {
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
