use iced::{Task, widget::text_input};

use crate::{Message, ollama::ask_ai};

use super::{DashIn, LaunchMode};

fn open_app(name: impl Into<String>) {
    let name = name.into();
    println!("{name}");
}

pub fn update(state: &mut DashIn, message: Message) -> Task<Message> {
    match message {
        Message::Search(content) => {
            state.search_app_list = state
                .all_apps
                .iter()
                .filter(|x| x.to_lowercase().contains(&content.to_lowercase()))
                .map(|y| *y)
                .collect();
            state.input = content.into();
            Task::none()
        }
        Message::Launch => match state.mode {
            LaunchMode::AiPrompt => Task::perform(ask_ai(state.input.clone()), Message::Done),
            LaunchMode::AppLauncher => {
                if let Some(name) = &state.app_name {
                    open_app(*name);
                }

                iced::exit()
            }
        },
        Message::Done(s) => {
            state.output_from_ai = s;
            Task::none()
        }
        Message::PromptFocus(input_id) => text_input::focus(input_id),
        Message::Close => iced::exit(),
    }
}
