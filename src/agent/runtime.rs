use crate::llm::{GenerationSettings, LlmError, LlmProvider, Message, append_history};
use std::io::{self, Write};

pub async fn run_conversation(provider: &dyn LlmProvider) -> Result<(), LlmError> {
    let mut messages: Vec<Message> = vec![];

    loop {
        print!("> ");
        io::stdout().flush()?;

        // Read user input
        let stdin = io::stdin();
        let mut user_input: String = String::new();
        let bytes_read = stdin.read_line(&mut user_input)?;
        
        if bytes_read == 0 {
            break;
        }

        let user_input = user_input.trim().to_string();

        if user_input.is_empty() {
            continue;
        }

        if user_input == "exit" {
            break;
        }

        // Append history
        append_history(&mut messages, "user".to_string(), user_input);

        let response = provider
            .generate(
                &messages,
                GenerationSettings {
                    temperature: 0.7,
                    max_tokens: 256,
                },
            )
            .await?;

        println!("{}", response.content);

        append_history(&mut messages, response.role, response.content);
    }

    Ok(())
}
