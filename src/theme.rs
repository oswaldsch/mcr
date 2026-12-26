use std::collections::HashMap;

use crate::renderer::Color;

pub struct Theme {
    colors: HashMap<String, Color>,
}

impl Theme {
    pub fn get_color(&self, name: &str) -> &Color {
        if let Some(color) = self.colors.get(name) {
            color
        } else if let Some((parent, _)) = name.rsplit_once('.') {
            self.get_color(parent)
        } else {
            &self.colors["default"]
        }
    }
}

impl Default for Theme {
    fn default() -> Self {
        let colors = [
            ("default", Color::Default),
            ("comment", Color::Rgb(110, 118, 135)),
            ("todo", Color::Rgb(250, 200, 90)),
            ("statement", Color::Rgb(200, 130, 235)),
            ("identifier", Color::Rgb(105, 175, 250)),
            ("type", Color::Rgb(240, 200, 120)),
            ("special", Color::Rgb(95, 205, 215)),
            ("preproc", Color::Rgb(95, 205, 215)),
            ("symbol", Color::Rgb(170, 180, 200)),
            ("constant", Color::Rgb(240, 160, 100)),
            ("constant.string", Color::Rgb(150, 205, 125)),
            ("constant.specialChar", Color::Rgb(95, 205, 215)),
            ("underlined", Color::Rgb(105, 175, 250)),
            ("error", Color::Rgb(240, 100, 110)),
            ("selection", Color::Rgb(50, 60, 85)),
            ("gutter", Color::Rgb(110, 110, 110)),
        ];

        Theme {
            colors: colors
                .into_iter()
                .map(|(group, color)| (group.to_string(), color))
                .collect(),
        }
    }
}
