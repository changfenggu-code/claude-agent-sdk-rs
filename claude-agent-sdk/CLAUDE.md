# Claude Agent SDK for Rust - Development Guide

## Project Overview

This is a Rust SDK for interacting with Claude Code CLI. It provides an async-first API modeled after the Python SDK.

## Project Structure

```
claude-agent-sdk/
├── src/
│   ├── lib.rs           # Main library entry point
│   ├── client.rs        # ClaudeSDKClient implementation
│   ├── error.rs        # Error types
│   ├── query.rs        # query() function
│   ├── types.rs        # Type definitions
│   └── transport/
│       ├── mod.rs      # Transport trait
│       └── subprocess.rs # Subprocess CLI transport
├── examples/
│   ├── quick_start.rs  # Simple query example
│   └── streaming_client.rs # Interactive client example
├── Cargo.toml
├── README.md
└── CLAUDE.md
```

## Development Commands

```bash
# Build the project
cargo build

# Run tests
cargo test

# Run lints
cargo clippy

# Format code
cargo fmt

# Run examples
cargo run --example quick_start
cargo run --example streaming_client
```

## Key Design Decisions

1. **Async-first**: Uses tokio as the async runtime
2. **Uses Rust ecosystem libraries**:
   - `tokio` - Async runtime
   - `serde`/`serde_json` - Serialization
   - `async-trait` - Async trait support
   - `thiserror` - Error handling
   - `tracing` - Logging
   - `which`/`dirs` - CLI discovery
3. **Trait-based transport**: Allows custom transport implementations

## Current Status

This is an initial implementation with:
- Basic `query()` function
- `ClaudeSDKClient` for interactive sessions
- Subprocess transport connecting to Claude Code CLI
- Core type definitions matching the Python SDK
- Error handling types

## Future Enhancements

- Full MCP server support (currently placeholder)
- Hooks support (currently not implemented)
- Complete control protocol implementation
- Better message streaming
- File checkpointing support
