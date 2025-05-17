use iced::{
    Alignment::Center,
    Length::Fill,
    Theme,
    alignment::Horizontal::Left,
    border::{self},
    widget::{Button, button, text},
};

use crate::{BORDER_RADIUS, INPUT_TEXT_SIZE, Message};

pub fn list_button<'a>(content: &'a str) -> Button<'a, Message> {
    button(
        text(content)
            .width(Fill)
            .align_x(Left)
            .align_y(Center)
            .size(INPUT_TEXT_SIZE),
    )
    .style(|theme: &Theme, status| {
        let pallete = theme.extended_palette();

        let base_theme = button::Style {
            text_color: pallete.background.base.text,
            ..button::Style::default()
        };

        match status {
            button::Status::Disabled | button::Status::Active => base_theme,
            button::Status::Hovered | button::Status::Pressed => button::Style {
                background: Some(pallete.background.strong.color.into()),
                text_color: pallete.background.strong.text,
                border: border::rounded(BORDER_RADIUS).color(pallete.background.weak.color),
                ..base_theme
            },
        }
    })
    .width(Fill)
    .into()
}
