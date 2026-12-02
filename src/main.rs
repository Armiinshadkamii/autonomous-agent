// {
//   "choices": [
//     {
//       "message": {
//         "role": "assistant",
//         "content": "Rust ownership is a core concept..."
//       }
//     }
//   ],
//   "usage": {
//     "completion_tokens": 58,
//     "prompt_tokens": 37,
//     "total_tokens": 95
//   }
// }
mod llm;
mod mapper;

use llm::{
    GenerationSettings, LlamaCppConfig, LlmProvider, Message, create_provider,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = LlamaCppConfig {
        base_url: "http://localhost:8080".to_string(),
        model: "Qwen2.5-7B-Instruct".to_string(),
    };
    let messages = vec![Message {
        role: "user".to_string(),
        content: "Explain Rust ownership in two sentences.".to_string(),
    }];
    let settings = GenerationSettings {
        temperature: 0.7,
        max_tokens: 256,
    };

    // dynamic dispatch
    let provider: Box<dyn LlmProvider> = create_provider(llm::ProviderConfig::LlamaCpp(config));

    let response = provider.generate(messages, settings).await?;

    println!("Qwen: {}", response.content);
    println!("Prompt tokens: {}", response.prompt_tokens);
    println!("Completion tokens: {}", response.completion_tokens);
    println!("total tokens: {}", response.total_tokens);

    Ok(())
}
