use std::{fs, io};

use termion::event::{Event, Key, MouseEvent};

use crate::{
    renderer::{Buffer, Color, Handled, Widget},
    state::{BufferPosition, DisplayPosition, State, StatusMsg},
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

    fn to_buffer(&self, state: &State, pos: DisplayPosition) -> BufferPosition {
        let line = (pos.row as usize + state.doc.scroll)
            .saturating_sub(self.y)
            .min(state.doc.text.len() - 1);
        let col = (pos.col as usize)
            .saturating_sub(self.x + self.get_gutter_width(state))
            .min(state.doc.text[line].chars().count());

        BufferPosition { line, col }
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
                let BufferPosition {
                    line: start_line,
                    col: start_col,
                } = anchor.min(head);
                let BufferPosition {
                    line: end_line,
                    col: end_col,
                } = anchor.max(head);
                let line_idx = n + state.doc.scroll;

                if (start_line..=end_line).contains(&line_idx) {
                    let from = if line_idx == start_line { start_col } else { 0 };
                    let to = if line_idx == end_line {
                        end_col
                    } else {
                        line.chars().count() + 1
                    };
                    for col in from..to.min(self.w - gutter_width + 1) {
                        buffer.data[self.x + gutter_width + n * buffer.width + col].bg =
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
                    let line = &mut state.doc.text[state.doc.cursor.line];
                    let idx = byte_index(line, state.doc.cursor.col);
                    let rest = line.split_off(idx);
                    state.doc.text.insert(state.doc.cursor.line + 1, rest);
                    state.doc.cursor.col = 0;
                    state.doc.cursor.line += 1;
                    state.doc.dirty = true;
                }
                Key::Char(c) => {
                    let line = &mut state.doc.text[state.doc.cursor.line];
                    let at = byte_index(line, state.doc.cursor.col);
                    line.insert(at, c);
                    state.doc.cursor.col += 1;
                    state.doc.dirty = true;
                }
                Key::Right => {
                    if state.doc.cursor.col
                        <= state.doc.text[state.doc.cursor.line].chars().count() + 1
                    {
                        state.doc.cursor.col += 1;
                    } else if state.doc.cursor.line < state.doc.text.len() {
                        state.doc.cursor.line += 1;
                        state.doc.cursor.col = 0;
                    }
                }
                Key::Left => {
                    if state.doc.cursor.col > 0 {
                        state.doc.cursor.col -= 1;
                    } else if state.doc.cursor.line > 0 {
                        state.doc.cursor.line -= 1;
                        state.doc.cursor.col =
                            state.doc.text[state.doc.cursor.line].chars().count();
                    }
                }
                Key::Up => {
                    if state.doc.cursor.line > 0 {
                        state.doc.cursor.line -= 1;
                    } else {
                        state.doc.cursor.col = 0;
                    }
                    state.doc.cursor.col = state
                        .doc
                        .cursor
                        .col
                        .min(state.doc.text[state.doc.cursor.line].chars().count());
                }
                Key::Down => {
                    if state.doc.cursor.line + 1 < state.doc.text.len() {
                        state.doc.cursor.line += 1;
                        state.doc.cursor.col = state
                            .doc
                            .cursor
                            .col
                            .min(state.doc.text[state.doc.cursor.line].chars().count());
                    } else {
                        state.doc.cursor.col =
                            state.doc.text[state.doc.cursor.line].chars().count();
                    }
                }
                Key::Backspace => {
                    if state.doc.cursor.col > 0 {
                        let line = &mut state.doc.text[state.doc.cursor.line];
                        let idx = byte_index(line, state.doc.cursor.col - 1);
                        line.remove(idx);
                        state.doc.cursor.col -= 1;
                        state.doc.dirty = true;
                    } else if state.doc.cursor.line > 0 {
                        let line = state.doc.text.remove(state.doc.cursor.line);
                        let line_above = &mut state.doc.text[state.doc.cursor.line - 1];
                        state.doc.cursor.col = line_above.chars().count();
                        line_above.push_str(&line);
                        state.doc.cursor.line -= 1;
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
                    if state.doc.cursor.col > 0 {
                        state.doc.cursor.col -= 1;
                    } else if state.doc.cursor.line > 0 {
                        state.doc.cursor.line -= 1;
                        state.doc.cursor.col =
                            state.doc.text[state.doc.cursor.line].chars().count();
                    }
                    if let Some((_, end)) = &mut state.doc.selected {
                        *end = state.doc.cursor;
                    } else {
                        state.doc.selected = Some((state.doc.cursor, state.doc.cursor));
                    }
                    keep_selection = true;
                }
                Key::ShiftRight => {
                    if (state.doc.cursor.col)
                        <= state.doc.text[state.doc.cursor.line].chars().count()
                    {
                        state.doc.cursor.col += 1;
                    } else if state.doc.cursor.line < state.doc.text.len() {
                        state.doc.cursor.line += 1;
                        state.doc.cursor.col = 0;
                    }

                    if let Some((_, end)) = &mut state.doc.selected {
                        *end = state.doc.cursor;
                    } else {
                        state.doc.selected = Some((state.doc.cursor, state.doc.cursor));
                    }
                    keep_selection = true;
                }
                _ => return Handled::No,
            }
        } else if let Event::Mouse(mouse) = event {
            match mouse {
                MouseEvent::Press(button, col, row) => {
                    let pos = self.to_buffer(
                        state,
                        DisplayPosition {
                            row: row - 1,
                            col: col - 1,
                        },
                    );
                    state.doc.selected = Some((pos, pos));
                    keep_selection = true;
                }
                MouseEvent::Release(col, row) => {
                    let pos = self.to_buffer(
                        state,
                        DisplayPosition {
                            row: row - 1,
                            col: col - 1,
                        },
                    );
                    if let Some(selected) = &mut state.doc.selected {
                        selected.1 = pos;
                    } else {
                        // no idea how that happened but its def fine to ignore
                    }
                    keep_selection = true;
                }
                MouseEvent::Hold(col, row) => {
                    let pos = self.to_buffer(
                        state,
                        DisplayPosition {
                            row: row - 1,
                            col: col - 1,
                        },
                    );
                    if let Some(selected) = &mut state.doc.selected {
                        selected.1 = pos;
                    }
                    keep_selection = true
                }
            }
        }

        if state.doc.cursor.line < state.doc.scroll {
            state.doc.scroll = state.doc.cursor.line
        } else if state.doc.cursor.line > (state.doc.scroll + self.h - 1) {
            state.doc.scroll = state.doc.cursor.line - self.h;
        }

        if !keep_selection && state.doc.selected.is_some() {
            state.doc.selected = None;
        }

        Handled::Yes
    }

    fn cursor(&self, state: &State) -> Option<DisplayPosition> {
        let gutter_width = self.get_gutter_width(state);
        Some(DisplayPosition {
            col: (self.x + state.doc.cursor.col + gutter_width) as u16,
            row: (self.y + state.doc.cursor.line - state.doc.scroll) as u16,
        })
    }

    fn wants_focus(&self, _state: &State) -> bool {
        false
    }
}

fn byte_index(line: &str, col: usize) -> usize {
    line.char_indices().nth(col).map_or(line.len(), |(i, _)| i)
}
