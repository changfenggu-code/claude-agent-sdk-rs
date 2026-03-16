//! Claude Agent SDK for Rust
//!
//! A Rust SDK for interacting with Claude Code.
//!
//! # Quick Start
//!
//! ```ignore
//! use claude_agent_sdk::{query, ClaudeAgentOptions, Message};
//!
//! #[tokio::main]
//! async fn main() -> anyhow::Result<()> {
//!     let mut stream = query("What is 2 + 2?").await?;
//!     while let Some(message) = stream.next().await {
//!         println!("{:?}", message);
//!     }
//!     Ok(())
//! }
//! ```

pub mod client;
pub mod error;
pub mod query;
pub mod transport;
pub mod types;

pub use client::ClaudeSDKClient;
pub use error::{ClaudeSDKError, CLIConnectionError, CLINotFoundError, ProcessError};
pub use query::query;
pub use types::*;
