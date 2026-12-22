pub struct InputState {
    pub buffer: String,
    pub cursor: usize,
}

impl InputState {
    pub fn new() -> Self { Self { buffer: String::new(), cursor: 0 } }
    pub fn push(&mut self, c: char) { self.buffer.insert(self.cursor, c); self.cursor += c.len_utf8(); }
    pub fn backspace(&mut self) {
        if self.cursor > 0 {
            let prev = self.buffer[..self.cursor].chars().last().map(|c| c.len_utf8()).unwrap_or(0);
            self.cursor -= prev;
            self.buffer.remove(self.cursor);
        }
    }
    pub fn delete(&mut self) {
        if self.cursor < self.buffer.len() {
            self.buffer.remove(self.cursor);
        }
    }
    pub fn move_left(&mut self) {
        if self.cursor > 0 {
            let prev = self.buffer[..self.cursor].chars().last().map(|c| c.len_utf8()).unwrap_or(0);
            self.cursor -= prev;
        }
    }
    pub fn move_right(&mut self) {
        if self.cursor < self.buffer.len() {
            let next = self.buffer[self.cursor..].chars().next().map(|c| c.len_utf8()).unwrap_or(0);
            self.cursor += next;
        }
    }
    pub fn move_home(&mut self) { self.cursor = 0; }
    pub fn move_end(&mut self) { self.cursor = self.buffer.len(); }
    pub fn clear(&mut self) { self.buffer.clear(); self.cursor = 0; }
}
impl Default for InputState { fn default() -> Self { Self::new() } }
