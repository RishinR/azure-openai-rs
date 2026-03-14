# azure-openai-rs

A Rust SDK for the [Azure OpenAI Service](https://learn.microsoft.com/en-us/azure/ai-services/openai/).

Fully async, with streaming support, builder pattern API, and `.env` file loading.

## Features

- **Chat completions** with builder pattern
- **Streaming** (SSE) with `futures::Stream`
- **Embeddings** (single and batch)
- **Image generation** (DALL-E)
- **Audio** — transcription (Whisper) and text-to-speech
- **Tool/function calling**
- **Environment config** — `from_env()` or `from_dotenv()` (.env file)

## Quick Start

Add to your `Cargo.toml`:

```toml
[dependencies]
azure-openai-rs = "0.1"
tokio = { version = "1", features = ["full"] }
```

Create a `.env` file:

```
AZURE_OPENAI_ENDPOINT=https://your-resource.openai.azure.com
AZURE_OPENAI_API_KEY=your-api-key
AZURE_OPENAI_DEPLOYMENT=gpt-4o
```

### Chat (builder pattern)

```rust
use azure_openai_rs::*;

#[tokio::main]
async fn main() -> Result<(), AzureError> {
    let client = AzureOpenAI::new_from_dotenv()?;

    let response = client
        .chat()
        .system("You are a helpful assistant")
        .user("Explain Rust lifetimes")
        .temperature(0.7)
        .max_tokens(500)
        .send()
        .await?;

    println!("{}", response.content().unwrap_or("No response"));
    Ok(())
}
```

### Streaming

```rust
use azure_openai_rs::*;
use futures::StreamExt;

#[tokio::main]
async fn main() -> Result<(), AzureError> {
    let client = AzureOpenAI::new_from_dotenv()?;

    let mut stream = client
        .chat()
        .user("Write a poem about Rust")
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
    Ok(())
}
```

### Embeddings

```rust
use azure_openai_rs::*;

#[tokio::main]
async fn main() -> Result<(), AzureError> {
    let client = AzureOpenAI::new_from_dotenv()?;

    let response = client.embed("Hello, world!").await?;
    if let Some(embedding) = response.embedding() {
        println!("Dimensions: {}", embedding.len());
    }
    Ok(())
}
```

### Explicit config (no env vars)

```rust
use azure_openai_rs::*;

let config = AzureConfig::new(
    "https://your-resource.openai.azure.com",
    "your-api-key",
    "2024-02-15-preview",
    "gpt-4o",
);
let client = AzureOpenAI::new(config);
```

## Environment Variables

| Variable | Required | Default |
|---|---|---|
| `AZURE_OPENAI_ENDPOINT` | Yes | — |
| `AZURE_OPENAI_API_KEY` | Yes | — |
| `AZURE_OPENAI_API_VERSION` | No | `2024-02-15-preview` |
| `AZURE_OPENAI_DEPLOYMENT` | Yes | — |

## License

MIT
