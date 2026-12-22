pub struct InputState {
    pub buffer: String,
    pub cursor: usize,
    pub history: Vec<String>,
    history_index: Option<usize>,
    draft: String,
}

impl InputState {
    pub fn new() -> Self { Self { buffer: String::new(), cursor: 0, history: Vec::new(), history_index: None, draft: String::new() } }
    pub fn push(&mut self, c: char) {
        self.buffer.insert(self.cursor, c);
        self.cursor += c.len_utf8();
        self.history_index = None;
        self.draft = self.buffer.clone();
    }
    pub fn backspace(&mut self) {
        if self.cursor > 0 {
            let prev = self.buffer[..self.cursor].chars().last().map(|c| c.len_utf8()).unwrap_or(0);
            self.cursor -= prev;
            self.buffer.remove(self.cursor);
            self.history_index = None;
            self.draft = self.buffer.clone();
        }
    }
    pub fn delete(&mut self) {
        if self.cursor < self.buffer.len() {
            self.buffer.remove(self.cursor);
            self.history_index = None;
            self.draft = self.buffer.clone();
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
    pub fn clear(&mut self) { self.buffer.clear(); self.cursor = 0; self.history_index = None; self.draft.clear(); }
    pub fn add_history(&mut self, line: String) {
        let line = line.trim().to_string();
        if line.is_empty() { return; }
        if self.history.last().map(|s| s == &line).unwrap_or(false) { return; }
        self.history.push(line);
        if self.history.len() > 500 {
            self.history.drain(0..(self.history.len() - 500));
        }
        self.history_index = None;
        self.draft.clear();
    }
    pub fn history_up(&mut self) {
        if self.history.is_empty() { return; }
        if self.history_index.is_none() {
            self.draft = self.buffer.clone();
            self.history_index = Some(self.history.len() - 1);
        } else if let Some(i) = self.history_index {
            if i > 0 {
                self.history_index = Some(i - 1);
            }
        }
        if let Some(i) = self.history_index {
            self.buffer = self.history[i].clone();
            self.cursor = self.buffer.len();
        }
    }
    pub fn history_down(&mut self) {
        if self.history_index.is_none() { return; }
        if let Some(i) = self.history_index {
            if i + 1 < self.history.len() {
                self.history_index = Some(i + 1);
                self.buffer = self.history[i + 1].clone();
                self.cursor = self.buffer.len();
            } else {
                self.history_index = None;
                self.buffer = self.draft.clone();
                self.cursor = self.buffer.len();
                self.draft.clear();
            }
        }
    }
}
impl Default for InputState { fn default() -> Self { Self::new() } }