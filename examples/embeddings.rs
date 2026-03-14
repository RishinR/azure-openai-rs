use azure_openai_rs::*;

#[tokio::main]
async fn main() -> Result<(), AzureError> {
    // Note: For embeddings, your AZURE_OPENAI_DEPLOYMENT should point
    // to an embeddings model (e.g., text-embedding-ada-002).
    let client = AzureOpenAI::new_from_dotenv()?;

    // --- Single embedding ---
    let response = client.embed("Hello, world!").await?;
    if let Some(embedding) = response.embedding() {
        println!("Embedding dimensions: {}", embedding.len());
        println!("First 5 values: {:?}", &embedding[..5.min(embedding.len())]);
    }

    // --- Batch embeddings ---
    let response = client
        .embed_batch(vec![
            "Rust is a systems programming language.".into(),
            "Python is great for data science.".into(),
        ])
        .await?;

    for (i, emb) in response.embeddings().iter().enumerate() {
        println!("Embedding {}: {} dimensions", i, emb.len());
    }

    println!("Total tokens used: {}", response.usage.total_tokens);

    Ok(())
}
