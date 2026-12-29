use termion::event::{Event, Key};

use crate::{
    renderer::{Buffer, Handled, Widget},
    state::{DisplayPosition, Prompt, State, StatusMsg},
};

pub struct StatusBar {
    pub x: usize,
    pub y: usize,
    pub w: usize,
}

impl Widget for StatusBar {
    fn render(&self, state: &State, buffer: &mut Buffer) {
        let msg = match &state.prompt {
            Some(prompt) => &prompt.text(),
            None => match &state.status {
                StatusMsg::None => "",
                StatusMsg::FileSaved => "saved file",
                StatusMsg::FileSaveError(msg) => &format!("could not save file: {}", msg),
            },
        };
        for (i, ch) in msg.chars().take(self.w).enumerate() {
            buffer.data[self.y * buffer.width + (i + self.x)].c = Some(ch);
        }
    }

    fn handle_event(&mut self, event: Event, state: &mut State) -> Handled {
        match &mut state.prompt {
            Some(Prompt::UnsavedChanges) => match event {
                Event::Key(Key::Char('y')) => {
                    if let Some(prompt) = state.prompt.take() {
                        state.confirm(prompt);
                    }
                }
                Event::Key(Key::Char('n') | Key::Esc) => state.prompt = None,
                _ => {}
            },
            Some(Prompt::Search { query, origin }) => match event {
                Event::Key(Key::Char('\n')) => {
                    if let Some(prompt) = state.prompt.take() {
                        state.confirm(prompt);
                    }
                }
                Event::Key(Key::Char(ch)) => query.push(ch),
                Event::Key(Key::Esc) => state.prompt = None,
                _ => {}
            },
            _ => return Handled::No,
        }
        Handled::Yes
    }

    fn cursor(&self, _state: &State) -> Option<DisplayPosition> {
        None
    }

    fn wants_focus(&self, state: &State) -> bool {
        state.prompt.is_some()
    }

    fn update(&self, state: &mut State) {}
}
