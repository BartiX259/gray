use crate::types::color::Color;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pixel {
    pub ch: char,
    pub fg: Color,
    pub bg: Color,
}

impl Default for Pixel {
    fn default() -> Self {
        Self { 
            ch: ' ', 
            fg: Color::Reset,
            bg: Color::Reset 
        }
    }
}

pub struct ScreenBuffer {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<Pixel>,
}

impl ScreenBuffer {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![Pixel::default(); width * height],
        }
    }

    pub fn clear(&mut self) {
        for pixel in &mut self.pixels {
            *pixel = Pixel::default();
        }
    }

    // Safe setter that ignores out-of-bounds attempts
    pub fn set_pixel(&mut self, x: usize, y: usize, mut px: Pixel) {
        if x < self.width && y < self.height {
            let idx = y * self.width + x;
            if let Color::None = px.fg {
                px.fg = self.pixels[idx].fg;
            }
            if let Color::None = px.bg {
                px.bg = self.pixels[idx].bg;
            }
            self.pixels[idx] = px;
        }
    }
    
    // Convert buffer to ANSI string
    pub fn flush_to_string(&self) -> String {
        let mut output = String::with_capacity(self.pixels.len() + self.height * 5);
        
        // Clear screen and move cursor to top-left
        // output.push_str("\x1b[2J\x1b[H"); 

        let mut last_fg = Color::Reset;
        let mut last_bg = Color::Reset;

        for y in 0..self.height {
            for x in 0..self.width {
                let idx = y * self.width + x;
                let px = self.pixels[idx];

                // Only write ANSI codes if color changes
                if px.fg != last_fg {
                    output.push_str(&px.fg.to_fg_str());
                    last_fg = px.fg;
                }
                if px.bg != last_bg {
                    output.push_str(&px.bg.to_bg_str());
                    last_bg = px.bg;
                }
                output.push(px.ch);
            }
            output.push_str(&Color::Reset.to_bg_str());
            last_bg = Color::Reset;
            output.push('\n');
        }
        output.push_str(&Color::Reset.to_fg_str());
        output.push_str(&Color::Reset.to_bg_str());
        output
    }
}
