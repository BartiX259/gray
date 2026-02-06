use gray::types::config::Size;
use gray::{gray, div, label};
use gray::types::color::Color; // The user only imports macros and types

fn main() {
    let result = gray! {
        div!(w: Size::Fixed(20), bg: Color::Red => {
            label!("I am using the library!");
            
            div!(w: Size::Fixed(20), bg: Color::Blue => {
                label!(text: "Nested", fg: Color::Reset);
            });
        });
    };
    
    // Do something with result
}
