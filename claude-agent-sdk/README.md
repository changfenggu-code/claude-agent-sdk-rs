# Claude Agent SDK for Rust

Rust SDK for Claude Agent. Provides async-first API for interacting with Claude Code.

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
claude-agent-sdk = "0.1"
```

## Prerequisites

- Claude Code CLI installed: `npm install -g @anthropic-ai/claude-code`
- Or provide a custom path via `ClaudeAgentOptions::cli_path`

## Quick Start

```rust
use claude_agent_sdk::{query, ClaudeAgentOptions};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let options = ClaudeAgentOptions::new()
        .with_system_prompt("You are a helpful assistant")
        .with_max_turns(1);

    let mut stream = query("What is 2 + 2?", Some(options)).await?;

    while let Some(message_result) = stream.next().await {
        match message_result {
            Ok(message) => {
                println!("{:?}", message);
            }
            Err(e) => {
                eprintln!("Error: {:?}", e);
            }
        }
    }

    Ok(())
}
```

## Using ClaudeSDKClient

For bidirectional, interactive conversations:

```rust
use claude_agent_sdk::{ClaudeSDKClient, ClaudeAgentOptions};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let options = ClaudeAgentOptions::new()
        .with_system_prompt("You are a helpful coding assistant")
        .with_max_turns(3);

    let mut client = ClaudeSDKClient::new(Some(options));

    // Connect (with optional initial prompt)
    client.connect(None).await?;

    // Send a query
    client.query("Hello! Can you help me?").await?;

    // Receive messages
    let mut messages = client.receive_messages()?;
    while let Some(message_result) = messages.next().await {
        match message_result {
            Ok(message) => {
                println!("Message: {:?}", message.message_type);
            }
            Err(e) => {
                eprintln!("Error: {:?}", e);
                break;
            }
        }
    }

    // Disconnect
    client.disconnect().await?;

    Ok(())
}
```

## Configuration Options

`ClaudeAgentOptions` provides various configuration options:

```rust
let options = ClaudeAgentOptions::new()
    .with_system_prompt("You are an expert developer")
    .with_allowed_tools(vec!["Read".to_string(), "Write".to_string()])
    .with_permission_mode(PermissionMode::AcceptEdits)
    .with_cwd("/path/to/project")
    .with_max_turns(10)
    .with_mcp_server("my-server", serde_json::json!({
        "type": "stdio",
        "command": "npx",
        "args": ["-y", "@modelcontextprotocol/server-filesystem", "/path/to/dir"]
    }));
```

## Error Handling

```rust
use claude_agent_sdk::{
    ClaudeSDKError, CLINotFoundError, CLIConnectionError, ProcessError
};

match result {
    Err(CLINotFoundError) => {
        println!("Please install Claude Code: npm install -g @anthropic-ai/claude-code");
    }
    Err(CLIConnectionError(msg)) => {
        eprintln!("Connection failed: {}", msg);
    }
    Err(ProcessError { message, exit_code }) => {
        eprintln!("Process error (exit {:?}): {}", exit_code, message);
    }
    Err(ClaudeSDKError::CLIJSONDecode(msg)) => {
        eprintln!("Failed to parse response: {}", msg);
    }
    _ => {}
}
```

## API Reference

### Functions

- `query(prompt, options)` - One-shot query to Claude, returns a stream of messages
- `query_with_transport(prompt, options, transport)` - Query with custom transport

### Types

- `ClaudeAgentOptions` - Configuration options for Claude SDK
- `ClaudeSDKClient` - Interactive client for bidirectional conversations
- `Message` - Base message type
- `AssistantMessage`, `UserMessage`, `SystemMessage`, `ResultMessage` - Message variants
- `TextBlock`, `ToolUseBlock`, `ToolResultBlock`, `ThinkingBlock` - Content blocks
- `PermissionMode` - Tool permission modes (Default, AcceptEdits, Plan, BypassPermissions)

### Client Methods

- `connect(prompt)` - Connect to Claude
- `disconnect()` - Disconnect from Claude
- `query(prompt)` - Send a query
- `receive_messages()` - Receive messages as a stream
- `interrupt()` - Send interrupt signal
- `set_permission_mode(mode)` - Change permission mode
- `get_mcp_status()` - Get MCP server status

## Development

```bash
# Build
cargo build

# Run tests
cargo test

# Run examples
cargo run --example quick_start
cargo run --example streaming_client
```

## License

MIT License - See LICENSE file for details.
