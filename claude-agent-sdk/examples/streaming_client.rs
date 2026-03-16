//! Streaming Client Example
//!
//! Demonstrates using ClaudeSDKClient for interactive conversations.

use claude_agent_sdk::{ClaudeSDKClient, ClaudeAgentOptions};
use tokio_stream::StreamExt;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::fmt::init();

    // Create options
    let options = ClaudeAgentOptions::new()
        .with_system_prompt("You are a helpful coding assistant")
        .with_max_turns(3);

    // Create client
    let mut client = ClaudeSDKClient::new(Some(options));

    // Connect
    client.connect(None).await?;

    // Send a query
    client.query("Hello! Can you help me with a simple math question?").await?;

    // Receive messages - collect into a scope to avoid borrow conflicts
    {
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
    }

    // Disconnect
    client.disconnect().await?;

    Ok(())
}
