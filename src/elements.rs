use std::{fs, io, path::PathBuf};

use termion::event::Key;

use crate::renderer::{Buffer, Color, Handled, Widget};

pub struct Document {
    pub path: PathBuf,
    pub text: Vec<String>,
    pub dirty: bool,
    pub cursor_row: u16,
    pub cursor_col: u16,
    scroll: usize,
}

pub enum StatusMsg {
    None,
    FileSaved,
    FileSaveError(String),
}

pub enum Prompt {
    UnsavedChanges,
}

impl Prompt {
    pub fn text(&self) -> &'static str {
        match self {
            Prompt::UnsavedChanges => "unsaved changes, quit anyway? (y/n)",
        }
    }
}

pub struct State {
    pub doc: Document,
    pub status: StatusMsg,
    pub prompt: Option<Prompt>,
    pub should_quit: bool,
}

impl State {
    pub fn open(path: PathBuf) -> io::Result<Self> {
        let file_result = fs::read_to_string(&path);
        let text = match file_result {
            Ok(text) => text.split("\n").map(String::from).collect(),
            Err(e) if e.kind() == io::ErrorKind::NotFound => vec![String::new()],
            Err(e) => return Err(e.into()),
        };
        Ok(State {
            doc: Document {
                path: path.clone(), // probably not needed
                text: text,
                cursor_row: 1,
                cursor_col: 1,
                scroll: 0,
                dirty: false,
            },
            status: StatusMsg::None,
            prompt: None,
            should_quit: false,
        })
    }
    pub fn confirm(&mut self, prompt: Prompt) {
        match prompt {
            Prompt::UnsavedChanges => self.should_quit = true,
        }
    }
}

pub struct TextArea {
    x: usize,
    y: usize,
    w: usize,
    h: usize,
}

impl TextArea {
    pub fn new(x: usize, y: usize, w: usize, h: usize) -> Self {
        TextArea { x, y, w, h }
    }
}

impl Widget for TextArea {
    fn render(&self, state: &State, buffer: &mut Buffer) {
        let gutter_width = state.doc.text.len().to_string().len().max(3) + 1;
        for (n, line) in state
            .doc
            .text
            .iter()
            .skip(state.doc.scroll)
            .take(self.h)
            .enumerate()
        {
            let number = format!(
                "{:>width$}",
                n + 1 + state.doc.scroll,
                width = gutter_width - 1
            );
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
                let row = state.doc.cursor_row as usize;
                let col = state.doc.cursor_col as usize;
                let line = &mut state.doc.text[row - 1];
                let idx = byte_index(line, col - 1);
                let rest = line.split_off(idx);
                state.doc.text.insert(row, rest);
                state.doc.cursor_col = 1;
                state.doc.cursor_row += 1;
                state.doc.dirty = true;
            }
            Key::Char(c) => {
                let line = &mut state.doc.text[state.doc.cursor_row as usize - 1];
                let at = byte_index(line, state.doc.cursor_col as usize - 1);
                line.insert(at, c);
                state.doc.cursor_col += 1;
                state.doc.dirty = true;
            }
            Key::Right => {
                if (state.doc.cursor_col as usize)
                    <= state.doc.text[state.doc.cursor_row as usize - 1]
                        .chars()
                        .count()
                {
                    state.doc.cursor_col += 1;
                } else if (state.doc.cursor_row as usize) < state.doc.text.len() {
                    state.doc.cursor_row += 1;
                    state.doc.cursor_col = 1;
                }
            }
            Key::Left => {
                if state.doc.cursor_col > 1 {
                    state.doc.cursor_col -= 1;
                } else if state.doc.cursor_row as usize > 1 {
                    state.doc.cursor_row -= 1;
                    state.doc.cursor_col = 1;
                }
            }
            Key::Up => {
                if state.doc.cursor_row > 1 {
                    state.doc.cursor_row -= 1;
                } else {
                    state.doc.cursor_col = 1;
                }
                state.doc.cursor_col = state.doc.cursor_col.min(
                    state.doc.text[state.doc.cursor_row as usize - 1]
                        .chars()
                        .count() as u16
                        + 1,
                );
            }
            Key::Down => {
                if (state.doc.cursor_row as usize) < state.doc.text.len() {
                    state.doc.cursor_row += 1;
                    state.doc.cursor_col = state.doc.cursor_col.min(
                        state.doc.text[state.doc.cursor_row as usize - 1]
                            .chars()
                            .count() as u16
                            + 1,
                    );
                } else {
                    state.doc.cursor_col = state.doc.text[state.doc.cursor_row as usize - 1]
                        .chars()
                        .count() as u16
                        + 1;
                }
            }
            Key::Backspace => {
                if state.doc.cursor_col > 1 {
                    let line = &mut state.doc.text[state.doc.cursor_row as usize - 1];
                    let idx = byte_index(line, state.doc.cursor_col as usize - 2);
                    line.remove(idx);
                    state.doc.cursor_col -= 1;
                } else if state.doc.cursor_row > 1 {
                    let line = state.doc.text.remove(state.doc.cursor_row as usize - 1);
                    let line_above = &mut state.doc.text[state.doc.cursor_row as usize - 2];
                    state.doc.cursor_col = line_above.chars().count() as u16 + 1;
                    line_above.push_str(&line);
                    state.doc.cursor_row -= 1;
                }
            }
            Key::Ctrl('s') => {
                let fs_result = fs::write(state.doc.path.clone(), state.doc.text.join("\n"));
                if let Err(fs_error) = fs_result {
                    match fs_error.kind() {
                        io::ErrorKind::PermissionDenied => {
                            state.status = StatusMsg::FileSaveError("permission denied".to_string()) // todo: prompt for retry with sudo like micro does
                        }
                        io::ErrorKind::NotFound => {
                            state.status =
                                StatusMsg::FileSaveError("parent dir does not exist".to_string()) // todo: prompt for creating parent dirs
                        }
                        _ => state.status = StatusMsg::FileSaveError(fs_error.to_string()),
                    }
                } else {
                    state.doc.dirty = false;
                    state.status = StatusMsg::FileSaved
                }
            }
            _ => return Handled::No,
        }

        if state.doc.cursor_row as usize - 1 < state.doc.scroll {
            state.doc.scroll = state.doc.cursor_row as usize - 1
        } else if state.doc.cursor_row as usize - 1 >= (state.doc.scroll + self.h) {
            state.doc.scroll = state.doc.cursor_row as usize - self.h;
        }

        Handled::Yes
    }

    fn cursor(&self, state: &State) -> Option<(u16, u16)> {
        let gutter_width = state.doc.text.len().to_string().len().max(3) + 1;
        Some((
            self.x as u16 + state.doc.cursor_col + gutter_width as u16,
            self.y as u16 + state.doc.cursor_row - state.doc.scroll as u16,
        ))
    }

    fn wants_focus(&self, _state: &State) -> bool {
        false
    }
}

pub struct StatusBar {
    pub x: usize,
    pub y: usize,
    pub w: usize,
}

impl Widget for StatusBar {
    fn render(&self, state: &State, buffer: &mut Buffer) {
        let msg = match &state.prompt {
            Some(prompt) => prompt.text(),
            None => match &state.status {
                StatusMsg::None => "",
                StatusMsg::FileSaved => "saved file",
                StatusMsg::FileSaveError(msg) => &format!("could not save file: {}", msg),
            },
        };
        for (i, ch) in msg.chars().take(self.w).enumerate() {
            buffer.data[self.y * buffer.width + i].c = Some(ch);
        }
    }

    fn handle_key(&mut self, key: Key, state: &mut State) -> Handled {
        match key {
            Key::Char('y') => {
                if let Some(prompt) = state.prompt.take() {
                    state.confirm(prompt);
                }
            }
            Key::Char('n') | Key::Esc => state.prompt = None,
            _ => {}
        }
        Handled::Yes
    }

    fn cursor(&self, state: &State) -> Option<(u16, u16)> {
        None
    }

    fn wants_focus(&self, state: &State) -> bool {
        state.prompt.is_some()
    }
}

fn byte_index(line: &str, col: usize) -> usize {
    line.char_indices().nth(col).map_or(line.len(), |(i, _)| i)
}
