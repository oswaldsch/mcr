use crate::renderer::{Cell, Color, Render, State};

pub struct TestWidget;

impl Render for TestWidget {
    fn render(&self, state: &State, buffer: &mut Vec<Cell>) {
        if state.color_flag {
            buffer.fill(Cell {
                c: Some('a'),
                bg: Color::Rgb(0, 0, 0),
                fg: Color::Rgb(255, 255, 255),
            });
        } else {
            buffer.fill(Cell {
                c: Some('b'),
                bg: Color::Rgb(255, 255, 255),
                fg: Color::Rgb(0, 0, 0),
            });
        }
    }
}
