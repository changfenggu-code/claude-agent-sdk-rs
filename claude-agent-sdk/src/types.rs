//! Type definitions for Claude Agent SDK

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Permission mode for tool execution
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PermissionMode {
    #[default]
    Default,
    AcceptEdits,
    Plan,
    BypassPermissions,
}

/// SDK Beta features
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SdkBeta {
    Context1m20250807,
}

/// Setting source
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SettingSource {
    User,
    Project,
    Local,
}

/// Agent definition configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentDefinition {
    pub description: String,
    pub prompt: String,
    #[serde(default)]
    pub tools: Option<Vec<String>>,
    #[serde(default)]
    pub model: Option<String>,
}

/// System prompt preset configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemPromptPreset {
    #[serde(rename = "type")]
    pub preset_type: String,
    pub preset: String,
    #[serde(default)]
    pub append: Option<String>,
}

/// Tools preset configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolsPreset {
    #[serde(rename = "type")]
    pub preset_type: String,
    pub preset: String,
}

/// Thinking configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "type")]
pub enum ThinkingConfig {
    Adaptive,
    Enabled {
        #[serde(default)]
        budget_tokens: Option<u32>,
    },
    Disabled,
}

/// Sandbox network configuration
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SandboxNetworkConfig {
    #[serde(default)]
    pub allow: Option<Vec<String>>,
    #[serde(default)]
    pub deny: Option<Vec<String>>,
}

/// Sandbox settings
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SandboxSettings {
    #[serde(default)]
    pub enabled: Option<bool>,
    #[serde(default)]
    pub network: Option<SandboxNetworkConfig>,
    #[serde(default)]
    pub ignore_violations: Option<Vec<String>>,
}

// ============================================================================
// Message Types
// ============================================================================

/// Base message type
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Message {
    #[serde(rename = "type")]
    pub message_type: String,
    // Add other common fields
    #[serde(flatten)]
    pub extra: serde_json::Value,
}

/// User message
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserMessage {
    pub r#type: String,
    pub message: MessageContent,
    #[serde(default)]
    pub parent_tool_use_id: Option<String>,
    #[serde(default)]
    pub session_id: Option<String>,
}

/// Assistant message
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssistantMessage {
    pub r#type: String,
    pub message: MessageContent,
    #[serde(default)]
    pub parent_tool_use_id: Option<String>,
    #[serde(default)]
    pub session_id: Option<String>,
}

/// System message
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemMessage {
    pub r#type: String,
    pub message: MessageContent,
}

/// Message content
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MessageContent {
    pub role: String,
    #[serde(default)]
    pub content: Vec<ContentBlock>,
}

/// Content block types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "type")]
pub enum ContentBlock {
    Text(TextBlock),
    ToolUse(ToolUseBlock),
    ToolResult(ToolResultBlock),
    Thinking(ThinkingBlock),
}

/// Text content block
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TextBlock {
    pub text: String,
}

/// Tool use block (request to use a tool)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolUseBlock {
    pub id: String,
    pub name: String,
    pub input: serde_json::Value,
}

/// Tool result block (result from tool execution)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolResultBlock {
    pub tool_use_id: String,
    pub content: String,
    #[serde(default)]
    pub is_error: Option<bool>,
}

/// Thinking block (Claude's reasoning)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThinkingBlock {
    pub thinking: String,
    #[serde(default)]
    pub signature: Option<String>,
}

/// Result message (final message with usage stats)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResultMessage {
    pub r#type: String,
    #[serde(default)]
    pub total_cost_usd: Option<f64>,
    #[serde(default)]
    pub usage: Option<TaskUsage>,
}

/// Task usage statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskUsage {
    #[serde(default)]
    pub input_tokens: Option<u32>,
    #[serde(default)]
    pub output_tokens: Option<u32>,
    #[serde(default)]
    pub cache_creation_tokens: Option<u32>,
    #[serde(default)]
    pub cache_read_tokens: Option<u32>,
    #[serde(default)]
    pub thinking_tokens: Option<u32>,
}

// ============================================================================
// MCP Types
// ============================================================================

/// MCP server configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpServerConfig {
    #[serde(rename = "type")]
    pub server_type: String,
    #[serde(default)]
    pub command: Option<String>,
    #[serde(default)]
    pub args: Option<Vec<String>>,
    #[serde(default)]
    pub env: Option<HashMap<String, String>>,
    #[serde(default)]
    pub url: Option<String>,
}

/// MCP server status
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpServerStatus {
    pub name: String,
    pub status: String,
    #[serde(default)]
    pub server_info: Option<McpServerInfo>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub config: Option<serde_json::Value>,
    #[serde(default)]
    pub tools: Option<Vec<McpToolInfo>>,
}

/// MCP server info
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpServerInfo {
    pub name: String,
    #[serde(default)]
    pub version: Option<String>,
}

/// MCP tool info
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpToolInfo {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub input_schema: Option<serde_json::Value>,
    #[serde(default)]
    pub annotations: Option<serde_json::Value>,
}

/// MCP status response
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpStatusResponse {
    #[serde(default)]
    pub mcp_servers: Option<Vec<McpServerStatus>>,
}

// ============================================================================
// ClaudeAgentOptions
// ============================================================================

/// Query options for Claude SDK
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClaudeAgentOptions {
    #[serde(default)]
    pub tools: Option<serde_json::Value>,
    #[serde(default)]
    pub allowed_tools: Vec<String>,
    #[serde(default)]
    pub system_prompt: Option<serde_json::Value>,
    #[serde(default)]
    pub mcp_servers: HashMap<String, serde_json::Value>,
    #[serde(default)]
    pub permission_mode: Option<PermissionMode>,
    #[serde(default)]
    pub continue_conversation: Option<bool>,
    #[serde(default)]
    pub resume: Option<String>,
    #[serde(default)]
    pub max_turns: Option<u32>,
    #[serde(default)]
    pub max_budget_usd: Option<f64>,
    #[serde(default)]
    pub disallowed_tools: Vec<String>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub fallback_model: Option<String>,
    #[serde(default)]
    pub betas: Vec<SdkBeta>,
    #[serde(default)]
    pub permission_prompt_tool_name: Option<String>,
    #[serde(default)]
    pub cwd: Option<String>,
    #[serde(default)]
    pub cli_path: Option<String>,
    #[serde(default)]
    pub settings: Option<String>,
    #[serde(default)]
    pub add_dirs: Vec<String>,
    #[serde(default)]
    pub env: HashMap<String, String>,
    #[serde(default)]
    pub extra_args: HashMap<String, Option<String>>,
    #[serde(default)]
    pub max_buffer_size: Option<usize>,
    #[serde(default)]
    pub include_partial_messages: Option<bool>,
    #[serde(default)]
    pub fork_session: Option<bool>,
    #[serde(default)]
    pub agents: Option<HashMap<String, AgentDefinition>>,
    #[serde(default)]
    pub setting_sources: Option<Vec<SettingSource>>,
    #[serde(default)]
    pub sandbox: Option<SandboxSettings>,
    #[serde(default)]
    pub thinking: Option<ThinkingConfig>,
    #[serde(default)]
    pub effort: Option<String>,
    #[serde(default)]
    pub output_format: Option<serde_json::Value>,
    #[serde(default)]
    pub enable_file_checkpointing: Option<bool>,
    #[serde(default)]
    pub user: Option<String>,
}

impl ClaudeAgentOptions {
    pub fn new() -> Self {
        Self::default()
    }

    /// Create options with a system prompt
    pub fn with_system_prompt(mut self, prompt: impl Into<String>) -> Self {
        self.system_prompt = Some(serde_json::Value::String(prompt.into()));
        self
    }

    /// Set allowed tools (auto-approved)
    pub fn with_allowed_tools(mut self, tools: Vec<String>) -> Self {
        self.allowed_tools = tools;
        self
    }

    /// Set permission mode
    pub fn with_permission_mode(mut self, mode: PermissionMode) -> Self {
        self.permission_mode = Some(mode);
        self
    }

    /// Set working directory
    pub fn with_cwd(mut self, cwd: impl Into<String>) -> Self {
        self.cwd = Some(cwd.into());
        self
    }

    /// Set maximum turns
    pub fn with_max_turns(mut self, max_turns: u32) -> Self {
        self.max_turns = Some(max_turns);
        self
    }

    /// Add MCP server configuration
    pub fn with_mcp_server(
        mut self,
        name: impl Into<String>,
        config: impl Into<serde_json::Value>,
    ) -> Self {
        self.mcp_servers.insert(name.into(), config.into());
        self
    }
}

// ============================================================================
// Stream Events
// ============================================================================

/// Stream event types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "type")]
pub enum StreamEvent {
    Message(Message),
    Error(StreamError),
    #[serde(rename = "delta")]
    Delta(serde_json::Value),
    #[serde(rename = "ping")]
    Ping(serde_json::Value),
}

/// Stream error
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamError {
    pub error: String,
}

// ============================================================================
// Control Protocol Types
// ============================================================================

/// Control protocol request
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ControlRequest {
    #[serde(rename = "type")]
    pub request_type: String,
    pub request_id: String,
    pub request: ControlRequestBody,
}

/// Control protocol request body
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "subtype")]
pub enum ControlRequestBody {
    #[serde(rename = "initialize")]
    Initialize(InitializeRequest),
    Interrupt,
    #[serde(rename = "set_permission_mode")]
    SetPermissionMode(SetPermissionModeRequest),
    #[serde(rename = "can_use_tool")]
    CanUseTool(CanUseToolRequest),
    #[serde(rename = "hook_callback")]
    HookCallback(HookCallbackRequest),
    #[serde(rename = "mcp_message")]
    McpMessage(McpMessageRequest),
    #[serde(rename = "rewind_files")]
    RewindFiles(RewindFilesRequest),
    #[serde(rename = "mcp_reconnect")]
    McpReconnect(McpReconnectRequest),
    #[serde(rename = "mcp_toggle")]
    McpToggle(McpToggleRequest),
    #[serde(rename = "stop_task")]
    StopTask(StopTaskRequest),
}

/// Initialize request
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InitializeRequest {
    #[serde(default)]
    pub hooks: Option<serde_json::Value>,
    #[serde(default)]
    pub agents: Option<serde_json::Value>,
}

/// Set permission mode request
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetPermissionModeRequest {
    pub mode: String,
}

/// Can use tool request
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CanUseToolRequest {
    pub tool_name: String,
    #[serde(default)]
    pub input: Option<serde_json::Value>,
    #[serde(default)]
    pub permission_suggestions: Option<serde_json::Value>,
    #[serde(default)]
    pub blocked_path: Option<String>,
}

/// Hook callback request
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HookCallbackRequest {
    pub callback_id: String,
    #[serde(default)]
    pub input: Option<serde_json::Value>,
    #[serde(default)]
    pub tool_use_id: Option<String>,
}

/// MCP message request
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpMessageRequest {
    pub server_name: String,
    #[serde(default)]
    pub message: Option<serde_json::Value>,
}

/// Rewind files request
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RewindFilesRequest {
    pub user_message_id: String,
}

/// MCP reconnect request
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpReconnectRequest {
    #[serde(rename = "serverName")]
    pub server_name: String,
}

/// MCP toggle request
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpToggleRequest {
    #[serde(rename = "serverName")]
    pub server_name: String,
    pub enabled: bool,
}

/// Stop task request
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StopTaskRequest {
    pub task_id: String,
}

/// Control response
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ControlResponse {
    #[serde(rename = "type")]
    pub response_type: String,
    pub response: ControlResponseBody,
}

/// Control response body
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "subtype")]
pub enum ControlResponseBody {
    Success {
        request_id: String,
        #[serde(default)]
        response: Option<serde_json::Value>,
    },
    Error {
        request_id: String,
        error: String,
    },
}
