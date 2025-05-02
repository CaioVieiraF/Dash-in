use std::sync::Arc;

use iced::{
    Border, Color, Element,
    Length::Fill,
    Task, Theme,
    border::Radius,
    daemon::DefaultStyle,
    widget::{button, column, container, pick_list, text, text_input},
};

#[derive(Debug, Clone)]
enum Message {
    Search(String),
    SelectedApp,
}

#[derive(Default)]
struct AppState {
    input: String,
    app_name: Option<String>,
}

fn update(state: &mut AppState, message: Message) -> Task<Message> {
    match message {
        Message::Search(content) => {
            state.input = content;
            Task::none()
        }
        Message::SelectedApp => iced::exit(),
    }
}

fn view(state: &AppState) -> Element<Message> {
    let input_placeholder = "Search...";

    let app_list = ["Firefox", "Alacritty", "Steam"];
    let item_button = |content| {
        button(content)
            .width(Fill)
            .height(40)
            .style(|theme, status| match status {
                button::Status::Pressed => iced::widget::button::Style {
                    ..Default::default()
                },
                button::Status::Hovered => iced::widget::button::Style {
                    ..Default::default()
                },
                button::Status::Disabled => iced::widget::button::Style {
                    ..Default::default()
                },
                button::Status::Active => iced::widget::button::Style {
                    ..Default::default()
                },
            })
    };

    let item_list =
        column(app_list.map(|name| item_button(name).on_press(Message::SelectedApp).into()));

    let app_content = column![
        text_input(input_placeholder, &state.input)
            .on_input(Message::Search)
            .size(20),
        container(item_list).center_x(Fill)
    ]
    .spacing(10);

    container(app_content)
        .padding(10)
        .style(|_| iced::widget::container::Style {
            border: Border {
                width: 2.0,
                radius: Radius::new(2.0),
                color: Color::from_rgb(0.3, 0.3, 0.3),
                ..Default::default()
            },
            ..Default::default()
        })
        .center_x(Fill)
        .height(Fill)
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
