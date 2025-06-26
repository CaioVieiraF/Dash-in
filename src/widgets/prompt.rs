use crate::{BORDER_RADIUS, INPUT_PADDING, INPUT_TEXT_SIZE, Message};
use iced::{
    Theme,
    border::{self, Radius},
    widget::{TextInput, text_input},
};

pub fn prompt(text_state: &str) -> TextInput<Message> {
    let input_placeholder = "Search...";

    text_input(input_placeholder, text_state)
        .on_input(Message::Typing)
        .size(INPUT_TEXT_SIZE)
        .padding(INPUT_PADDING)
        .style(|theme: &Theme, status| {
            let pallete = theme.extended_palette();
            let base_theme = text_input::Style {
                background: pallete.secondary.weak.color.into(),
                border: border::rounded(Radius::new(0).left(BORDER_RADIUS)),
                icon: pallete.secondary.base.color,
                placeholder: pallete.background.base.text,
                value: pallete.secondary.base.text,
                selection: pallete.secondary.strong.color,
            };

            match status {
                _ => base_theme,
            }
        })
}
