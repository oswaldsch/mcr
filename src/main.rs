use ropey::Rope;
use std::{
    fs::File,
    io::{self, BufWriter, Write, stdin, stdout},
};
use termion::{clear, cursor, event::Key, input::TermRead, raw::IntoRawMode, terminal_size};

struct Editor {
    buffer: Rope,
    row: usize,
    col: usize,
}

impl Editor {
    fn handle_key(&mut self, key: Key) {
        match key {
            Key::Char(c) => {
                self.buffer
                    .insert_char(to_buff_pos((self.col, self.row), &self.buffer), c);
                if c == '\n' {
                    self.row += 1;
                    self.col = 0;
                } else {
                    self.col += 1;
                }
            }
            Key::Backspace => {
                let pos = to_buff_pos((self.col, self.row), &self.buffer);
                if pos > 0 {
                    if self.col > 0 {
                        self.col -= 1;
                    } else {
                        self.row -= 1;
                        self.col = line_len(&self.buffer, self.row);
                    }
                    self.buffer.remove(pos - 1..pos);
                }
            }
            Key::Up => {
                self.row = self.row.saturating_sub(1);
                self.col = self.col.min(line_len(&self.buffer, self.row));
            }
            Key::Down => {
                self.row += 1;
                self.row = self.row.min(self.buffer.len_lines() - 1);
                self.col = self.col.min(line_len(&self.buffer, self.row));
            }
            Key::Left => {
                if self.col > 0 {
                    self.col -= 1
                }
            }
            Key::Right => {
                if self.col < line_len(&self.buffer, self.row) {
                    self.col += 1
                }
            }
            _ => {}
        };
    }
    fn render(&self, out: &mut impl Write) -> io::Result<()> {
        let height = terminal_size()?.1 as usize;
        write!(out, "{}", clear::All)?;
        for (i, line) in self.buffer.lines().enumerate().take(height) {
            write!(
                out,
                "{}{}",
                cursor::Goto(1, i as u16 + 1),
                line.to_string().trim_end_matches('\n')
            )?;
        }
        write!(
            out,
            "{}",
            cursor::Goto(self.col as u16 + 1, self.row as u16 + 1)
        )?;
        out.flush()?;
        Ok(())
    }
}

fn main() -> io::Result<()> {
    let mut stdout = stdout().into_raw_mode()?;
    let buffer = Rope::new();
    let stdin = stdin();
    write!(stdout, "{}{}", clear::All, cursor::Goto(1, 1))?;

    let mut editor = Editor {
        buffer,
        row: 0,
        col: 0,
    };

    for key in stdin.keys() {
        match key.unwrap() {
            Key::Ctrl('q') => break,
            key => editor.handle_key(key),
        }
        editor.render(&mut stdout)?;
    }

    editor
        .buffer
        .write_to(BufWriter::new(File::create("out.txt")?))?;
    write!(stdout, "{}{}", clear::All, cursor::Goto(1, 1))?;

    Ok(())
}

fn to_buff_pos(cursor_pos: (usize, usize), buffer: &Rope) -> usize {
    buffer.line_to_char(cursor_pos.1) + cursor_pos.0
}

fn line_len(buffer: &Rope, row: usize) -> usize {
    buffer.line(row).chars().filter(|&c| c != '\n').count()
}
