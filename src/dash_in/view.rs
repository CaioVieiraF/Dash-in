use iced::{
    Border, Color, Element,
    Length::{self, Fill},
    border::Radius,
    widget::{column, container},
};

use crate::{
    BORDER_RADIUS, BORDER_WIDTH, CONTENT_PADDING, Message,
    widgets::{list_button::list_button, prompt::prompt},
};

use super::DashIn;

pub fn view<'a>(state: &'a DashIn) -> Element<'a, Message> {
    let item_list = column(
        state
            .search_app_list
            .iter()
            .map(|name| list_button(name).on_press(Message::Launch).into()),
    )
    .spacing(5);

    let _app_launcher = container(item_list).center_x(Fill);

    let app_content = column![
        prompt(&state.input)
            .on_input(Message::Search)
            .id("prompt")
            .on_submit(Message::Launch)
    ]
    .spacing(10);

    container(app_content)
        .padding(CONTENT_PADDING)
        .style(|_| iced::widget::container::Style {
            border: Border {
                width: BORDER_WIDTH,
                radius: Radius::new(BORDER_RADIUS),
                color: Color::from_rgb(0.3, 0.3, 0.3),
                ..Default::default()
            },
            ..Default::default()
        })
        .center_x(Fill)
        .height(Length::Shrink)
        .into()
}
