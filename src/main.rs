use std::io::{self, stdin, stdout};

use termion::{event::Key, input::TermRead, raw::IntoRawMode, screen::IntoAlternateScreen};

use crate::{
    elements::TestWidget,
    renderer::{Screen, State},
};

mod elements;
mod renderer;

fn main() -> io::Result<()> {
    let mut stdout = stdout().into_raw_mode()?.into_alternate_screen()?;
    let stdin = stdin();

    let term_size = termion::terminal_size()?;
    let mut state = State { color_flag: true };
    let mut screen = Screen::init(stdout, term_size.1 as usize, term_size.0 as usize)?;
    screen.elements.push(Box::new(TestWidget {}));

    for key in stdin.keys() {
        match key.unwrap() {
            Key::Ctrl('q') => {
                break;
            }
            _ => {}
        }
        screen.render(&state)?;
        state.color_flag.toggle();
    }

    Ok(())
}
