use iced::{
    Theme, border,
    widget::{TextInput, text_input},
};

use crate::{BORDER_RADIUS, INPUT_PADDING, INPUT_TEXT_SIZE, Message};

pub fn prompt<'a>(text_state: &'a str) -> TextInput<'a, Message> {
    let input_placeholder = "Search...";

    text_input(input_placeholder, text_state)
        .on_input(Message::Search)
        .size(INPUT_TEXT_SIZE)
        .padding(INPUT_PADDING)
        .style(|theme: &Theme, _| {
            let pallete = theme.extended_palette();
            let base_theme = text_input::Style {
                background: pallete.background.weak.color.into(),
                border: border::rounded(BORDER_RADIUS)
                    .color(pallete.secondary.weak.color)
                    .width(2),
                icon: pallete.background.weak.color,
                placeholder: pallete.background.base.text,
                value: pallete.background.weak.text,
                selection: pallete.background.weak.color,
            };
            base_theme
        })
}
