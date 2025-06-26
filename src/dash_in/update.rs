use iced::widget::markdown;
use iced::{Task, widget::text_input};

use super::{DashIn, LaunchMode};
use crate::ollama::Ollama;
use crate::{AiMessage, Message, ollama::OllamaResponse};

fn open_app(name: String) {
    println!("{name}");
}

pub fn update(state: &mut DashIn, message: Message) -> Task<Message> {
    match message {
        Message::Typing(content) => {
            if let &mut LaunchMode::AppLauncher { .. } = &mut state.mode {
                // search_app_list = Vec::new();
                //
                //
                // search_app_list = all_apps
                //     .iter()
                //     .filter(|x| x.to_lowercase().contains(&content.to_lowercase()))
                //     .map(|y| y.clone())
                //     .collect();
                unimplemented!();
            }

            state.input = content.into();

            Task::none()
        }
        Message::Send => match &mut state.mode {
            LaunchMode::AiPrompt {
                output, raw_output, ..
            } => {
                output.clear();
                raw_output.clear();

                Task::future(Ollama::ask(state.input.clone())).then(|r| {
                    Task::run(r.bytes_stream(), |m| {
                        Message::Ai(AiMessage::ReceiveResponse(m.unwrap()))
                    })
                })
            }
            LaunchMode::AppLauncher { app_name, .. } => {
                if let Some(name) = app_name {
                    open_app(name.to_string());
                }

                iced::exit()
            }
        },

        Message::Ai(AiMessage::ReceiveResponse(result)) => {
            if let LaunchMode::AiPrompt {
                raw_output, output, ..
            } = &mut state.mode
            {
                if let Ok(msg) = serde_json::from_slice::<OllamaResponse>(&result) {
                    raw_output.push_str(&msg.message.content);

                    output.clear();
                    output.extend(markdown::parse(&raw_output));
                }
                //if let Ok(r) = result {
                //    if let Ok(msg) = serde_json::from_slice::<OllamaResponse>(&r) {
                //        state.output_from_ai.push_str(&msg.message.content);
                //    }
                //}
            }

            Task::none()
        }
        Message::Ai(AiMessage::LinkClicked(_)) => {
            unimplemented!()
        }
        Message::PromptFocus(input_id) => text_input::focus(input_id),
        Message::Close => iced::exit(),
    }
}
