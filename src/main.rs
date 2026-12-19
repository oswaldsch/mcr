use ropey::Rope;
use std::{
    fs::File,
    io::{self, BufWriter, Write, stdin, stdout},
};
use termion::{clear, cursor, event::Key, input::TermRead, raw::IntoRawMode};

fn main() -> io::Result<()> {
    let mut stdout = stdout().into_raw_mode().unwrap();
    let mut buffer = Rope::new();
    let stdin = stdin();
    let (mut col, mut row) = (1, 1);
    write!(stdout, "{}{}", clear::All, cursor::Goto(1, 1))?;

    for key in stdin.keys() {
        match key.unwrap() {
            Key::Ctrl('q') => break,
            Key::Char(c) => {
                buffer.insert_char(to_buff_pos((col, row), &buffer), c);
                write!(
                    stdout,
                    "{}{}{}",
                    cursor::Goto(1, row as u16),
                    clear::CurrentLine,
                    buffer.line(row - 1)
                )?;
                col += 1;
                if c == '\n' {
                    col = 1;
                    row += 1;
                }
            }
            Key::Up => {
                row -= 1;
                row = row.max(1);
            }
            Key::Down => {
                row += 1;
                row = row.min(buffer.len_lines());
            }
            Key::Left => {
                if col > 1 {
                    col -= 1
                }
            }
            Key::Right => {
                if col < buffer.get_line(row - 1).unwrap().len_chars() {
                    col += 1
                }
            }
            _ => {}
        };
        write!(stdout, "{}", cursor::Goto(col as u16, row as u16))?;
        stdout.flush()?;
    }

    buffer.write_to(BufWriter::new(File::create("out.txt")?))?;
    write!(stdout, "{}", clear::All)?;

    Ok(())
}

fn to_buff_pos(cursor_pos: (usize, usize), buffer: &Rope) -> usize {
    buffer.line_to_char(cursor_pos.1 - 1) + cursor_pos.0 - 1
}
