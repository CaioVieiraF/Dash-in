use iced::{
    Background, Border, Color, Element,
    Length::{self, Fill},
    border::Radius,
    widget::{Container, column, container, text},
};
use iced::widget::Column;
use crate::{
    BORDER_RADIUS, BORDER_WIDTH, CONTENT_PADDING, Message, RESULT_TEXT_SIZE,
    widgets::{list_button::list_button, prompt::prompt},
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
    let mut content = text("...");
    if let LaunchMode::AiPrompt { output, .. } = &state.mode {
        content = text(output.clone()).size(RESULT_TEXT_SIZE);
    }

    container(content).max_height(800).padding(CONTENT_PADDING)
}

pub fn view(state: &DashIn) -> Element<Message> {
    let app_content = column![
        prompt(&state.input)
            .on_input(Message::Typing)
            .id("prompt")
            .on_submit(Message::Send),
        show_ai_result(&state)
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
