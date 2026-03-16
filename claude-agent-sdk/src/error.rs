//! Error types for Claude Agent SDK

use thiserror::Error;

pub type Result<T> = std::result::Result<T, ClaudeSDKError>;

/// Base error type for Claude SDK
#[derive(Error, Debug)]
pub enum ClaudeSDKError {
    #[error("CLI not found: {0}")]
    CLINotFound(String),

    #[error("Connection error: {0}")]
    CLIConnection(String),

    #[error("Process error: {message}")]
    ProcessError {
        message: String,
        exit_code: Option<i32>,
    },

    #[error("JSON decode error: {0}")]
    CLIJSONDecode(String),

    #[error("Transport error: {0}")]
    Transport(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

/// Error when Claude Code CLI is not found
#[derive(Error, Debug)]
#[error("Claude Code not found. Install with: npm install -g @anthropic-ai/claude-code")]
pub struct CLINotFoundError;

impl From<CLINotFoundError> for ClaudeSDKError {
    fn from(_: CLINotFoundError) -> Self {
        ClaudeSDKError::CLINotFound(
            "Claude Code not found. Install with: npm install -g @anthropic-ai/claude-code".into(),
        )
    }
}

/// Error when connection to CLI fails
#[derive(Error, Debug)]
#[error("Failed to connect to Claude Code: {0}")]
pub struct CLIConnectionError(pub String);

impl From<CLIConnectionError> for ClaudeSDKError {
    fn from(e: CLIConnectionError) -> Self {
        ClaudeSDKError::CLIConnection(e.0)
    }
}

/// Error when CLI process fails
#[derive(Error, Debug)]
#[error("Process failed with exit code {exit_code:?}: {message}")]
pub struct ProcessError {
    pub message: String,
    pub exit_code: Option<i32>,
}

impl From<ProcessError> for ClaudeSDKError {
    fn from(e: ProcessError) -> Self {
        ClaudeSDKError::ProcessError {
            message: e.message,
            exit_code: e.exit_code,
        }
    }
}

/// Error when CLI response cannot be parsed
#[derive(Error, Debug)]
#[error("Failed to parse CLI response: {0}")]
pub struct CLIJSONDecodeError(pub String);

impl From<CLIJSONDecodeError> for ClaudeSDKError {
    fn from(e: CLIJSONDecodeError) -> Self {
        ClaudeSDKError::CLIJSONDecode(e.0)
    }
}
