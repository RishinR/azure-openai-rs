//! # azure-openai-rs
//!
//! A Rust SDK for the Azure OpenAI Service.
//!
//! ## Quick Start
//!
//! ```no_run
//! use azure_openai_rs::*;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), AzureError> {
//!     let client = AzureOpenAI::new_from_env()?;
//!
//!     // Simple chat
//!     let response = client
//!         .chat()
//!         .system("You are a helpful assistant")
//!         .user("Explain Rust lifetimes")
//!         .send()
//!         .await?;
//!
//!     println!("{}", response.content().unwrap_or("No response"));
//!     Ok(())
//! }
//! ```

pub mod client;
pub mod config;
pub mod error;
pub mod models;
pub mod streaming;

// Re-export main types for convenience
pub use client::{AzureOpenAI, ChatBuilder};
pub use config::AzureConfig;
pub use error::AzureError;
pub use models::audio::{SpeechRequest, TranscriptionRequest, TranscriptionResponse};
pub use models::chat::{
    ChatRequest, ChatRequestBuilder, ChatResponse, ChatStreamChunk, Choice, Delta, FunctionCall,
    FunctionDefinition, Message, ResponseMessage, StreamChoice, Tool, ToolCall, Usage,
};
pub use models::embedding::{
    EmbeddingData, EmbeddingInput, EmbeddingRequest, EmbeddingResponse, EmbeddingUsage,
};
pub use models::image::{ImageData, ImageRequest, ImageResponse};
pub use streaming::ChatStream;

