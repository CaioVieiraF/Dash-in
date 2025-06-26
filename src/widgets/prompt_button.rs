use iced::{
    Shadow, Theme,
    border::{self, Radius},
    widget::{Button, button, text},
};

use crate::{BORDER_RADIUS, INPUT_PADDING, INPUT_TEXT_SIZE, Message};

pub fn prompt_button(content: &str) -> Button<Message> {
    let content = text(content).size(INPUT_TEXT_SIZE);
    button(content)
        .style(|theme: &Theme, status| {
            let pallete = theme.extended_palette();

            match status {
                button::Status::Active => button::Style {
                    background: Some(pallete.primary.weak.color.into()),
                    text_color: pallete.primary.weak.text,
                    border: border::rounded(Radius::new(0).right(BORDER_RADIUS)),
                    shadow: Shadow::default(),
                },
                button::Status::Disabled => button::Style {
                    background: Some(pallete.primary.weak.color.into()),
                    text_color: pallete.primary.weak.text,
                    border: border::rounded(Radius::new(0).right(BORDER_RADIUS)),
                    shadow: Shadow::default(),
                },
                button::Status::Hovered => button::Style {
                    background: Some(pallete.primary.strong.color.into()),
                    text_color: pallete.primary.weak.text,
                    border: border::rounded(Radius::new(0).right(BORDER_RADIUS)),
                    shadow: Shadow::default(),
                },
                button::Status::Pressed => button::Style {
                    background: Some(pallete.primary.strong.color.into()),
                    text_color: pallete.primary.weak.text,
                    border: border::rounded(Radius::new(0).right(BORDER_RADIUS)),
                    shadow: Shadow::default(),
                },
            }
        })
        .padding(INPUT_PADDING)
        .into()
}
