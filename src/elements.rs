use termion::event::Key;

use crate::renderer::{Buffer, Color, Handled, Widget};

pub struct State {
    pub cursor_row: u16,
    pub cursor_col: u16,
}

impl Default for State {
    fn default() -> Self {
        State {
            cursor_row: 1,
            cursor_col: 1,
        }
    }
}

pub struct TextArea {
    text: Vec<String>,
    x: usize,
    y: usize,
    w: usize,
    h: usize,
    scroll: usize,
}

impl TextArea {
    pub fn new(x: usize, y: usize, w: usize, h: usize) -> Self {
        TextArea {
            text: vec![String::new()],
            x,
            y,
            w,
            h,
            scroll: 0,
        }
    }

    fn get_line(&self, cursor_row: u16, offset: i32) -> &str {
        &self.text[usize::try_from(cursor_row as i32 + offset).unwrap()]
    }
}

impl Widget for TextArea {
    fn render(&self, state: &State, buffer: &mut Buffer) {
        let gutter_width = self.text.len().to_string().len().max(3) + 1;
        for (n, line) in self.text.iter().skip(self.scroll).take(self.h).enumerate() {
            let number = format!("{:>width$}", n + 1 + self.scroll, width = gutter_width - 1);
            for (i, digit) in number.char_indices() {
                buffer.data[self.x + n * buffer.width + i].c = Some(digit);
                buffer.data[self.x + n * buffer.width + i].fg = Color::Rgb(110, 110, 110);
            }
            for (i, ch) in line.chars().take(self.w - gutter_width).enumerate() {
                buffer.data[(self.x + gutter_width) + n * buffer.width + i].c = Some(ch);
            }
        }
    }

    fn handle_key(&mut self, key: Key, state: &mut State) -> Handled {
        match key {
            Key::Char('\n') => {
                self.text.push(String::new());
                state.cursor_col = 1;
                state.cursor_row += 1;
            }
            Key::Char(c) => {
                self.text[state.cursor_row as usize - 1].insert(state.cursor_col as usize - 1, c);
                state.cursor_col += 1;
            }
            Key::Right => {
                if (state.cursor_col as usize)
                    <= self.text[state.cursor_row as usize - 1].chars().count()
                {
                    state.cursor_col += 1;
                }
            }
            Key::Left => {
                if state.cursor_col > 1 {
                    state.cursor_col -= 1;
                }
            }
            Key::Up => {
                if state.cursor_row > 1 {
                    state.cursor_row -= 1;
                }
                state.cursor_col = state
                    .cursor_col
                    .min(self.get_line(state.cursor_row, -1).chars().count() as u16 + 1);
            }
            Key::Down => {
                if (state.cursor_row as usize) < self.text.len() {
                    state.cursor_row += 1;
                    state.cursor_col = state
                        .cursor_col
                        .min(self.get_line(state.cursor_row, -1).chars().count() as u16 + 1);
                }
            }
            Key::Backspace => {
                if state.cursor_col > 1 {
                    self.text[state.cursor_row as usize - 1].remove(state.cursor_col as usize - 2);
                    state.cursor_col -= 1;
                }
            }
            _ => return Handled::No,
        }

        if state.cursor_row as usize - 1 < self.scroll {
            self.scroll = state.cursor_row as usize - 1
        } else if state.cursor_row as usize - 1 >= (self.scroll + self.h) {
            self.scroll = state.cursor_row as usize - self.h;
        }

        Handled::Yes
    }

    fn cursor(&self, state: &State) -> (u16, u16) {
        let gutter_width = self.text.len().to_string().len().max(3) + 1;
        (
            self.x as u16 + state.cursor_col + gutter_width as u16,
            self.y as u16 + state.cursor_row - self.scroll as u16,
        )
    }
}
