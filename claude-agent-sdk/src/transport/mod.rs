//! Transport layer for Claude Agent SDK
//!
//! This module provides the abstraction for communicating with Claude Code CLI.

pub mod subprocess;

pub use subprocess::SubprocessTransport;

use crate::error::Result;
use crate::types::{ControlRequest, ControlResponse, Message};
use async_trait::async_trait;
use futures_core::Stream;
use std::pin::Pin;
use tokio::sync::mpsc;

/// Transport trait for communicating with Claude Code CLI
#[async_trait]
pub trait Transport: Send + Sync {
    /// Connect to Claude Code CLI
    async fn connect(&mut self) -> Result<()>;

    /// Disconnect from Claude Code CLI
    async fn disconnect(&mut self) -> Result<()>;

    /// Write a message to Claude Code CLI
    async fn write(&mut self, data: &str) -> Result<()>;

    /// Read messages from Claude Code CLI
    fn receive(&mut self) -> Pin<Box<dyn Stream<Item = Result<Message>> + Send + 'static>>;

    /// Send a control request and wait for response
    async fn send_control_request(&mut self, request: ControlRequest) -> Result<ControlResponse>;
}

/// Message stream type alias
pub type MessageStream = Pin<Box<dyn Stream<Item = Result<Message>> + Send + 'static>>;

/// Helper to create a message stream from a receiver
pub fn create_message_stream(
    rx: mpsc::Receiver<Result<Message>>,
) -> Pin<Box<dyn Stream<Item = Result<Message>> + Send + 'static>> {
    Box::pin(tokio_stream::wrappers::ReceiverStream::new(rx))
}
