use std::{fs, io, path::PathBuf};

use crate::{syntax::Syntax, theme::Theme};

#[derive(Default)]
pub struct DisplayPosition {
    pub row: u16,
    pub col: u16,
}

#[derive(Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct BufferPosition {
    pub line: usize,
    pub col: usize,
}

pub struct Edit {
    pub cursor_before: BufferPosition,
    pub cursor_after: BufferPosition,
    pub text: String,
    pub kind: EditKind,
}

pub enum EditKind {
    Delete,
    Insert,
}

pub struct Document {
    pub path: PathBuf,
    pub text: Vec<String>,
    pub undo_stack: Vec<Edit>,
    pub redo_stack: Vec<Edit>,
    pub cursor: BufferPosition,
    pub scroll: usize,
    pub syntax: Syntax,
    pub selected: Option<(BufferPosition, BufferPosition)>,
    pub viewport_follow_cursor: bool,
}

impl Document {
    pub fn move_right(&mut self) {
        if self.cursor.col < self.text[self.cursor.line].chars().count() {
            self.cursor.col += 1;
        } else if self.cursor.line + 1 < self.text.len() {
            self.cursor.line += 1;
            self.cursor.col = 0;
        }
        self.viewport_follow_cursor = true;
    }

    pub fn move_left(&mut self) {
        if self.cursor.col > 0 {
            self.cursor.col -= 1;
        } else if self.cursor.line > 0 {
            self.cursor.line -= 1;
            self.cursor.col = self.text[self.cursor.line].chars().count();
        }
        self.viewport_follow_cursor = true;
    }

    pub fn move_up(&mut self) {
        if self.cursor.line > 0 {
            self.cursor.line -= 1;
        } else {
            self.cursor.col = 0;
        }
        self.cursor.col = self
            .cursor
            .col
            .min(self.text[self.cursor.line].chars().count());
        self.viewport_follow_cursor = true;
    }

    pub fn move_down(&mut self) {
        if self.cursor.line + 1 < self.text.len() {
            self.cursor.line += 1;
            self.cursor.col = self
                .cursor
                .col
                .min(self.text[self.cursor.line].chars().count());
        } else {
            self.cursor.col = self.text[self.cursor.line].chars().count();
        }
        self.viewport_follow_cursor = true;
    }

    pub fn move_down_shift(&mut self) {
        let pre_pos = self.cursor;
        self.move_down();
        self.select(pre_pos);
    }

    pub fn move_up_shift(&mut self) {
        let pre_pos = self.cursor;
        self.move_up();
        self.select(pre_pos);
    }

    pub fn move_right_shift(&mut self) {
        let pre_pos = self.cursor;
        self.move_right();
        self.select(pre_pos);
    }

    pub fn move_left_shift(&mut self) {
        let pre_pos = self.cursor;
        self.move_left();
        self.select(pre_pos);
    }

    fn select(&mut self, pre_pos: BufferPosition) {
        if let Some((_, end)) = &mut self.selected {
            *end = self.cursor;
        } else {
            self.selected = Some((pre_pos, self.cursor));
        }
    }

    pub fn insert_string(&mut self, s: &String) {
        for ch in s.chars() {
            self.insert(ch);
        }
    }

    fn insert_string_raw(&mut self, s: &String) {
        for ch in s.chars() {
            self.insert_raw(ch);
        }
    }

    pub fn insert(&mut self, ch: char) {
        let cursor_before = self.cursor;
        self.insert_raw(ch);
        self.undo_stack.push(Edit {
            cursor_before,
            cursor_after: self.cursor,
            text: String::from(ch),
            kind: EditKind::Insert,
        });
    }

    fn insert_raw(&mut self, ch: char) {
        match ch {
            '\n' => {
                let line = &mut self.text[self.cursor.line];
                let idx = byte_index(line, self.cursor.col);
                let rest = line.split_off(idx);
                self.text.insert(self.cursor.line + 1, rest);
                self.cursor.col = 0;
                self.cursor.line += 1;
            }
            _ => {
                let line = &mut self.text[self.cursor.line];
                let at = byte_index(line, self.cursor.col);
                line.insert(at, ch);
                self.cursor.col += 1;
            }
        }
    }

    pub fn delete_n(&mut self, n: usize) {
        for _ in 0..n {
            self.delete();
        }
    }

    fn delete_n_raw(&mut self, n: usize) {
        for _ in 0..n {
            self.delete_raw();
        }
    }

    pub fn delete(&mut self) {
        let cursor_before = self.cursor;
        let text = self.delete_raw();
        if let Some(text) = text {
            self.undo_stack.push(Edit {
                cursor_before,
                cursor_after: self.cursor,
                text: String::from(text),
                kind: EditKind::Delete,
            });
        }
    }

    fn delete_raw(&mut self) -> Option<char> {
        if self.cursor.col > 0 {
            let line = &mut self.text[self.cursor.line];
            let idx = byte_index(line, self.cursor.col - 1);
            let text = line.remove(idx);
            self.cursor.col -= 1;
            return Some(text);
        } else if self.cursor.line > 0 {
            let line = self.text.remove(self.cursor.line);
            let line_above = &mut self.text[self.cursor.line - 1];
            self.cursor.col = line_above.chars().count();
            line_above.push_str(&line);
            self.cursor.line -= 1;
            return Some('\n');
        }
        None
    }

    pub fn undo(&mut self) {
        if let Some(edit) = self.undo_stack.pop() {
            self.cursor = edit.cursor_after;
            let flipped_kind = match edit.kind {
                EditKind::Insert => {
                    self.delete_n_raw(edit.text.chars().count());
                    EditKind::Delete
                }
                EditKind::Delete => {
                    self.insert_string_raw(&edit.text);
                    EditKind::Insert
                }
            };
            assert_eq!(self.cursor, edit.cursor_before);
            self.redo_stack.push(Edit {
                cursor_before: edit.cursor_after,
                cursor_after: edit.cursor_before,
                text: edit.text,
                kind: flipped_kind,
            });
        }
    }

    pub fn redo(&mut self) {
        if let Some(edit) = self.redo_stack.pop() {
            self.cursor = edit.cursor_after;
            let flipped_kind = match edit.kind {
                EditKind::Insert => {
                    self.delete_n_raw(edit.text.chars().count());
                    EditKind::Delete
                }
                EditKind::Delete => {
                    self.insert_string_raw(&edit.text);
                    EditKind::Insert
                }
            };
            assert_eq!(self.cursor, edit.cursor_before);
            self.undo_stack.push(Edit {
                cursor_before: edit.cursor_after,
                cursor_after: edit.cursor_before,
                text: edit.text,
                kind: flipped_kind,
            });
        }
    }
}

pub enum StatusMsg {
    None,
    FileSaved,
    FileSaveError(String),
}

pub enum Prompt {
    UnsavedChanges,
    Search {
        query: String,
        origin: BufferPosition,
    },
}

impl Prompt {
    pub fn text(&self) -> String {
        match self {
            Prompt::UnsavedChanges => String::from("unsaved changes, quit anyway? (y/n)"),
            Prompt::Search { query, origin: _ } => format!("search file: {}", query),
        }
    }
}

pub struct State {
    pub doc: Document,
    pub status: StatusMsg,
    pub prompt: Option<Prompt>,
    pub should_quit: bool,
    pub theme: Theme,
}

impl State {
    pub fn open(path: PathBuf) -> io::Result<Self> {
        let file_result = fs::read_to_string(&path);
        let text = match file_result {
            Ok(text) => text.split("\n").map(String::from).collect(),
            Err(e) if e.kind() == io::ErrorKind::NotFound => vec![String::new()],
            Err(e) => return Err(e),
        };
        Ok(State {
            doc: Document {
                path: path.clone(), // probably not needed
                text,
                cursor: BufferPosition::default(),
                scroll: 0,
                undo_stack: Vec::new(),
                redo_stack: Vec::new(),
                syntax: Syntax::load(&path),
                selected: None,
                viewport_follow_cursor: true,
            },
            status: StatusMsg::None,
            prompt: None,
            should_quit: false,
            theme: Theme::default(),
        })
    }
    pub fn confirm(&mut self, prompt: Prompt) {
        match prompt {
            Prompt::UnsavedChanges => self.should_quit = true,
            Prompt::Search { query, origin } => {
                for (i, line) in self.doc.text[origin.line..].iter().enumerate() {
                    if let Some(idx) = line.find(&query) {
                        let char_idx = line[..idx].chars().count();
                        self.doc.selected = Some((
                            BufferPosition {
                                line: i + origin.line,
                                col: char_idx,
                            },
                            BufferPosition {
                                line: i + origin.line,
                                col: char_idx + query.chars().count(),
                            },
                        ));
                        self.doc.cursor = BufferPosition {
                            line: i + origin.line,
                            col: char_idx,
                        };
                        break;
                    }
                }
            }
        }
    }
}

fn byte_index(line: &str, col: usize) -> usize {
    line.char_indices().nth(col).map_or(line.len(), |(i, _)| i)
}
