use crate::error::AzureError;
use crate::models::chat::ChatStreamChunk;
use bytes::Bytes;
use futures::Stream;
use std::pin::Pin;
use std::task::{Context, Poll};

/// A stream of chat completion chunks from the SSE endpoint.
pub struct ChatStream {
    inner: Pin<Box<dyn Stream<Item = Result<Bytes, reqwest::Error>> + Send>>,
    buffer: String,
}

impl ChatStream {
    pub(crate) fn new(
        stream: impl Stream<Item = Result<Bytes, reqwest::Error>> + Send + 'static,
    ) -> Self {
        Self {
            inner: Box::pin(stream),
            buffer: String::new(),
        }
    }

    /// Collect all streamed content into a single string.
    pub async fn collect_content(mut self) -> Result<String, AzureError> {
        use futures::StreamExt;
        let mut full_content = String::new();
        while let Some(chunk) = self.next().await {
            let chunk = chunk?;
            for choice in &chunk.choices {
                if let Some(ref content) = choice.delta.content {
                    full_content.push_str(content);
                }
            }
        }
        Ok(full_content)
    }
}

impl Stream for ChatStream {
    type Item = Result<ChatStreamChunk, AzureError>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        loop {
            // Try to parse a complete SSE event from the buffer
            if let Some(chunk) = self.try_parse_chunk()? {
                return Poll::Ready(Some(Ok(chunk)));
            }

            // Check if we got a [DONE] signal
            if self.buffer.contains("data: [DONE]") {
                return Poll::Ready(None);
            }

            // Poll for more data
            match self.inner.as_mut().poll_next(cx) {
                Poll::Ready(Some(Ok(bytes))) => {
                    let text = String::from_utf8_lossy(&bytes);
                    self.buffer.push_str(&text);
                }
                Poll::Ready(Some(Err(e))) => {
                    return Poll::Ready(Some(Err(AzureError::Http(e))));
                }
                Poll::Ready(None) => {
                    // Stream ended; try to parse remaining buffer
                    if self.buffer.trim().is_empty() || self.buffer.contains("data: [DONE]") {
                        return Poll::Ready(None);
                    }
                    if let Some(chunk) = self.try_parse_chunk()? {
                        return Poll::Ready(Some(Ok(chunk)));
                    }
                    return Poll::Ready(None);
                }
                Poll::Pending => return Poll::Pending,
            }
        }
    }
}

impl ChatStream {
    fn try_parse_chunk(&mut self) -> Result<Option<ChatStreamChunk>, AzureError> {
        loop {
            // Find a complete "data: ..." line
            let Some(newline_pos) = self.buffer.find('\n') else {
                return Ok(None);
            };

            let line = self.buffer[..newline_pos].trim().to_string();
            self.buffer = self.buffer[newline_pos + 1..].to_string();

            // Skip empty lines
            if line.is_empty() {
                continue;
            }

            // Check for [DONE]
            if line == "data: [DONE]" {
                // Put it back so the main loop sees it
                self.buffer = format!("data: [DONE]\n{}", self.buffer);
                return Ok(None);
            }

            // Parse "data: {...}"
            if let Some(json_str) = line.strip_prefix("data: ") {
                let json_str = json_str.trim();
                if json_str.is_empty() {
                    continue;
                }
                let chunk: ChatStreamChunk = serde_json::from_str(json_str)
                    .map_err(|e| AzureError::Stream(format!("Failed to parse SSE chunk: {}", e)))?;
                return Ok(Some(chunk));
            }

            // Skip non-data lines (e.g., "event:" lines, comments)
        }
    }
}
