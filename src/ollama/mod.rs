pub struct Ollama {
    ai_output: String,
    ai_input: Option<String>,
}

impl Default for Ollama {
    fn default() -> Self {
        Ollama {
            ai_output: "Result will be shown here...".to_string(),
            ai_input: None,
        }
    }
}

impl Ollama {
    pub fn set_message(&mut self, msg: String) {
        self.ai_input = Some(msg);
    }

    pub fn get_message(&self) -> Option<&String> {
        self.ai_input.as_ref()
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
