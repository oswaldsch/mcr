use std::io::{self, Stdout, Write};
use termion::{clear, color, cursor, raw::RawTerminal, screen::AlternateScreen};

pub struct State {
    pub color_flag: bool,
}

pub trait Render {
    fn render(&self, state: &State, buffer: &mut Vec<Cell>);
}

#[derive(Default, Clone, Copy)]
pub enum Color {
    #[default]
    Default,
    Rgb(u8, u8, u8),
}

impl Color {
    pub fn write_fg(&self, out: &mut AlternateScreen<RawTerminal<Stdout>>) -> io::Result<()> {
        match *self {
            Color::Default => write!(out, "{}", color::Fg(color::Reset))?,
            Color::Rgb(r, g, b) => write!(out, "{}", color::Fg(color::Rgb(r, g, b)))?,
        }
        Ok(())
    }

    pub fn write_bg(&self, out: &mut AlternateScreen<RawTerminal<Stdout>>) -> io::Result<()> {
        match *self {
            Color::Default => write!(out, "{}", color::Bg(color::Reset))?,
            Color::Rgb(r, g, b) => write!(out, "{}", color::Bg(color::Rgb(r, g, b)))?,
        }
        Ok(())
    }
}

#[derive(Default, Clone, Copy)]
pub struct Cell {
    pub bg: Color,
    pub fg: Color,
    pub c: Option<char>,
}

pub struct Screen {
    out: AlternateScreen<RawTerminal<Stdout>>,
    width: usize,
    height: usize,
    pub elements: Vec<Box<dyn Render>>,
    buffer: Vec<Cell>,
}

impl Screen {
    pub fn init(
        mut stdout: AlternateScreen<RawTerminal<Stdout>>,
        height: usize,
        width: usize,
    ) -> io::Result<Self> {
        write!(stdout, "{}{}", clear::All, cursor::Goto(1, 1))?;
        Ok(Screen {
            out: stdout,
            elements: Vec::new(),
            width,
            height,
            buffer: vec![Cell::default(); height * width],
        })
    }

    pub fn render(&mut self, state: &State) -> io::Result<()> {
        for element in &self.elements {
            element.render(&state, &mut self.buffer);
        }

        write!(self.out, "{}{}", clear::All, cursor::Goto(1, 1))?;
        for row in 1..self.height + 1 {
            for col in 1..self.width + 1 {
                let cell = self.buffer[(row - 1) * self.width + (col - 1)];
                cell.bg.write_bg(&mut self.out)?;
                cell.fg.write_fg(&mut self.out)?;
                write!(self.out, "{}", cell.c.unwrap_or(' '))?;
            }
            write!(
                self.out,
                "{}{}{}",
                color::Bg(color::Reset),
                color::Fg(color::Reset),
                cursor::Goto(1, row as u16 + 1)
            )?;
        }
        self.out.flush()?;
        Ok(())
    }
}
