use dash_in::DashIn;
use iced::{Task, widget::text_input::Id};

mod dash_in;
mod widgets;

pub const BORDER_WIDTH: f32 = 2.0;
pub const BORDER_RADIUS: f32 = 4.0;
pub const INPUT_PADDING: u16 = 20;
pub const CONTENT_PADDING: u16 = 10;
pub const TEXT_SIZE: u16 = 40;
pub const WINDOW_HEIGHT: f32 = TEXT_SIZE as f32
    + INPUT_PADDING as f32 * 2.0
    + BORDER_WIDTH * 2.0
    + CONTENT_PADDING as f32 * 2.0;
pub const WINDOW_WIDTH: f32 = 1000.0;

#[derive(Debug, Clone)]
pub enum Message {
    Search(String),
    PromptFocus(Id),
    Launch,
    Close,
}

fn main() -> iced::Result {
    iced::application("dash-in", dash_in::update, dash_in::view)
        .centered()
        .resizable(false)
        .decorations(false)
        .level(iced::window::Level::AlwaysOnTop)
        .window_size((WINDOW_WIDTH, WINDOW_HEIGHT))
        .subscription(dash_in::on_window_event)
        .theme(DashIn::theme)
        .run_with(|| {
            (
                DashIn::with_mode(dash_in::LaunchMode::AiPrompt),
                Task::none(),
            )
        })
}
