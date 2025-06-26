use iced::{
    Theme, border,
    widget::{TextInput, text_input},
};
use iced::widget::text_input::Status;
use crate::{BORDER_RADIUS, INPUT_PADDING, INPUT_TEXT_SIZE, Message};

pub fn prompt(text_state: &str) -> TextInput<Message> {
    let input_placeholder = "Search...";

    text_input(input_placeholder, text_state)
        .on_input(Message::Typing)
        .size(INPUT_TEXT_SIZE)
        .padding(INPUT_PADDING)
        .style(|theme: &Theme, status| {
            let pallete = theme.extended_palette();
            let base_theme = text_input::Style {
                background: pallete.background.weak.color.into(),
                border: border::rounded(BORDER_RADIUS)
                    .color(pallete.secondary.weak.color)
                    .width(2),
                icon: pallete.background.weak.color,
                placeholder: pallete.background.base.text,
                value: pallete.background.weak.text,
                selection: pallete.secondary.weak.color,
            };

            match status {
                _ => {
                    base_theme
                }
            }
        })
}
