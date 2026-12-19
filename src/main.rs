use ropey::Rope;
use std::{
    fs::File,
    io::{self, BufWriter, Write, stdin, stdout},
};
use termion::{clear, cursor, event::Key, input::TermRead, raw::IntoRawMode, terminal_size};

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
                if c == '\n' {
                    write!(
                        stdout,
                        "{}{}",
                        cursor::Goto(1, row as u16),
                        clear::AfterCursor
                    )?;
                    let height = terminal_size()?.1 as usize;
                    for (i, line) in buffer.lines().enumerate().take(height).skip(row - 1) {
                        write!(
                            stdout,
                            "{}{}",
                            cursor::Goto(1, i as u16 + 1),
                            line.to_string().trim_end_matches('\n')
                        )?;
                    }
                    col = 1;
                    row += 1;
                } else {
                    write!(
                        stdout,
                        "{}{}{}",
                        cursor::Goto(1, row as u16),
                        clear::CurrentLine,
                        buffer.line(row - 1)
                    )?;
                    col += 1;
                }
            }
            Key::Up => {
                row = row.saturating_sub(1).max(1);
                col = col.min(line_len(&buffer, row) + 1);
            }
            Key::Down => {
                row += 1;
                row = row.min(buffer.len_lines());
                col = col.min(line_len(&buffer, row) + 1);
            }
            Key::Left => {
                if col > 1 {
                    col -= 1
                }
            }
            Key::Right => {
                if col < line_len(&buffer, row) + 1 {
                    col += 1
                }
            }
            _ => {}
        };
        write!(stdout, "{}", cursor::Goto(col as u16, row as u16))?;
        stdout.flush()?;
    }

    buffer.write_to(BufWriter::new(File::create("out.txt")?))?;
    write!(stdout, "{}{}", clear::All, cursor::Goto(1, 1))?;

    Ok(())
}

fn to_buff_pos(cursor_pos: (usize, usize), buffer: &Rope) -> usize {
    buffer.line_to_char(cursor_pos.1 - 1) + cursor_pos.0 - 1
}

fn line_len(buffer: &Rope, row: usize) -> usize {
    buffer.line(row - 1).chars().filter(|&c| c != '\n').count()
}
