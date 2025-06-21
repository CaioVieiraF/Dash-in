use bytes::Bytes;
use dash_in::DashIn;
use iced::{Size, Task, widget::text_input::Id, window};
use ollama::Ollama;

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
    PromptFocus(Id),
    Ai(AiMessage),
    Typing(String),
    Send,
    Close,
}

#[derive(Debug, Clone)]
pub enum AiMessage {
    ReceiveResponse(Bytes),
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
            let mode = dash_in::LaunchMode::AiPrompt {
                output: String::from("Result will be shown here..."),
            };

            (DashIn::with_mode(mode), Task::none())
        })
}
