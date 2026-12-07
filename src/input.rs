//! Minimal single-buffer text input for the commit message.

#[derive(Debug, Default, Clone)]
pub struct Input {
    chars: Vec<char>,
    cursor: usize,
}

impl Input {
    pub fn text(&self) -> String {
        self.chars.iter().collect()
    }

    pub fn is_empty(&self) -> bool {
        self.chars.is_empty()
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn set(&mut self, text: &str) {
        self.chars = text.chars().collect();
        self.cursor = self.chars.len();
    }

    pub fn clear(&mut self) {
        self.chars.clear();
        self.cursor = 0;
    }

    pub fn insert(&mut self, ch: char) {
        self.chars.insert(self.cursor, ch);
        self.cursor += 1;
    }

    pub fn insert_newline(&mut self) {
        self.insert('\n');
    }

    pub fn backspace(&mut self) {
        if self.cursor > 0 {
            self.chars.remove(self.cursor - 1);
            self.cursor -= 1;
        }
    }

    pub fn delete(&mut self) {
        if self.cursor < self.chars.len() {
            self.chars.remove(self.cursor);
        }
    }

    pub fn left(&mut self) {
        self.cursor = self.cursor.saturating_sub(1);
    }

    pub fn right(&mut self) {
        if self.cursor < self.chars.len() {
            self.cursor += 1;
        }
    }

    pub fn home(&mut self) {
        self.cursor = self.chars[..self.cursor]
            .iter()
            .rposition(|ch| *ch == '\n')
            .map(|index| index + 1)
            .unwrap_or(0);
    }

    pub fn end(&mut self) {
        self.cursor = self.chars[self.cursor..]
            .iter()
            .position(|ch| *ch == '\n')
            .map(|offset| self.cursor + offset)
            .unwrap_or(self.chars.len());
    }

    /// Cursor position as (line, column), counting `\n` as a line break.
    pub fn cursor_position(&self) -> (usize, usize) {
        let mut line = 0;
        let mut column = 0;
        for ch in &self.chars[..self.cursor] {
            if *ch == '\n' {
                line += 1;
                column = 0;
            } else {
                column += 1;
            }
        }
        (line, column)
    }

    /// Lines as character vectors, for cursor-aware rendering.
    pub fn lines(&self) -> Vec<Vec<char>> {
        let mut lines = vec![Vec::new()];
        for ch in &self.chars {
            if *ch == '\n' {
                lines.push(Vec::new());
            } else {
                lines.last_mut().expect("at least one line").push(*ch);
            }
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inserts_and_deletes_at_cursor() {
        let mut input = Input::default();
        input.set("abc");
        input.home();
        input.insert('X');
        assert_eq!(input.text(), "Xabc");
        input.right();
        input.delete();
        assert_eq!(input.text(), "Xac");
        input.end();
        input.backspace();
        assert_eq!(input.text(), "Xa");
    }

    #[test]
    fn home_and_end_work_per_line() {
        let mut input = Input::default();
        input.set("one\ntwo\n");
        assert_eq!(input.cursor_position(), (2, 0));
        input.home();
        assert_eq!(input.cursor_position(), (2, 0));
        input.left();
        input.left();
        assert_eq!(input.cursor_position(), (1, 2));
        input.end();
        assert_eq!(input.cursor_position(), (1, 3));
    }

    #[test]
    fn multiline_cursor_position() {
        let mut input = Input::default();
        input.set("ab\ncde");
        assert_eq!(input.cursor_position(), (1, 3));
        assert_eq!(input.lines().len(), 2);
    }
}
