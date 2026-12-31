use std::io::{self, stdin, stdout};

use termion::{
    event::{Event, Key},
    input::{MouseTerminal, TermRead},
    raw::IntoRawMode,
    screen::IntoAlternateScreen,
};

use crate::{
    renderer::Screen,
    state::{Prompt, State},
    widgets::{StatusBar, TextArea},
};

mod renderer;
mod state;
mod syntax;
mod theme;
mod widgets;

fn main() -> io::Result<()> {
    let Some(path) = std::env::args_os().nth(1) else {
        eprintln!("Invalid usage, please pass a file to open with mcr <path>");
        std::process::exit(1);
    };

    // create state before switching to raw mode so we can still eprintln normally if open fails
    let state_result = State::open(path.into());
    if let Err(open_error) = state_result {
        eprintln!("Could not open file: {}", open_error);
        std::process::exit(1);
    }
    let mut state = state_result.unwrap();

    let stdout = MouseTerminal::from(stdout().into_raw_mode()?.into_alternate_screen()?); // who thought wrapper types are a good idea
    let stdin = stdin();

    let term_size = termion::terminal_size()?;
    let mut screen = Screen::init(stdout, term_size.1 as usize, term_size.0 as usize)?;
    let editor = screen.add(Box::new(TextArea::new(
        0,
        0,
        term_size.0 as usize,
        term_size.1 as usize - 1,
    )));
    screen.add(Box::new(StatusBar {
        x: 0,
        y: term_size.1 as usize - 1,
        w: term_size.0 as usize,
    }));
    screen.focus(editor);
    screen.render(&state)?;

    for event in stdin.events() {
        let event = event?;
        if event == Event::Key(Key::Ctrl('q')) {
            if !state.doc.undo_stack.is_empty() {
                state.prompt = Some(Prompt::UnsavedChanges);
                screen.render(&state)?;
                continue;
            } else {
                break;
            }
        }
        screen.handle_event(event, &mut state);
        screen.render(&state)?;
        if state.should_quit {
            break;
        }
    }

    Ok(())
}
