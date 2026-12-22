use ratatui::style::{Color, Style};

pub struct Theme;
impl Theme {
    pub fn base() -> Style { Style::default().fg(Color::White).bg(Color::Black) }
    pub fn info() -> Style { Style::default().fg(Color::Cyan) }
    pub fn success() -> Style { Style::default().fg(Color::Green) }
    pub fn warn() -> Style { Style::default().fg(Color::Yellow) }
    pub fn error() -> Style { Style::default().fg(Color::Red) }
}
