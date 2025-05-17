use std::fmt::Display;

enum OllamaRole {
    User,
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

struct OllamaMsg {
    role: OllamaRole,
    content: String,
}

struct Payload {
    model: String,
    messages: Vec<OllamaMsg>,
}

struct OllamaResponse {
    model: String,
    created_at: String,
    response: String,
    done: bool,
}

pub async fn ask_ai(prompt_text: String) -> String {
    let result = prompt_text;
    let url = "http://localhost:11434/api/generate";

    result
}
