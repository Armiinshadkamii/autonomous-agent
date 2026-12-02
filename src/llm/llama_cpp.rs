use crate::mapper::Choice;

use super::LlamaCppConfig;

use super::{GenerationSettings, LlmError, LlmProvider, LlmResponse, Message};
use async_trait::async_trait;

pub struct LlamaCppProvider {
    client: reqwest::Client,
    config: LlamaCppConfig,
}

impl LlamaCppProvider {
    pub fn new(config: LlamaCppConfig) -> Self {
        Self {
            client: reqwest::Client::new(),
            config,
        }
    }
}

#[async_trait]
impl LlmProvider for LlamaCppProvider {
    async fn generate(
        &self,
        messages: Vec<Message>,
        settings: GenerationSettings,
    ) -> Result<LlmResponse, LlmError> {
        let request = self
            .client
            .post(format!("{}/v1/chat/completions", self.config.base_url));
        let body = serde_json::json!({
            "model": &self.config.model,
            "messages": messages,
            "temperature": settings.temperature,
            "max_tokens": settings.max_tokens,
        });
        let response = request.json(&body);
        let response = response
            .send()
            .await
            .map_err(|e| LlmError::Connection(e.to_string()))?;

        let response = response
            .error_for_status()
            .map_err(|e| LlmError::Request(e.to_string()))?;

        let response_body = response
            .text()
            .await
            .map_err(|e| LlmError::InvalidResponse(e.to_string()))?;
        let parsed: crate::mapper::ChatCompletionResponse = serde_json::from_str(&response_body)
            .map_err(|e| LlmError::InvalidResponse(e.to_string()))?;

        let choice = parsed.choices.into_iter().next().ok_or_else(|| {
            LlmError::InvalidResponse("No choices returned by the LLM".to_string())
        })?;

        let prompt_tokens = parsed.usage.prompt_tokens;
        let completion_tokens = parsed.usage.completion_tokens;
        let role = choice.message.role;
        let content = choice.message.content;

        Ok(LlmResponse {
            role: (role),
            content: (content),
            prompt_tokens: (prompt_tokens),
            completion_tokens: (completion_tokens),
            total_tokens: parsed.usage.total_tokens,
        })
    }
}
