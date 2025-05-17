use dash_in::DashIn;
use iced::{Size, Task, widget::text_input::Id, window};

mod dash_in;
mod ollama;
mod widgets;

pub const BORDER_WIDTH: f32 = 2.0;
pub const BORDER_RADIUS: f32 = 4.0;
pub const INPUT_PADDING: u16 = 20;
pub const CONTENT_PADDING: u16 = 10;
pub const INPUT_TEXT_SIZE: u16 = 40;
pub const RESULT_TEXT_SIZE: u16 = 24;
pub const WINDOW_HEIGHT: f32 = 800.0;
pub const WINDOW_WIDTH: f32 = 1000.0;

#[derive(Debug, Clone)]
pub enum Message {
    Search(String),
    PromptFocus(Id),
    Done(String),
    Launch,
    Close,
}

fn main() -> iced::Result {
    iced::application("dash-in", dash_in::update, dash_in::view)
        .centered()
        .window(window::Settings {
            size: Size::from((WINDOW_WIDTH, WINDOW_HEIGHT)),
            transparent: true,
            decorations: false,
            resizable: false,
            level: window::Level::AlwaysOnTop,
            ..Default::default()
        })
        .subscription(dash_in::on_window_event)
        .theme(DashIn::theme)
        .run_with(|| {
            (
                DashIn::with_mode(dash_in::LaunchMode::AiPrompt),
                Task::none(),
            )
        })
}
