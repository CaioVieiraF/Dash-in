use std::{fmt::Display, sync::Arc};

use crate::{AiMessage, Message};
use bytes::Bytes;
use futures_core::Stream;
use reqwest::Response;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub enum OllamaRole {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "assistant")]
    Assistant,
}

impl Display for OllamaRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let word = match self {
            OllamaRole::Assistant => "assistant",
            OllamaRole::User => "user",
        };
        writeln!(f, "{word}")
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct OllamaMsg {
    role: OllamaRole,
    pub content: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct OllamaPayload {
    model: String,
    messages: Vec<OllamaMsg>,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct OllamaResponse {
    model: String,
    created_at: String,
    pub message: OllamaMsg,
    done: bool,
}

pub struct Ollama {
    model: Arc<str>,
    ai_output: String,
}

impl From<String> for OllamaPayload {
    fn from(value: String) -> Self {
        let messages = vec![OllamaMsg {
            role: OllamaRole::User,
            content: value.clone(),
        }];

        OllamaPayload {
            model: "gemma3:12b".to_string(),
            messages,
        }
    }
}

impl Default for Ollama {
    fn default() -> Self {
        Ollama {
            model: Arc::from("gemma3:12b"),
            ai_output: String::new(),
        }
    }
}

impl Ollama {
    pub async fn ask(msg: impl Into<String>) -> Response {
        let payload = OllamaPayload::from(msg.into());

        let url = "http://localhost:11434/api/chat";
        let client = reqwest::Client::new();
        let mut response = client.post(url).json(&payload).send().await.ok().unwrap();
        response
    }
}
