use std::{fs, io};

use termion::event::{Event, Key, MouseEvent};

use crate::{
    renderer::{Buffer, Color, Handled, Widget},
    state::{State, StatusMsg},
};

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

    fn get_gutter_width(&self, state: &State) -> usize {
        state.doc.text.len().to_string().len().max(3) + 1
    }

    fn translate_pos(&self, state: &State, rel_col: u16, rel_row: u16) -> (u16, u16) {
        (
            rel_row - self.y as u16,
            rel_col - (self.get_gutter_width(state) - self.x) as u16,
        )
    }
}

impl Widget for TextArea {
    fn render(&self, state: &State, buffer: &mut Buffer) {
        let gutter_width = self.get_gutter_width(state);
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

            let highlights = state.doc.syntax.highlight(line);
            for (i, ch) in line.chars().take(self.w - gutter_width).enumerate() {
                buffer.data[(self.x + gutter_width) + n * buffer.width + i].c = Some(ch);
                if let Some(highlight) = highlights[i] {
                    buffer.data[(self.x + gutter_width) + n * buffer.width + i].fg =
                        *state.theme.get_color(highlight)
                }
            }

            if let Some((anchor, head)) = state.doc.selected {
                let (start_row, start_col) = anchor.min(head);
                let (end_row, end_col) = anchor.max(head);
                let row = (n + 1 + state.doc.scroll) as u16;

                if (start_row..=end_row).contains(&row) {
                    let from = if row == start_row {
                        start_col as usize
                    } else {
                        1
                    };
                    let to = if row == end_row {
                        end_col as usize
                    } else {
                        line.chars().count() + 2
                    };
                    for col in from..to.min(self.w - gutter_width + 1) {
                        buffer.data[self.x + gutter_width + n * buffer.width + (col - 1)].bg =
                            Color::Rgb(255, 255, 255);
                    }
                }
            }
        }
    }

    fn handle_event(&mut self, event: Event, state: &mut State) -> Handled {
        let mut keep_selection = false; // this is a fucking horrible idea
        if let Event::Key(key) = event {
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
                        state.doc.cursor_col = state.doc.text[state.doc.cursor_row as usize - 1]
                            .chars()
                            .count() as u16
                            + 1;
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
                        state.doc.dirty = true;
                    } else if state.doc.cursor_row > 1 {
                        let line = state.doc.text.remove(state.doc.cursor_row as usize - 1);
                        let line_above = &mut state.doc.text[state.doc.cursor_row as usize - 2];
                        state.doc.cursor_col = line_above.chars().count() as u16 + 1;
                        line_above.push_str(&line);
                        state.doc.cursor_row -= 1;
                        state.doc.dirty = true;
                    }
                }
                Key::Ctrl('s') => {
                    let fs_result = fs::write(state.doc.path.clone(), state.doc.text.join("\n"));
                    if let Err(fs_error) = fs_result {
                        match fs_error.kind() {
                            io::ErrorKind::PermissionDenied => {
                                state.status =
                                    StatusMsg::FileSaveError("permission denied".to_string()) // todo: prompt for retry with sudo like micro does
                            }
                            io::ErrorKind::NotFound => {
                                state.status = StatusMsg::FileSaveError(
                                    "parent dir does not exist".to_string(),
                                ) // todo: prompt for creating parent dirs
                            }
                            _ => state.status = StatusMsg::FileSaveError(fs_error.to_string()),
                        }
                    } else {
                        state.doc.dirty = false;
                        state.status = StatusMsg::FileSaved
                    }
                }
                Key::ShiftLeft => {
                    if state.doc.cursor_col > 1 {
                        state.doc.cursor_col -= 1;
                    } else if state.doc.cursor_row as usize > 1 {
                        state.doc.cursor_row -= 1;
                        state.doc.cursor_col = state.doc.text[state.doc.cursor_row as usize - 1]
                            .chars()
                            .count() as u16
                            + 1;
                    }
                    if let Some((_, end)) = &mut state.doc.selected {
                        *end = (state.doc.cursor_row, state.doc.cursor_col);
                    } else {
                        state.doc.selected = Some((
                            (state.doc.cursor_row, state.doc.cursor_col),
                            (state.doc.cursor_row, state.doc.cursor_col),
                        ));
                    }
                    keep_selection = true;
                }
                Key::ShiftRight => {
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

                    if let Some((_, end)) = &mut state.doc.selected {
                        *end = (state.doc.cursor_row, state.doc.cursor_col);
                    } else {
                        state.doc.selected = Some((
                            (state.doc.cursor_row, state.doc.cursor_col),
                            (state.doc.cursor_row, state.doc.cursor_col),
                        ));
                    }
                    keep_selection = true;
                }
                _ => return Handled::No,
            }
        } else if let Event::Mouse(mouse) = event {
            match mouse {
                MouseEvent::Press(button, col, row) => {
                    let pos = self.translate_pos(state, col, row);
                    state.doc.selected = Some((pos, pos));
                    keep_selection = true;
                }
                MouseEvent::Release(col, row) => {
                    let pos = self.translate_pos(state, col, row);
                    if let Some(selected) = &mut state.doc.selected {
                        selected.1 = pos;
                    } else {
                        // no idea how that happened but its def fine to ignore
                    }
                    keep_selection = true;
                }
                MouseEvent::Hold(col, row) => {
                    let pos = self.translate_pos(state, col, row);
                    if let Some(selected) = &mut state.doc.selected {
                        selected.1 = pos;
                    }
                    keep_selection = true
                }
            }
        }

        if state.doc.cursor_row as usize - 1 < state.doc.scroll {
            state.doc.scroll = state.doc.cursor_row as usize - 1
        } else if state.doc.cursor_row as usize > (state.doc.scroll + self.h) {
            state.doc.scroll = state.doc.cursor_row as usize - self.h;
        }

        if !keep_selection && state.doc.selected.is_some() {
            state.doc.selected = None;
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

fn byte_index(line: &str, col: usize) -> usize {
    line.char_indices().nth(col).map_or(line.len(), |(i, _)| i)
}
