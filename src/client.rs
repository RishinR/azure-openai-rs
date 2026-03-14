use crate::config::AzureConfig;
use crate::error::AzureError;
use crate::models::audio::{SpeechRequest, TranscriptionRequest, TranscriptionResponse};
use crate::models::chat::{ChatRequest, ChatRequestBuilder, ChatResponse, Message};
use crate::models::embedding::{EmbeddingInput, EmbeddingRequest, EmbeddingResponse};
use crate::models::image::{ImageRequest, ImageResponse};
use crate::streaming::ChatStream;
use reqwest::multipart;

/// The main Azure OpenAI client.
#[derive(Debug, Clone)]
pub struct AzureOpenAI {
    http: reqwest::Client,
    config: AzureConfig,
}

impl AzureOpenAI {
    /// Create a new client with the given configuration.
    pub fn new(config: AzureConfig) -> Self {
        Self {
            http: reqwest::Client::new(),
            config,
        }
    }

    /// Create a new client from environment variables.
    pub fn new_from_env() -> Result<Self, AzureError> {
        let config = AzureConfig::from_env()?;
        Ok(Self::new(config))
    }

    /// Create a new client by loading a `.env` file first, then reading env vars.
    pub fn new_from_dotenv() -> Result<Self, AzureError> {
        let config = AzureConfig::from_dotenv()?;
        Ok(Self::new(config))
    }

    /// Get a reference to the underlying config.
    pub fn config(&self) -> &AzureConfig {
        &self.config
    }

    /// Start building a chat request using the builder pattern.
    ///
    /// ```no_run
    /// # async fn example() -> Result<(), azure_openai_rs::AzureError> {
    /// # let client = azure_openai_rs::AzureOpenAI::new_from_env()?;
    /// let response = client
    ///     .chat()
    ///     .system("You are a helpful assistant")
    ///     .user("Explain Rust lifetimes")
    ///     .temperature(0.7)
    ///     .max_tokens(1000)
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn chat(&self) -> ChatBuilder<'_> {
        ChatBuilder {
            client: self,
            builder: ChatRequestBuilder::new(),
        }
    }

    /// Send a simple chat request with a list of messages.
    pub async fn chat_simple(&self, messages: Vec<Message>) -> Result<ChatResponse, AzureError> {
        let request = ChatRequest {
            messages,
            ..ChatRequest::default()
        };
        self.chat_complete(&request).await
    }

    /// Send a full chat completion request.
    pub async fn chat_complete(&self, request: &ChatRequest) -> Result<ChatResponse, AzureError> {
        let url = self.config.url("chat/completions");

        let response = self
            .http
            .post(&url)
            .header("api-key", &self.config.api_key)
            .json(request)
            .send()
            .await?;

        self.handle_response(response).await
    }

    /// Send a chat completion request and return a stream of chunks.
    pub async fn chat_stream(&self, request: &ChatRequest) -> Result<ChatStream, AzureError> {
        let url = self.config.url("chat/completions");

        let mut stream_request = request.clone();
        stream_request.stream = Some(true);

        let response = self
            .http
            .post(&url)
            .header("api-key", &self.config.api_key)
            .json(&stream_request)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let body = response.text().await.unwrap_or_default();
            return Err(AzureError::Api {
                status,
                message: body,
            });
        }

        Ok(ChatStream::new(response.bytes_stream()))
    }

    /// Generate embeddings for the given input text.
    pub async fn embed(&self, input: impl Into<String>) -> Result<EmbeddingResponse, AzureError> {
        let request = EmbeddingRequest {
            input: EmbeddingInput::Single(input.into()),
            encoding_format: None,
        };
        self.embed_request(&request).await
    }

    /// Generate embeddings for a batch of input texts.
    pub async fn embed_batch(&self, inputs: Vec<String>) -> Result<EmbeddingResponse, AzureError> {
        let request = EmbeddingRequest {
            input: EmbeddingInput::Batch(inputs),
            encoding_format: None,
        };
        self.embed_request(&request).await
    }

    /// Send a full embedding request.
    pub async fn embed_request(
        &self,
        request: &EmbeddingRequest,
    ) -> Result<EmbeddingResponse, AzureError> {
        let url = self.config.url("embeddings");

        let response = self
            .http
            .post(&url)
            .header("api-key", &self.config.api_key)
            .json(request)
            .send()
            .await?;

        self.handle_response(response).await
    }

    /// Generate an image using DALL-E.
    pub async fn generate_image(
        &self,
        request: &ImageRequest,
    ) -> Result<ImageResponse, AzureError> {
        let url = self.config.url("images/generations");

        let response = self
            .http
            .post(&url)
            .header("api-key", &self.config.api_key)
            .json(request)
            .send()
            .await?;

        self.handle_response(response).await
    }

    /// Transcribe audio using Whisper.
    pub async fn transcribe(
        &self,
        request: &TranscriptionRequest,
    ) -> Result<TranscriptionResponse, AzureError> {
        let url = self.config.url("audio/transcriptions");

        let file_bytes = tokio::fs::read(&request.file_path)
            .await
            .map_err(|e| AzureError::Config(format!("Failed to read audio file: {}", e)))?;

        let file_name = std::path::Path::new(&request.file_path)
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();

        let file_part = multipart::Part::bytes(file_bytes).file_name(file_name);

        let mut form = multipart::Form::new().part("file", file_part);

        if let Some(ref lang) = request.language {
            form = form.text("language", lang.clone());
        }
        if let Some(ref prompt) = request.prompt {
            form = form.text("prompt", prompt.clone());
        }
        if let Some(temp) = request.temperature {
            form = form.text("temperature", temp.to_string());
        }
        if let Some(ref fmt) = request.response_format {
            form = form.text("response_format", fmt.clone());
        }

        let response = self
            .http
            .post(&url)
            .header("api-key", &self.config.api_key)
            .multipart(form)
            .send()
            .await?;

        self.handle_response(response).await
    }

    /// Generate speech from text (text-to-speech).
    /// Returns raw audio bytes.
    pub async fn speech(&self, request: &SpeechRequest) -> Result<Vec<u8>, AzureError> {
        let url = self.config.url("audio/speech");

        let response = self
            .http
            .post(&url)
            .header("api-key", &self.config.api_key)
            .json(request)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let body = response.text().await.unwrap_or_default();
            return Err(AzureError::Api {
                status,
                message: body,
            });
        }

        Ok(response.bytes().await?.to_vec())
    }

    /// Handle an HTTP response, returning the deserialized body or an error.
    async fn handle_response<T: serde::de::DeserializeOwned>(
        &self,
        response: reqwest::Response,
    ) -> Result<T, AzureError> {
        if !response.status().is_success() {
            let status = response.status().as_u16();
            let body = response.text().await.unwrap_or_default();
            return Err(AzureError::Api {
                status,
                message: body,
            });
        }
        Ok(response.json().await?)
    }
}

/// Fluent builder for chat completion requests.
pub struct ChatBuilder<'a> {
    client: &'a AzureOpenAI,
    builder: ChatRequestBuilder,
}

impl<'a> ChatBuilder<'a> {
    pub fn system(mut self, content: impl Into<String>) -> Self {
        self.builder = self.builder.system(content);
        self
    }

    pub fn user(mut self, content: impl Into<String>) -> Self {
        self.builder = self.builder.user(content);
        self
    }

    pub fn assistant(mut self, content: impl Into<String>) -> Self {
        self.builder = self.builder.assistant(content);
        self
    }

    pub fn message(mut self, message: Message) -> Self {
        self.builder = self.builder.message(message);
        self
    }

    pub fn messages(mut self, messages: Vec<Message>) -> Self {
        self.builder = self.builder.messages(messages);
        self
    }

    pub fn temperature(mut self, temp: f64) -> Self {
        self.builder = self.builder.temperature(temp);
        self
    }

    pub fn top_p(mut self, top_p: f64) -> Self {
        self.builder = self.builder.top_p(top_p);
        self
    }

    pub fn max_tokens(mut self, max: u32) -> Self {
        self.builder = self.builder.max_tokens(max);
        self
    }

    pub fn tools(mut self, tools: Vec<crate::models::chat::Tool>) -> Self {
        self.builder = self.builder.tools(tools);
        self
    }

    pub fn tool_choice(mut self, choice: serde_json::Value) -> Self {
        self.builder = self.builder.tool_choice(choice);
        self
    }

    pub fn stop(mut self, stop: Vec<String>) -> Self {
        self.builder = self.builder.stop(stop);
        self
    }

    pub fn presence_penalty(mut self, penalty: f64) -> Self {
        self.builder = self.builder.presence_penalty(penalty);
        self
    }

    pub fn frequency_penalty(mut self, penalty: f64) -> Self {
        self.builder = self.builder.frequency_penalty(penalty);
        self
    }

    /// Send the chat request and return the response.
    pub async fn send(self) -> Result<ChatResponse, AzureError> {
        self.client.chat_complete(&self.builder.build()).await
    }

    /// Send the chat request and return a stream of chunks.
    pub async fn stream(self) -> Result<ChatStream, AzureError> {
        self.client.chat_stream(&self.builder.build()).await
    }
}
