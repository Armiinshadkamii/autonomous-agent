use async_trait::async_trait;

use super::{GenerationSettings, LlmError, LlmResponse, Message};

#[async_trait]
pub trait LlmProvider {
    async fn generate(
        &self,
        messages: Vec<Message>,
        settings: GenerationSettings,
    ) -> Result<LlmResponse, LlmError>;
}
