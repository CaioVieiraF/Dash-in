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
                unimplemented!();
            }

            state.input = content.into();
            state.awaiting = false;

            Task::none()
        }
        Message::Send => match &mut state.mode {
            LaunchMode::AiPrompt { output, ollama } => {
                output.clear();
                ollama.clear();
                ollama.set_message(state.input.clone());

                state.awaiting = true;

                if let Some(msg) = ollama.get_message() {
                    Task::future(Ollama::ask(msg.clone(), ollama.get_model())).then(|r| {
                        let task = Task::run(r.bytes_stream(), |m| {
                            Message::Ai(AiMessage::ReceiveStream(m.unwrap()))
                        })
                        .abortable();

                        task.0
                    })
                } else {
                    Task::none()
                }
            }
            LaunchMode::AppLauncher { app_name, .. } => {
                if let Some(name) = app_name {
                    open_app(name.to_string());
                }

                iced::exit()
            }
        },

        Message::Ai(AiMessage::Finished) => {
            state.awaiting = false;

            Task::none()
        }

        Message::Ai(AiMessage::ReceiveStream(result)) => {
            if let LaunchMode::AiPrompt { output, ollama, .. } = &mut state.mode {
                if let Ok(msg) = serde_json::from_slice::<OllamaResponse>(&result) {
                    ollama.append(&msg.message.content);

                    output.clear();
                    output.extend(markdown::parse(ollama.output()));
                }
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
