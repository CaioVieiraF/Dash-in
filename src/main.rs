use std::sync::Arc;

use iced::{
    Border, Color, Element,
    Length::Fill,
    Task, Theme,
    widget::{column, container, text},
};

#[derive(Debug)]
enum Message {
    Search(String),
}

#[derive(Default)]
struct AppState {
    value: u32,
}

fn update(_state: &mut AppState, message: Message) -> Task<Message> {
    match message {
        Message::Search(_) => Task::none(),
    }
}

fn view(_state: &AppState) -> Element<Message> {
    container(column![text("Hello").size(20)])
        .padding(10)
        .style(|_| iced::widget::container::Style {
            border: Border {
                width: 2.0,
                color: Color::from_rgb(0.3, 0.3, 0.3),
                ..Default::default()
            },
            ..Default::default()
        })
        .center_x(Fill)
        .center_y(Fill)
        .into()
}

fn theme(_state: &AppState) -> Theme {
    Theme::TokyoNight
}

fn main() -> iced::Result {
    let (width, height) = (800f32, 600f32);

    iced::application("dash-in", update, view)
        .centered()
        .resizable(false)
        .decorations(false)
        .level(iced::window::Level::AlwaysOnTop)
        .window_size((width, height))
        .theme(theme)
        .run()
}
