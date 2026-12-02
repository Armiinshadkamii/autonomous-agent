#[derive(serde::Deserialize)]
pub struct ChatCompletionResponse {
    pub choices: Vec<Choice>,
    pub usage: Usage,
}

#[derive(serde::Deserialize)]
pub struct Choice {
    pub message: Message,
}

#[derive(serde::Deserialize)]
pub struct Message {
    pub role: String,
    pub content: String,
}

// pub completion_tokens: u32,  The number of tokens the model generated in its response.
// pub prompt_tokens: u32,  The number of tokens we sent to the model.
// pub total_tokens: u32,  The total number of tokens consumed by the request. usually prompt + completion
#[derive(serde::Deserialize)]
pub struct Usage {
    pub completion_tokens: u32,
    pub prompt_tokens: u32,
    pub total_tokens: u32,
}
