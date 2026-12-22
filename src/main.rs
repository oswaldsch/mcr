use std::io::{self, stdin, stdout};

use termion::{event::Key, input::TermRead, raw::IntoRawMode, screen::IntoAlternateScreen};

use crate::{
    elements::{State, TextArea},
    renderer::Screen,
};

mod elements;
mod renderer;

fn main() -> io::Result<()> {
    let stdout = stdout().into_raw_mode()?.into_alternate_screen()?;
    let stdin = stdin();

    let term_size = termion::terminal_size()?;
    let mut state = State::default();
    let mut screen = Screen::init(stdout, term_size.1 as usize, term_size.0 as usize)?;
    let editor = screen.add(Box::new(TextArea::new(
        0,
        0,
        term_size.0 as usize,
        term_size.1 as usize,
    )));
    screen.focus(editor);
    screen.render(&state)?;

    for key in stdin.keys() {
        let key = key?;
        if key == Key::Ctrl('q') {
            break;
        }
        screen.handle_key(key, &mut state);
        screen.render(&state)?;
    }

    Ok(())
}
