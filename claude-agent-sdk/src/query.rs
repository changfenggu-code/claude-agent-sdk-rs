//! Query function for one-shot interactions with Claude Code

use crate::error::Result;
use crate::transport::{SubprocessTransport, Transport};
use crate::types::{ClaudeAgentOptions, Message};
use std::pin::Pin;
use futures_core::Stream;

/// Query Claude Code for one-shot interactions
///
/// # Arguments
///
/// * `prompt` - The prompt to send to Claude
/// * `options` - Optional configuration options
///
/// # Returns
///
/// A stream of messages from the conversation
pub async fn query(
    prompt: impl Into<String>,
    options: Option<ClaudeAgentOptions>,
) -> Result<Pin<Box<dyn Stream<Item = Result<Message>> + Send + 'static>>> {
    let opts = options.unwrap_or_default();

    let mut transport = SubprocessTransport::new(prompt, opts);
    transport.connect().await?;

    let stream = transport.receive();
    Ok(Box::pin(stream))
}

/// Query with a custom transport
pub async fn query_with_transport<T: Transport + Send + Sync + 'static>(
    _prompt: impl Into<String>,
    _options: Option<ClaudeAgentOptions>,
    mut transport: T,
) -> Result<Pin<Box<dyn Stream<Item = Result<Message>> + Send + 'static>>> {
    transport.connect().await?;
    Ok(transport.receive())
}
