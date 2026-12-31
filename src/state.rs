use std::{fs, io, path::PathBuf};

use crate::{syntax::Syntax, theme::Theme};

#[derive(Default)]
pub struct DisplayPosition {
    pub row: u16,
    pub col: u16,
}

#[derive(Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct BufferPosition {
    pub line: usize,
    pub col: usize,
}

pub struct Document {
    pub path: PathBuf,
    pub text: Vec<String>,
    pub dirty: bool,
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
                dirty: false,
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
