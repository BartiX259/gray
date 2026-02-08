#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Color {
    #[default]
    Reset, // Resets to the terminal's default foreground/background
    None, // Keeps the previous color

    // --- Standard ANSI Colors (30-37) ---
    Black,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White,

    // --- Bright / Bold ANSI Colors (90-97) ---
    // Note: BrightBlack is often visually "Dark Gray"
    BrightBlack,
    BrightRed,
    BrightGreen,
    BrightYellow,
    BrightBlue,
    BrightMagenta,
    BrightCyan,
    BrightWhite,

    // --- Advanced ---
    /// Xterm-256 color palette (0-255)
    Indexed(u8),
    /// TrueColor RGB (Red, Green, Blue)
    Rgb(u8, u8, u8),
}

impl Color {
    /// Returns the ANSI escape sequence for setting the FOREGROUND color
    pub fn to_fg_str(&self) -> String {
        match self {
            Color::None => String::new(),
            Color::Reset => "\x1b[39m".to_string(),
            
            // Standard
            Color::Black => "\x1b[30m".to_string(),
            Color::Red => "\x1b[31m".to_string(),
            Color::Green => "\x1b[32m".to_string(),
            Color::Yellow => "\x1b[33m".to_string(),
            Color::Blue => "\x1b[34m".to_string(),
            Color::Magenta => "\x1b[35m".to_string(),
            Color::Cyan => "\x1b[36m".to_string(),
            Color::White => "\x1b[37m".to_string(),

            // Bright
            Color::BrightBlack => "\x1b[90m".to_string(),
            Color::BrightRed => "\x1b[91m".to_string(),
            Color::BrightGreen => "\x1b[92m".to_string(),
            Color::BrightYellow => "\x1b[93m".to_string(),
            Color::BrightBlue => "\x1b[94m".to_string(),
            Color::BrightMagenta => "\x1b[95m".to_string(),
            Color::BrightCyan => "\x1b[96m".to_string(),
            Color::BrightWhite => "\x1b[97m".to_string(),

            // Advanced
            Color::Indexed(i) => format!("\x1b[38;5;{}m", i),
            Color::Rgb(r, g, b) => format!("\x1b[38;2;{};{};{}m", r, g, b),
        }
    }

    /// Returns the ANSI escape sequence for setting the BACKGROUND color
    /// (Background codes are usually Foreground + 10)
    pub fn to_bg_str(&self) -> String {
        match self {
            Color::None => String::new(),
            Color::Reset => "\x1b[49m".to_string(),

            // Standard
            Color::Black => "\x1b[40m".to_string(),
            Color::Red => "\x1b[41m".to_string(),
            Color::Green => "\x1b[42m".to_string(),
            Color::Yellow => "\x1b[43m".to_string(),
            Color::Blue => "\x1b[44m".to_string(),
            Color::Magenta => "\x1b[45m".to_string(),
            Color::Cyan => "\x1b[46m".to_string(),
            Color::White => "\x1b[47m".to_string(),

            // Bright
            Color::BrightBlack => "\x1b[100m".to_string(),
            Color::BrightRed => "\x1b[101m".to_string(),
            Color::BrightGreen => "\x1b[102m".to_string(),
            Color::BrightYellow => "\x1b[103m".to_string(),
            Color::BrightBlue => "\x1b[104m".to_string(),
            Color::BrightMagenta => "\x1b[105m".to_string(),
            Color::BrightCyan => "\x1b[106m".to_string(),
            Color::BrightWhite => "\x1b[107m".to_string(),

            // Advanced
            Color::Indexed(i) => format!("\x1b[48;5;{}m", i),
            Color::Rgb(r, g, b) => format!("\x1b[48;2;{};{};{}m", r, g, b),
        }
    }
}
