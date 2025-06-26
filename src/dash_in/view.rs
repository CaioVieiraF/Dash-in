use crate::AiMessage;
use crate::widgets::prompt::prompt;
use crate::widgets::scrollable::scrollable;
use iced::Pixels;
use iced::widget::{Column, markdown};
use iced::{
    Background, Border, Color, Element,
    Length::{self, Fill},
    border::Radius,
    widget::{Container, column, container, text},
};

use crate::{
    BORDER_RADIUS, BORDER_WIDTH, CONTENT_PADDING, Message, RESULT_TEXT_SIZE,
    widgets::list_button::list_button,
};

use super::{DashIn, LaunchMode};

pub fn app_launcher(state: &DashIn) -> Container<Message> {
    let mut item_list: Column<Message> = column![].spacing(5);

    if let LaunchMode::AppLauncher {
        search_app_list, ..
    } = &state.mode
    {
        item_list = column(
            search_app_list
                .iter()
                .map(|name| list_button(name).on_press(Message::Send).into()),
        )
        .spacing(5);
    }

    container(item_list).center_x(Fill)
}

pub fn show_ai_result(state: &DashIn) -> Container<Message> {
    if let LaunchMode::AiPrompt { output, .. } = &state.mode {
        let mut settings = markdown::Settings {
            text_size: Pixels::from(RESULT_TEXT_SIZE),
            code_size: Pixels::from(RESULT_TEXT_SIZE),
            ..Default::default()
        };

        let formated_content = markdown(
            output,
            settings,
            markdown::Style::from_palette(state.theme().palette()),
        )
        .map(|l| Message::Ai(AiMessage::LinkClicked(l)));

        container(formated_content).padding(CONTENT_PADDING)
    } else {
        container(text("...")).padding(CONTENT_PADDING)
    }
}

pub fn view(state: &DashIn) -> Element<Message> {
    let app_content = column![
        prompt(&state.input)
            .on_input(Message::Typing)
            .id("prompt")
            .on_submit(Message::Send),
        scrollable(show_ai_result(&state)),
    ]
    .spacing(10);

    container(app_content)
        .padding(CONTENT_PADDING)
        .style(|theme| {
            let palette = theme.extended_palette();
            iced::widget::container::Style {
                border: Border {
                    width: BORDER_WIDTH,
                    radius: Radius::new(BORDER_RADIUS),
                    color: Color::from_rgb(0.3, 0.3, 0.3),
                    ..Default::default()
                },
                background: Some(Background::from(palette.primary.weak.color)),
                ..Default::default()
            }
        })
        .center_x(Fill)
        .height(Length::Shrink)
        .into()
}
