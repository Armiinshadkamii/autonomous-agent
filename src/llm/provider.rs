use async_trait::async_trait;

use super::{GenerationSettings, LlmError, LlmResponse, Message};

#[async_trait]
pub trait LlmProvider {
    async fn generate(
        &self,
        messages: &[Message],
        settings: GenerationSettings,
    ) -> Result<LlmResponse, LlmError>;
}
