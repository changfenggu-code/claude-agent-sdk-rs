//! Subprocess transport implementation using Claude Code CLI

use crate::error::{ClaudeSDKError, Result, CLIJSONDecodeError};
use crate::types::{
    ClaudeAgentOptions, ControlRequest, ControlResponse, ControlResponseBody, Message,
};
use async_trait::async_trait;
use futures_core::Stream;
use std::collections::HashMap;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::{mpsc, Mutex};
use tracing::info;

const DEFAULT_MAX_BUFFER_SIZE: usize = 1024 * 1024; // 1MB

/// Subprocess transport using Claude Code CLI
pub struct SubprocessTransport {
    prompt: String,
    options: ClaudeAgentOptions,
    child: Option<Child>,
    writer: Option<mpsc::Sender<String>>,
    is_connected: bool,
    max_buffer_size: usize,
    request_id_counter: u64,
    _pending_requests: Arc<Mutex<HashMap<String, mpsc::Sender<Result<ControlResponse>>>>>,
}

impl SubprocessTransport {
    pub fn new(prompt: impl Into<String>, options: ClaudeAgentOptions) -> Self {
        Self {
            prompt: prompt.into(),
            options,
            child: None,
            writer: None,
            is_connected: false,
            max_buffer_size: DEFAULT_MAX_BUFFER_SIZE,
            request_id_counter: 0,
            _pending_requests: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Find Claude Code CLI binary
    fn find_cli(&self) -> Result<PathBuf> {
        // Check custom path if provided
        if let Some(cli_path) = &self.options.cli_path {
            let path = PathBuf::from(cli_path);
            if path.exists() {
                return Ok(path);
            }
        }

        // Check environment PATH
        if let Ok(path) = which::which("claude") {
            return Ok(path);
        }

        // Check common locations
        let locations = [
            dirs::home_dir()
                .map(|h| h.join(".npm-global/bin/claude"))
                .filter(|p| p.exists()),
            dirs::home_dir()
                .map(|h| h.join(".local/bin/claude"))
                .filter(|p| p.exists()),
            dirs::home_dir()
                .map(|h| h.join(".claude/local/claude"))
                .filter(|p| p.exists()),
            Some(PathBuf::from("/usr/local/bin/claude")).filter(|p| p.exists()),
        ];

        for location in locations.into_iter().flatten() {
            return Ok(location);
        }

        Err(ClaudeSDKError::CLINotFound(
            "Claude Code not found. Install with: npm install -g @anthropic-ai/claude-code".into(),
        ))
    }

    /// Build command-line arguments
    fn build_args(&self) -> Vec<String> {
        let mut args = vec!["--print".to_string()];

        // Add working directory
        if let Some(cwd) = &self.options.cwd {
            args.push("--cwd".to_string());
            args.push(cwd.clone());
        }

        // Add model
        if let Some(model) = &self.options.model {
            args.push("--model".to_string());
            args.push(model.clone());
        }

        // Add extra args
        for (key, value) in &self.options.extra_args {
            if let Some(v) = value {
                args.push(format!("--{}", key));
                args.push(v.clone());
            } else {
                args.push(format!("--{}", key));
            }
        }

        args
    }

    /// Send initialize request
    async fn send_initialize(&mut self) -> Result<()> {
        let request_id = self.next_request_id();

        let request = ControlRequest {
            request_type: "control_request".to_string(),
            request_id: request_id.clone(),
            request: crate::types::ControlRequestBody::Initialize(
                crate::types::InitializeRequest {
                    hooks: None,
                    agents: self.options.agents.as_ref().map(|agents| {
                        serde_json::to_value(agents).unwrap_or(serde_json::Value::Null)
                    }),
                },
            ),
        };

        let json = serde_json::to_string(&request)
            .map_err(|e| CLIJSONDecodeError(e.to_string()))?;
        self.write_raw(&json).await?;

        // Wait for response
        self.wait_for_response(&request_id).await?;

        Ok(())
    }

    async fn wait_for_response(&mut self, _request_id: &str) -> Result<ControlResponse> {
        // In a real implementation, this would wait for the specific response
        // For now, we'll just return a placeholder
        Ok(ControlResponse {
            response_type: "control_response".to_string(),
            response: ControlResponseBody::Success {
                request_id: _request_id.to_string(),
                response: None,
            },
        })
    }

    fn next_request_id(&mut self) -> String {
        self.request_id_counter += 1;
        format!("req_{}", self.request_id_counter)
    }

    async fn write_raw(&mut self, data: &str) -> Result<()> {
        if let Some(ref mut writer) = self.writer {
            writer.send(data.to_string()).await.map_err(|e| {
                ClaudeSDKError::Transport(format!("Failed to write to CLI: {}", e))
            })?;
        }
        Ok(())
    }
}

#[async_trait]
impl super::Transport for SubprocessTransport {
    async fn connect(&mut self) -> Result<()> {
        if self.is_connected {
            return Ok(());
        }

        let cli_path = self.find_cli()?;
        info!("Using Claude Code CLI at: {:?}", cli_path);

        let args = self.build_args();

        // Create stdin/stdout pipes
        let mut child = Command::new(&cli_path)
            .args(&args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(|e| {
                ClaudeSDKError::Transport(format!("Failed to spawn Claude Code: {}", e))
            })?;

        // Get stdin
        let stdin = child.stdin.take().ok_or_else(|| {
            ClaudeSDKError::Transport("Failed to get stdin".to_string())
        })?;

        // Create writer channel
        let (tx, _rx) = mpsc::channel::<String>(100);
        self.writer = Some(tx);

        // Spawn task to write to stdin
        let mut stdin = stdin;
        tokio::spawn(async move {
            let mut rx = _rx;
            while let Some(msg) = rx.recv().await {
                let _ = stdin.write_all(msg.as_bytes()).await;
                let _ = stdin.write_all(b"\n").await;
                let _ = stdin.flush().await;
            }
        });

        // Get stdout
        let stdout = child.stdout.take().ok_or_else(|| {
            ClaudeSDKError::Transport("Failed to get stdout".to_string())
        })?;

        // Create reader channel
        let (tx, _rx) = mpsc::channel::<String>(100);

        // Spawn task to read from stdout
        let reader_tx = tx;
        let max_buffer_size = self.max_buffer_size;
        tokio::spawn(async move {
            let reader = BufReader::new(stdout);
            let mut lines = reader.lines();
            let mut buffer = String::new();

            while let Ok(Some(line)) = lines.next_line().await {
                // Check buffer size
                if buffer.len() + line.len() > max_buffer_size {
                    tracing::error!("Buffer overflow, clearing buffer");
                    buffer.clear();
                    continue;
                }

                buffer.push_str(&line);

                // Try to parse as JSON
                if serde_json::from_str::<serde_json::Value>(&buffer).is_ok() {
                    if reader_tx.send(buffer.clone()).await.is_err() {
                        break;
                    }
                    buffer.clear();
                }
            }
        });

        // Store the receiver for later use
        // For simplicity, we'll handle this differently - use a shared receiver
        // This is a simplified version - a full implementation would be more complex
        self.child = Some(child);
        self.is_connected = true;

        // Send initialize request
        self.send_initialize().await?;

        Ok(())
    }

    async fn disconnect(&mut self) -> Result<()> {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill().await;
        }
        self.is_connected = false;
        Ok(())
    }

    async fn write(&mut self, data: &str) -> Result<()> {
        self.write_raw(data).await
    }

    fn receive(&mut self) -> Pin<Box<dyn Stream<Item = Result<Message>> + Send + 'static>> {
        // Create a channel for the stream
        // This is a placeholder - in a full implementation, we'd need
        // to properly bridge the subprocess stdout to this stream
        let (_tx, rx) = mpsc::channel::<Result<Message>>(100);

        Box::pin(tokio_stream::wrappers::ReceiverStream::new(rx))
    }

    async fn send_control_request(
        &mut self,
        request: ControlRequest,
    ) -> Result<ControlResponse> {
        let request_id = request.request_id.clone();

        let json = serde_json::to_string(&request)
            .map_err(|e| CLIJSONDecodeError(e.to_string()))?;

        // For now, just write and return a placeholder
        // In a full implementation, we'd wait for the specific response
        self.write_raw(&json).await?;

        // Return a response matching the request_id
        Ok(ControlResponse {
            response_type: "control_response".to_string(),
            response: ControlResponseBody::Success {
                request_id,
                response: None,
            },
        })
    }
}
