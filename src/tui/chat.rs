use ratatui::text::Line;

pub struct ChatLog {
    pub lines: Vec<Line<'static>>,
    pub max_lines: usize,
}

impl ChatLog {
    pub fn new() -> Self { Self { lines: Vec::new(), max_lines: 1000 } }
    pub fn push(&mut self, line: impl Into<Line<'static>>) {
        self.lines.push(line.into());
        if self.lines.len() > self.max_lines {
            let excess = self.lines.len() - self.max_lines;
            self.lines.drain(0..excess);
        }
    }
    pub fn clear(&mut self) { self.lines.clear(); }
}
impl Default for ChatLog { fn default() -> Self { Self::new() } }