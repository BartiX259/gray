use gray::types::config::{Size, Overflow};
use gray::{gray, div, label};
use gray::types::color::Color;
use std::{thread, time};

fn main() {
    let mut size = 0;
    let mut increasing = true;
    loop {
        let buf = gray!(w: 50, h: 30 => {
            div!(w: Size::Fixed(size), h: Size::Grow, bg: Color::Red => {
                label!(text: "I am using the library!", overflow: Overflow::Wrap);
                div!(w: Size::Grow, h: Size::Grow, bg: Color::Blue, minw: 10 => {
                    label!(text: "Nested");
                });
            });
            div!(w: Size::Grow, h: Size::Grow, bg: Color::Green)
        });
        let str = buf.flush_to_string();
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
