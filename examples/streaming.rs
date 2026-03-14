use azure_openai_rs::*;
use futures::StreamExt;

#[tokio::main]
async fn main() -> Result<(), AzureError> {
    let client = AzureOpenAI::new_from_dotenv()?;

    // --- Stream tokens as they arrive ---
    println!("=== Streaming response ===");
    let mut stream = client
        .chat()
        .system("You are a helpful assistant.")
        .user("Write a short poem about Rust programming.")
        .stream()
        .await?;

    while let Some(chunk) = stream.next().await {
        let chunk = chunk?;
        for choice in &chunk.choices {
            if let Some(ref content) = choice.delta.content {
                print!("{}", content);
            }
        }
    }
    println!();

    // --- Or collect all content at once ---
    println!("\n=== Collected stream ===");
    let stream = client
        .chat()
        .user("Tell me a one-liner joke.")
        .stream()
        .await?;

    let full_content = stream.collect_content().await?;
    println!("{}", full_content);

    Ok(())
}
