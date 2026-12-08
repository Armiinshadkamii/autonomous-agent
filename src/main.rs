mod agent;
mod llm;
mod mapper;

use agent::run_conversation;
use llm::{LlamaCppConfig, LlmProvider, create_provider};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = LlamaCppConfig {
        base_url: "http://localhost:8080".to_string(),
        model: "Qwen2.5-7B-Instruct".to_string(),
    };

    let provider: Box<dyn LlmProvider> =
        create_provider(llm::ProviderConfig::LlamaCpp(config));

    run_conversation(provider.as_ref()).await?;

    Ok(())
}