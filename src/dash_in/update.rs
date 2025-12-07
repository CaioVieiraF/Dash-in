use genai::Client;
use genai::chat::{ChatMessage, ChatRequest, ChatStreamResponse};
use iced::widget::markdown;
use iced::{Task, widget::text_input};

use super::{DashIn, LaunchMode};
use crate::{AiMessage, Message};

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
            LaunchMode::AiPrompt { output, model, .. } => {
                output.clear();
                state.awaiting = true;

                let user_input = state.input.clone();
                let client = Client::default();
                let model = model.clone();

                let chat_req = ChatRequest::new(vec![ChatMessage::user(user_input)]);

                Task::perform(
                    async move { client.exec_chat(model.as_str(), chat_req, None).await },
                    |r| {
                        if let Ok(m) = r {
                            Message::Ai(AiMessage::Response(m))
                        } else {
                            Message::Ai(AiMessage::Failed)
                        }
                    },
                )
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

        Message::Ai(AiMessage::Response(response)) => {
            if let LaunchMode::AiPrompt {
                output,
                output_text,
                ..
            } = &mut state.mode
            {
                if let Some(msg) = response.content.first_text() {
                    output_text.push_str(msg);

                    output.clear();
                    output.extend(markdown::parse(&output_text));
                }
            }

            Task::none()
        }

        Message::Ai(AiMessage::Failed) => {
            todo!("When the response from ollama fails")
        }
        Message::Ai(AiMessage::LinkClicked(_)) => {
            unimplemented!()
        }
        Message::PromptFocus(input_id) => text_input::focus(input_id),
        Message::Close => iced::exit(),
    }
}
