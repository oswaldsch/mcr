use termion::event::Key;

use crate::renderer::{Buffer, Color, Handled, Widget};

pub struct State;

pub struct TextArea {
    text: Vec<String>,
    x: u16,
    y: u16,
    w: u16,
    h: u16,
}

impl TextArea {
    pub fn new() -> Self {
        TextArea {
            text: vec![String::new()],
            x: 0,
            y: 0,
            w: 10,
            h: 20,
        }
    }
}

impl Widget for TextArea {
    fn render(&self, state: &State, buffer: &mut Buffer) {
        for (n, line) in self.text.iter().enumerate() {
            for (i, ch) in line.chars().enumerate() {
                buffer.data[n * buffer.width + i].c = Some(ch);
            }
        }
    }

    fn handle_key(&mut self, key: Key, _state: &mut State) -> Handled {
        match key {
            Key::Char('\n') => self.text.push(String::new()),
            Key::Char(c) => self.text.last_mut().unwrap().push(c),
            _ => return Handled::No,
        }
        Handled::Yes
    }
}
