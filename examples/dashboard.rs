use gray::types::config::Size;
use gray::{gray, div, label};
use gray::types::color::Color;

fn main() {
    let _result = gray!(w: 50, h: 50 => {
        div!(w: Size::Fixed(20), h: Size::Grow, bg: Color::Red => {
            label!("I am using the library!");
            
            div!(w: Size::Grow, bg: Color::Blue => {
                label!(text: "Nested", fg: Color::Reset);
            });
        });
    });
    
    // Do something with result
}
