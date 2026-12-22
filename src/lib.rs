//! Official Rust client for **[Veselo AI](https://veselo.ai)** — a unified OpenAI- and
//! Anthropic-compatible AI API gateway (205 text, image, video, TTS, STT, music, embedding,
//! and rerank models), OAuth 2.1 remote MCP server (`https://veselo.ai/mcp`), web AI Studio,
//! and 83 free online tools under one pay-as-you-go balance.
//!
//! # Quick Start
//!
//! ```no_run
//! use veselo_ai::VeseloClient;
//!
//! let client = VeseloClient::new(None);
//! let models = client.list_models(Some("text")).expect("fetch live models");
//! println!("Available text models: {}", models.len());
//! ```

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fmt;

/// Default OpenAI-compatible API base URL for Veselo AI.
pub const DEFAULT_BASE_URL: &str = "https://veselo.ai/v1";

/// Remote Streamable HTTP MCP server endpoint (OAuth 2.1 + API key).
pub const DEFAULT_MCP_URL: &str = "https://veselo.ai/mcp";

/// Error returned by [`VeseloClient`] operations.
#[derive(Debug)]
pub enum VeseloError {
    /// An API key was required for this endpoint but not configured.
    MissingApiKey(&'static str),
    /// Network or HTTP status error.
    Http(String),
    /// Failed to decode JSON response.
    Decode(String),
}

impl fmt::Display for VeseloError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VeseloError::MissingApiKey(op) => write!(f, "veselo-ai: API key is required for {op}"),
            VeseloError::Http(msg) => write!(f, "veselo-ai HTTP error: {msg}"),
            VeseloError::Decode(msg) => write!(f, "veselo-ai decode error: {msg}"),
        }
    }
}

impl std::error::Error for VeseloError {}

/// Public model metadata returned by `GET /v1/models`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    #[serde(rename = "type", default)]
    pub model_type: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub context_length: Option<u64>,
    #[serde(default)]
    pub pricing_rub: Option<Value>,
}

#[derive(Debug, Deserialize)]
struct ModelsEnvelope {
    #[serde(default)]
    data: Vec<Model>,
}

/// Account balance returned by `GET /v1/balance`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Balance {
    #[serde(default)]
    pub balance_rub: Option<f64>,
    #[serde(default)]
    pub currency: Option<String>,
}

/// Single chat message for `POST /v1/chat/completions`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

/// OpenAI-compatible chat completion request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
}

/// Lightweight synchronous client for the Veselo AI API (`https://veselo.ai/v1`)
/// and remote MCP server (`https://veselo.ai/mcp`).
#[derive(Debug, Clone)]
pub struct VeseloClient {
    api_key: Option<String>,
    base_url: String,
}

impl VeseloClient {
    /// Create a new client. Pass `None` for public endpoints like [`Self::list_models`].
    pub fn new(api_key: Option<String>) -> Self {
        Self {
            api_key: api_key.map(|k| k.trim().to_string()).filter(|k| !k.is_empty()),
            base_url: DEFAULT_BASE_URL.to_string(),
        }
    }

    /// Override the API base URL (defaults to [`DEFAULT_BASE_URL`]).
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        let trimmed = base_url.into().trim().trim_end_matches('/').to_string();
        if !trimmed.is_empty() {
            self.base_url = trimmed;
        }
        self
    }

    /// Fetch the live Veselo model catalog with RUB pricing. Works without an API key.
    pub fn list_models(&self, model_type: Option<&str>) -> Result<Vec<Model>, VeseloError> {
        let url = format!("{}/models", self.base_url);
        let resp = ureq::get(&url)
            .set("Accept", "application/json")
            .call()
            .map_err(|e| VeseloError::Http(e.to_string()))?;
        let env: ModelsEnvelope = resp
            .into_json()
            .map_err(|e| VeseloError::Decode(e.to_string()))?;
        match model_type {
            Some(kind) if !kind.is_empty() => Ok(env
                .data
                .into_iter()
                .filter(|m| m.model_type.as_deref() == Some(kind))
                .collect()),
            _ => Ok(env.data),
        }
    }

    /// Fetch current account balance in RUB (`GET /v1/balance`). Requires an API key.
    pub fn get_balance(&self) -> Result<Balance, VeseloError> {
        let key = self
            .api_key
            .as_deref()
            .ok_or(VeseloError::MissingApiKey("get_balance"))?;
        let url = format!("{}/balance", self.base_url);
        let resp = ureq::get(&url)
            .set("Accept", "application/json")
            .set("Authorization", &format!("Bearer {key}"))
            .call()
            .map_err(|e| VeseloError::Http(e.to_string()))?;
        resp.into_json()
            .map_err(|e| VeseloError::Decode(e.to_string()))
    }

    /// Execute an OpenAI-compatible chat completion (`POST /v1/chat/completions`).
    pub fn chat(&self, request: &ChatRequest) -> Result<Value, VeseloError> {
        let key = self
            .api_key
            .as_deref()
            .ok_or(VeseloError::MissingApiKey("chat"))?;
        let url = format!("{}/chat/completions", self.base_url);
        let resp = ureq::post(&url)
            .set("Accept", "application/json")
            .set("Authorization", &format!("Bearer {key}"))
            .send_json(request)
            .map_err(|e| VeseloError::Http(e.to_string()))?;
        resp.into_json()
            .map_err(|e| VeseloError::Decode(e.to_string()))
    }

    /// Build a ready-to-paste MCP server configuration JSON for Claude Code, Cursor, Cline, or VS Code.
    pub fn mcp_config(&self, use_api_key: bool) -> Value {
        if use_api_key {
            let token = self.api_key.as_deref().unwrap_or("sk-vsl-YOUR_API_KEY");
            json!({
                "mcpServers": {
                    "veselo": {
                        "type": "streamableHttp",
                        "url": DEFAULT_MCP_URL,
                        "headers": {
                            "Authorization": format!("Bearer {token}")
                        }
                    }
                }
            })
        } else {
            json!({
                "mcpServers": {
                    "veselo": {
                        "url": DEFAULT_MCP_URL
                    }
                }
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_oauth_and_key_mcp_configs() {
        let client = VeseloClient::new(Some("sk-vsl-demo".to_string()));
        let oauth = client.mcp_config(false);
        assert_eq!(oauth["mcpServers"]["veselo"]["url"], DEFAULT_MCP_URL);

        let keyed = client.mcp_config(true);
        assert_eq!(
            keyed["mcpServers"]["veselo"]["headers"]["Authorization"],
            "Bearer sk-vsl-demo"
        );
    }

    #[test]
    fn balance_requires_api_key() {
        let client = VeseloClient::new(None);
        assert!(matches!(
            client.get_balance(),
            Err(VeseloError::MissingApiKey("get_balance"))
        ));
    }
}
