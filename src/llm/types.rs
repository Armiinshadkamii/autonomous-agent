#[derive(serde::Serialize)]
pub struct Message {
    pub role: String,
    pub content: String,
}

pub struct GenerationSettings {
    pub temperature: f32,
    pub max_tokens: u32,
}

pub struct LlamaCppConfig {
    pub base_url: String,
    pub model: String,
}

pub struct LlmResponse {
    pub role: String,
    pub content: String,
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32
}

#[derive(Debug)]
pub enum LlmError {
    Connection(String),
    Request(String),
    InvalidResponse(String),
}

impl std::fmt::Display for LlmError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LlmError::Connection(msg) => write!(f, "Connection error: {}", msg),
            LlmError::Request(msg) => write!(f, "Request error: {}", msg),
            LlmError::InvalidResponse(msg) => write!(f, "Invalid response: {}", msg),
        }
    }
}

impl std::error::Error for LlmError {}

pub enum ProviderConfig {
    LlamaCpp(LlamaCppConfig),
}
