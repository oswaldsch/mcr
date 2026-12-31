use std::io::{self, Write};
use termion::{clear, color, cursor, event::Event};

use crate::state::{DisplayPosition, State};

pub enum Handled {
    Yes,
    No,
}

pub trait Widget {
    fn render(&self, state: &State, buffer: &mut Buffer);
    fn handle_event(&mut self, event: Event, state: &mut State) -> Handled;
    fn cursor(&self, state: &State) -> Option<DisplayPosition>;
    fn wants_focus(&self, state: &State) -> bool;
    fn update(&self, state: &mut State); // hack to notify widgets that something changed without them getting a keypress, prob a bad approach
}

pub struct Buffer {
    pub data: Vec<Cell>,
    pub width: usize,
    #[allow(dead_code)] // might be used in the future
    pub height: usize,
}

impl Buffer {
    pub fn init(height: usize, width: usize) -> Self {
        Buffer {
            height,
            width,
            data: vec![Cell::default(); height * width],
        }
    }
}

#[derive(Default, Clone, Copy)]
pub enum Color {
    #[default]
    Default,
    Rgb(u8, u8, u8),
}

impl Color {
    pub fn write_fg(&self, out: &mut impl Write) -> io::Result<()> {
        match *self {
            Color::Default => write!(out, "{}", color::Fg(color::Reset))?,
            Color::Rgb(r, g, b) => write!(out, "{}", color::Fg(color::Rgb(r, g, b)))?,
        }
        Ok(())
    }

    pub fn write_bg(&self, out: &mut impl Write) -> io::Result<()> {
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

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct WidgetId(u32);

pub struct Screen<W: Write> {
    out: W,
    width: usize,
    height: usize,
    pub widgets: Vec<(WidgetId, Box<dyn Widget>)>,
    buffer: Buffer,
    next_id: u32,
    focused: Option<WidgetId>,
}

impl<W: Write> Screen<W> {
    pub fn init(mut stdout: W, height: usize, width: usize) -> io::Result<Self> {
        write!(stdout, "{}{}", clear::All, cursor::Goto(1, 1))?;
        Ok(Screen {
            out: stdout,
            widgets: Vec::new(),
            width,
            height,
            buffer: Buffer::init(height, width),
            next_id: 0,
            focused: None,
        })
    }

    pub fn render(&mut self, state: &State) -> io::Result<()> {
        self.buffer.data.fill(Cell::default());
        for (_, widget) in &self.widgets {
            widget.render(state, &mut self.buffer);
        }

        let mut frame: Vec<u8> = Vec::new();

        write!(frame, "{}{}", cursor::Hide, cursor::Goto(1, 1))?;
        for row in 1..self.height + 1 {
            write!(frame, "{}", cursor::Goto(1, row as u16))?;
            for col in 1..self.width + 1 {
                let cell = self.buffer.data[(row - 1) * self.width + (col - 1)];
                cell.bg.write_bg(&mut frame)?;
                cell.fg.write_fg(&mut frame)?;
                write!(frame, "{}", cell.c.unwrap_or(' '))?;
            }
        }
        write!(
            frame,
            "{}{}",
            color::Bg(color::Reset),
            color::Fg(color::Reset),
        )?;

        let cursor_pos = self
            .widgets
            .iter()
            .find(|(id, _)| Some(*id) == self.active(state))
            .and_then(|(_, widget)| widget.cursor(state));

        if let Some(DisplayPosition { row, col }) = cursor_pos {
            write!(frame, "{}{}", cursor::Goto(col + 1, row + 1), cursor::Show)?; //  DO NOT SWAP COL AND ROW
        }

        self.out.write_all(&frame)?;
        self.out.flush()?;
        Ok(())
    }

    pub fn add(&mut self, widget: Box<dyn Widget>) -> WidgetId {
        let id = WidgetId(self.next_id);
        self.next_id += 1;
        self.widgets.push((id, widget));
        id
    }

    pub fn focus(&mut self, id: WidgetId) {
        self.focused = Some(id);
    }

    pub fn handle_event(&mut self, event: Event, state: &mut State) -> Handled {
        let Some(focused) = self.active(state) else {
            return Handled::No;
        };
        match self.widgets.iter_mut().find(|(id, _)| *id == focused) {
            Some((_, el)) => {
                let handled = el.handle_event(event, state);
                for widget in &self.widgets {
                    widget.1.update(state);
                }
                handled
            }
            None => Handled::No,
        }
    }

    fn active(&self, state: &State) -> Option<WidgetId> {
        self.widgets
            .iter()
            .rev()
            .find(|(_, w)| w.wants_focus(state))
            .map(|(id, _)| *id)
            .or(self.focused)
    }
}
