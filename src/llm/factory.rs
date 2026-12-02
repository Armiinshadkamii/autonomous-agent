use super::llama_cpp::LlamaCppProvider;
use super::{LlmProvider, ProviderConfig};

pub fn create_provider(provider_config: ProviderConfig) -> Box<dyn LlmProvider> {
    match provider_config {
        ProviderConfig::LlamaCpp(config) => Box::new(LlamaCppProvider::new(config)),
    }
}
