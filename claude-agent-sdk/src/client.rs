//! Claude SDK Client for bidirectional, interactive conversations

use crate::error::{Result, CLIConnectionError};
use crate::transport::{SubprocessTransport, Transport};
use crate::types::{ClaudeAgentOptions, ControlRequest, Message, McpStatusResponse};
use std::pin::Pin;
use tokio_stream::Stream;

/// Client for bidirectional, interactive conversations with Claude Code
pub struct ClaudeSDKClient {
    options: ClaudeAgentOptions,
    transport: Option<Box<dyn Transport>>,
    is_connected: bool,
}

impl ClaudeSDKClient {
    /// Create a new client with options
    pub fn new(options: Option<ClaudeAgentOptions>) -> Self {
        Self {
            options: options.unwrap_or_default(),
            transport: None,
            is_connected: false,
        }
    }

    /// Connect to Claude with an optional initial prompt
    pub async fn connect(&mut self, prompt: Option<String>) -> Result<()> {
        if self.is_connected {
            return Ok(());
        }

        let transport = SubprocessTransport::new(
            prompt.unwrap_or_default(),
            self.options.clone(),
        );

        let mut transport = transport;
        transport.connect().await?;

        self.transport = Some(Box::new(transport));
        self.is_connected = true;

        Ok(())
    }

    /// Receive messages from Claude
    pub fn receive_messages(
        &mut self,
    ) -> Result<Pin<Box<dyn Stream<Item = Result<Message>> + Send + '_>>> {
        if !self.is_connected {
            return Err(CLIConnectionError("Not connected. Call connect() first.".into()).into());
        }

        if let Some(transport) = &mut self.transport {
            Ok(transport.receive())
        } else {
            Err(CLIConnectionError("No transport available.".into()).into())
        }
    }

    /// Send a query to Claude
    pub async fn query(&mut self, prompt: impl Into<String>) -> Result<()> {
        if !self.is_connected {
            return Err(CLIConnectionError("Not connected. Call connect() first.".into()).into());
        }

        let message = serde_json::json!({
            "type": "user",
            "message": {
                "role": "user",
                "content": prompt.into()
            },
            "parentToolUseId": null,
            "sessionId": "default"
        });

        let json = serde_json::to_string(&message)
            .map_err(|e| crate::error::CLIJSONDecodeError(e.to_string()))?;

        if let Some(transport) = &mut self.transport {
            transport.write(&json).await?;
        }

        Ok(())
    }

    /// Send interrupt signal
    pub async fn interrupt(&mut self) -> Result<()> {
        if !self.is_connected {
            return Err(CLIConnectionError("Not connected. Call connect() first.".into()).into());
        }

        let request = ControlRequest {
            request_type: "control_request".to_string(),
            request_id: "interrupt".to_string(),
            request: crate::types::ControlRequestBody::Interrupt,
        };

        if let Some(transport) = &mut self.transport {
            transport.send_control_request(request).await?;
        }

        Ok(())
    }

    /// Set permission mode during conversation
    pub async fn set_permission_mode(&mut self, mode: &str) -> Result<()> {
        if !self.is_connected {
            return Err(CLIConnectionError("Not connected. Call connect() first.".into()).into());
        }

        let request = ControlRequest {
            request_type: "control_request".to_string(),
            request_id: "set_permission_mode".to_string(),
            request: crate::types::ControlRequestBody::SetPermissionMode(
                crate::types::SetPermissionModeRequest {
                    mode: mode.to_string(),
                },
            ),
        };

        if let Some(transport) = &mut self.transport {
            transport.send_control_request(request).await?;
        }

        Ok(())
    }

    /// Get MCP server status
    pub async fn get_mcp_status(&self) -> Result<McpStatusResponse> {
        // For now, return empty response
        Ok(McpStatusResponse {
            mcp_servers: Some(vec![]),
        })
    }

    /// Disconnect from Claude
    pub async fn disconnect(&mut self) -> Result<()> {
        if let Some(mut transport) = self.transport.take() {
            transport.disconnect().await?;
        }
        self.is_connected = false;
        Ok(())
    }
}

impl Default for ClaudeSDKClient {
    fn default() -> Self {
        Self::new(None)
    }
}
