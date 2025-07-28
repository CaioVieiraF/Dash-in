use std::{fmt::Display, sync::Arc};

use reqwest::Response;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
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

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OllamaMsg {
    role: OllamaRole,
    pub content: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct OllamaPayload {
    model: String,
    messages: Vec<OllamaMsg>,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct OllamaResponse {
    model: String,
    created_at: String,
    pub message: OllamaMsg,
    done: bool,
}

pub struct Ollama {
    model: Arc<str>,
    ai_output: String,
    ai_input: Option<String>,
}

impl OllamaPayload {
    fn new(value: String, model: String) -> Self {
        let messages = vec![OllamaMsg {
            role: OllamaRole::User,
            content: value.clone(),
        }];

        OllamaPayload { model, messages }
    }
}

impl Default for Ollama {
    fn default() -> Self {
        Ollama {
            model: Arc::from("gemma3:12b"),
            ai_output: "Result will be shown here...".to_string(),
            ai_input: None,
        }
    }
}

impl Ollama {
    pub async fn ask(msg: String, model: String) -> Response {
        let payload = OllamaPayload::new(msg, model);
        let url = "http://localhost:11434/api/chat";
        let client = reqwest::Client::new();
        let response = client.post(url).json(&payload).send().await.ok().unwrap();

        response
    }

    pub fn set_message(&mut self, msg: String) {
        self.ai_input = Some(msg);
    }

    pub fn get_message(&self) -> Option<&String> {
        self.ai_input.as_ref()
    }

    pub fn get_model(&self) -> String {
        self.model.to_string()
    }

    pub fn output(&self) -> &str {
        &self.ai_output
    }

    pub fn append(&mut self, str: &str) {
        self.ai_output.push_str(str);
    }

    pub fn clear(&mut self) {
        self.ai_output.clear();
    }
}
