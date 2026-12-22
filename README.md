# `veselo-ai` — Official Rust Client for Veselo AI

[![Website](https://img.shields.io/badge/website-veselo.ai-111111)](https://veselo.ai)
[![MCP](https://img.shields.io/badge/MCP-ai.veselo%2Fmcp-2563eb)](https://veselo.ai/docs/mcp)
[![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

Official Rust client for **[Veselo AI (veselo.ai)](https://veselo.ai)** — a unified OpenAI- & Anthropic-compatible AI API gateway (205 text, image, video, TTS, STT, music, embedding, and rerank models), OAuth 2.1 remote MCP server (`https://veselo.ai/mcp`), web AI Studio, and 83 free online tools under one pay-as-you-go balance.

## Installation

```bash
cargo add veselo-ai
```

## Quick Start

```rust
use veselo_ai::{ChatMessage, ChatRequest, VeseloClient};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Browse the live 205-model catalog (no API key required)
    let public = VeseloClient::new(None);
    let text_models = public.list_models(Some("text"))?;
    println!("Available text models: {}", text_models.len());

    // Chat completion & balance check
    let api_key = std::env::var("VESELO_API_KEY").ok();
    let client = VeseloClient::new(api_key);
    let reply = client.chat(&ChatRequest {
        model: "deepseek/deepseek-v4.1-flash".into(),
        messages: vec![ChatMessage {
            role: "user".into(),
            content: "Hello from veselo-ai Rust crate!".into(),
        }],
        temperature: None,
        max_tokens: None,
    })?;
    println!("{reply}");
    Ok(())
}
```

## Links & Ecosystem

- **Platform:** [veselo.ai](https://veselo.ai)
- **Unified API & Live Pricing:** [veselo.ai/api](https://veselo.ai/api)
- **Developer Docs:** [veselo.ai/docs](https://veselo.ai/docs)
- **Remote MCP Server (`ai.veselo/mcp`):** [veselo.ai/docs/mcp](https://veselo.ai/docs/mcp) · [Glama](https://glama.ai/mcp/connectors/ai.veselo/mcp) · [MCPServers.org](https://mcpservers.org/servers/kolayder69/veselo-ai)
- **Knowledge Base & Wiki:** [github.com/KOLAYDER69/veselo-ai](https://github.com/KOLAYDER69/veselo-ai)
- **npm CLI:** [npmjs.com/package/veselo-ai](https://www.npmjs.com/package/veselo-ai)
- **JSR TypeScript Client:** [jsr.io/@veselo/client](https://jsr.io/@veselo/client)
- **Go SDK:** [pkg.go.dev/github.com/KOLAYDER69/veselo-ai/sdk/go](https://pkg.go.dev/github.com/KOLAYDER69/veselo-ai/sdk/go)
- **PHP SDK:** [github.com/KOLAYDER69/veselo-php](https://github.com/KOLAYDER69/veselo-php)
