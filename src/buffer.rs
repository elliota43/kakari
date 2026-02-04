pub struct Buffer {
    lines: Vec<String>,
}

impl Buffer {
    pub fn new() -> Self {
        Self {
            lines: vec![String::new()],
        }
    }

    pub fn line(&self, index: usize) -> Option<&str> {
        self.lines.get(index).map(|s| s.as_str())
    }

    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    pub fn insert_char(&mut self, x: usize, y: usize, c: char) {
        if y < self.lines.len() {
            self.lines[y].insert(x, c);
        }
    }

    pub fn delete_char(&mut self, x: usize, y: usize) {
        if let Some(line) = self.lines.get_mut(y)
            && x > 0
            && x <= line.len()
        {
            line.remove(x - 1);
        }
    }

    pub fn insert_newline(&mut self, x: usize, y: usize) {
        if let Some(line) = self.lines.get_mut(y) {
            let rest = line.split_off(x);
            self.lines.insert(y + 1, rest);
        }
    }
}
