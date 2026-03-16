//! Quick Start Example
//!
//! Run this example with: cargo run --example quick_start

use claude_agent_sdk::{query, ClaudeAgentOptions};
use tokio_stream::StreamExt;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::fmt::init();

    // Create options
    let options = ClaudeAgentOptions::new()
        .with_system_prompt("You are a helpful assistant")
        .with_max_turns(1);

    // Create query stream
    let mut stream = query("What is 2 + 2?", Some(options)).await?;

    // Print responses
    while let Some(message_result) = stream.next().await {
        match message_result {
            Ok(message) => {
                println!("Received message: {:?}", message.message_type);
            }
            Err(e) => {
                eprintln!("Error: {:?}", e);
            }
        }
    }

    Ok(())
}
