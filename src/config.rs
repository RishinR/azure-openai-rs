use std::env;

/// Configuration for connecting to Azure OpenAI Service.
#[derive(Debug, Clone)]
pub struct AzureConfig {
    pub endpoint: String,
    pub api_key: String,
    pub api_version: String,
    pub deployment: String,
}

impl AzureConfig {
    /// Create a new `AzureConfig` with explicit values.
    pub fn new(
        endpoint: impl Into<String>,
        api_key: impl Into<String>,
        api_version: impl Into<String>,
        deployment: impl Into<String>,
    ) -> Self {
        Self {
            endpoint: endpoint.into(),
            api_key: api_key.into(),
            api_version: api_version.into(),
            deployment: deployment.into(),
        }
    }

    /// Create an `AzureConfig` from environment variables:
    /// - `AZURE_OPENAI_ENDPOINT`
    /// - `AZURE_OPENAI_API_KEY`
    /// - `AZURE_OPENAI_API_VERSION` (defaults to `"2024-02-15-preview"`)
    /// - `AZURE_OPENAI_DEPLOYMENT`
    pub fn from_env() -> Result<Self, crate::error::AzureError> {
        let endpoint = env::var("AZURE_OPENAI_ENDPOINT").map_err(|_| {
            crate::error::AzureError::Config("AZURE_OPENAI_ENDPOINT not set".into())
        })?;
        let api_key = env::var("AZURE_OPENAI_API_KEY")
            .map_err(|_| crate::error::AzureError::Config("AZURE_OPENAI_API_KEY not set".into()))?;
        let api_version =
            env::var("AZURE_OPENAI_API_VERSION").unwrap_or_else(|_| "2024-02-15-preview".into());
        let deployment = env::var("AZURE_OPENAI_DEPLOYMENT").map_err(|_| {
            crate::error::AzureError::Config("AZURE_OPENAI_DEPLOYMENT not set".into())
        })?;

        Ok(Self {
            endpoint,
            api_key,
            api_version,
            deployment,
        })
    }

    /// Load a `.env` file (if present) and then read from environment variables.
    ///
    /// Looks for `.env` in the current directory and parent directories.
    /// If no `.env` file is found, falls back to existing environment variables.
    pub fn from_dotenv() -> Result<Self, crate::error::AzureError> {
        // Silently ignore if .env doesn't exist — env vars may already be set
        let _ = dotenvy::dotenv();
        Self::from_env()
    }

    /// Build the base URL for a given Azure OpenAI endpoint path.
    pub(crate) fn url(&self, path: &str) -> String {
        format!(
            "{}/openai/deployments/{}/{}?api-version={}",
            self.endpoint.trim_end_matches('/'),
            self.deployment,
            path,
            self.api_version,
        )
    }
}
