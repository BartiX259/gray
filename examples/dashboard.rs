use gray::types::config::Size;
use gray::{gray, div, label};
use gray::types::color::Color;

fn main() {
    let buf = gray!(w: 50, h: 30 => {
        div!(w: Size::Fixed(40), h: Size::Grow, bg: Color::Red => {
            label!("I am using the library!");
            
            div!(w: Size::Grow, bg: Color::Blue => {
                label!(text: "Nested");
            });
        });
        div!(w: Size::Grow, h: Size::Grow, bg: Color::Green)
    });
    let str = buf.flush_to_string();
    println!("{}", str);
    
    // Do something with result
}
