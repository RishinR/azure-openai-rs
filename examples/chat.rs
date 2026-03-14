use azure_openai_rs::*;

#[tokio::main]
async fn main() -> Result<(), AzureError> {
    // Loads .env file from current directory, then reads env vars:
    //   AZURE_OPENAI_ENDPOINT, AZURE_OPENAI_API_KEY,
    //   AZURE_OPENAI_API_VERSION, AZURE_OPENAI_DEPLOYMENT
    let client = AzureOpenAI::new_from_dotenv()?;

    // --- Builder pattern (recommended) ---
    let response = client
        .chat()
        .system("You are a helpful Rust programming assistant.")
        .user("Explain Rust lifetimes in 3 sentences.")
        .temperature(0.7)
        .max_tokens(200)
        .send()
        .await?;

    println!("=== Builder pattern ===");
    println!("{}", response.content().unwrap_or("No response"));
    if let Some(usage) = &response.usage {
        println!(
            "Tokens: {} prompt + {} completion = {} total",
            usage.prompt_tokens, usage.completion_tokens, usage.total_tokens
        );
    }

    // --- Simple message list ---
    let response = client
        .chat_simple(vec![
            Message::system("You are a helpful assistant."),
            Message::user("What is 2 + 2?"),
        ])
        .await?;

    println!("\n=== Simple chat ===");
    println!("{}", response.content().unwrap_or("No response"));

    Ok(())
}
