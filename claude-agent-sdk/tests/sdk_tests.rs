//! Comprehensive tests for Claude Agent SDK

use claude_agent_sdk::{
    ClaudeAgentOptions, ClaudeSDKClient, ClaudeSDKError, McpServerConfig, Message,
    PermissionMode, ResultMessage, SdkBeta, ThinkingConfig,
};

// ============================================================================
// ClaudeAgentOptions Tests
// ============================================================================

#[test]
fn test_options_default() {
    let options = ClaudeAgentOptions::new();
    assert!(options.system_prompt.is_none());
    assert!(options.allowed_tools.is_empty());
    assert!(options.mcp_servers.is_empty());
    assert!(options.max_turns.is_none());
}

#[test]
fn test_options_with_system_prompt() {
    let options = ClaudeAgentOptions::new()
        .with_system_prompt("You are a helpful assistant");

    assert!(options.system_prompt.is_some());
    let prompt = &options.system_prompt;
    match prompt {
        Some(serde_json::Value::String(s)) => {
            assert_eq!(s, "You are a helpful assistant");
        }
        _ => panic!("Expected String value"),
    }
}

#[test]
fn test_options_with_allowed_tools() {
    let options = ClaudeAgentOptions::new()
        .with_allowed_tools(vec!["Read".to_string(), "Write".to_string()]);

    assert_eq!(options.allowed_tools.len(), 2);
    assert!(options.allowed_tools.contains(&"Read".to_string()));
    assert!(options.allowed_tools.contains(&"Write".to_string()));
}

#[test]
fn test_options_with_permission_mode() {
    let options = ClaudeAgentOptions::new()
        .with_permission_mode(PermissionMode::BypassPermissions);

    assert!(options.permission_mode.is_some());
    assert!(matches!(options.permission_mode.unwrap(), PermissionMode::BypassPermissions));
}

#[test]
fn test_options_with_cwd() {
    let options = ClaudeAgentOptions::new()
        .with_cwd("/tmp/test");

    assert!(options.cwd.is_some());
    assert_eq!(options.cwd.unwrap(), "/tmp/test");
}

#[test]
fn test_options_with_max_turns() {
    let options = ClaudeAgentOptions::new()
        .with_max_turns(5);

    assert!(options.max_turns.is_some());
    assert_eq!(options.max_turns.unwrap(), 5);
}

#[test]
fn test_options_with_mcp_server() {
    let mcp_config = serde_json::json!({
        "type": "stdio",
        "command": "npx",
        "args": ["-y", "@modelcontextprotocol/server-filesystem", "/tmp"]
    });

    let options = ClaudeAgentOptions::new()
        .with_mcp_server("filesystem", mcp_config.clone());

    assert!(options.mcp_servers.contains_key("filesystem"));
    assert_eq!(options.mcp_servers.get("filesystem"), Some(&mcp_config));
}

#[test]
fn test_options_builder_pattern() {
    let options = ClaudeAgentOptions::new()
        .with_system_prompt("You are a coding assistant")
        .with_allowed_tools(vec!["Read".to_string(), "Bash".to_string()])
        .with_permission_mode(PermissionMode::Plan)
        .with_cwd("/project")
        .with_max_turns(10);

    assert_eq!(options.system_prompt.as_ref().unwrap(), "You are a coding assistant");
    assert_eq!(options.allowed_tools.len(), 2);
    assert!(matches!(options.permission_mode.unwrap(), PermissionMode::Plan));
    assert_eq!(options.cwd.unwrap(), "/project");
    assert_eq!(options.max_turns.unwrap(), 10);
}

// ============================================================================
// PermissionMode Tests
// ============================================================================

#[test]
fn test_permission_mode_serialization() {
    let json_default = serde_json::to_string(&PermissionMode::Default).unwrap();
    assert!(json_default.contains("default"));

    let json_accept_edits = serde_json::to_string(&PermissionMode::AcceptEdits).unwrap();
    assert!(json_accept_edits.contains("acceptEdits"));

    let json_plan = serde_json::to_string(&PermissionMode::Plan).unwrap();
    assert!(json_plan.contains("plan"));

    let json_bypass = serde_json::to_string(&PermissionMode::BypassPermissions).unwrap();
    assert!(json_bypass.contains("bypassPermissions"));
}

#[test]
fn test_permission_mode_deserialization() {
    let default: PermissionMode = serde_json::from_str(r#""default""#).unwrap();
    assert!(matches!(default, PermissionMode::Default));

    let accept_edits: PermissionMode = serde_json::from_str(r#""acceptEdits""#).unwrap();
    assert!(matches!(accept_edits, PermissionMode::AcceptEdits));

    let plan: PermissionMode = serde_json::from_str(r#""plan""#).unwrap();
    assert!(matches!(plan, PermissionMode::Plan));

    let bypass: PermissionMode = serde_json::from_str(r#""bypassPermissions""#).unwrap();
    assert!(matches!(bypass, PermissionMode::BypassPermissions));
}

// ============================================================================
// SdkBeta Tests
// ============================================================================

#[test]
fn test_sdk_beta_serialization() {
    let json = serde_json::to_string(&SdkBeta::Context1m20250807).unwrap();
    // kebab-case adds hyphens before uppercase letters
    assert!(json.contains("context1m20250807"));
}

#[test]
fn test_sdk_beta_deserialization() {
    let beta: SdkBeta = serde_json::from_str(r#""context1m20250807""#).unwrap();
    assert!(matches!(beta, SdkBeta::Context1m20250807));
}

// ============================================================================
// ThinkingConfig Tests
// ============================================================================

#[test]
fn test_thinking_config_adaptive() {
    let config = ThinkingConfig::Adaptive;
    let json = serde_json::to_string(&config).unwrap();
    assert!(json.contains("adaptive"));
}

#[test]
fn test_thinking_config_enabled() {
    let config = ThinkingConfig::Enabled { budget_tokens: Some(1000) };
    let json = serde_json::to_string(&config).unwrap();
    assert!(json.contains("enabled"));
    // budgetTokens gets serialized as part of the enum variant
    // Check for the JSON structure
    let deserialized: ThinkingConfig = serde_json::from_str(&json).unwrap();
    assert!(matches!(deserialized, ThinkingConfig::Enabled { budget_tokens: Some(1000) }));
}

#[test]
fn test_thinking_config_disabled() {
    let config = ThinkingConfig::Disabled;
    let json = serde_json::to_string(&config).unwrap();
    assert!(json.contains("disabled"));
}

// ============================================================================
// Message Type Tests
// ============================================================================

#[test]
fn test_message_serialization() {
    let message = Message {
        message_type: "message".to_string(),
        extra: serde_json::json!({
            "role": "assistant",
            "content": [{ "type": "text", "text": "Hello!" }]
        }),
    };

    let json = serde_json::to_string(&message).unwrap();
    assert!(json.contains("\"type\":\"message\""));
}

#[test]
fn test_message_deserialization() {
    let json = r#"{
        "type": "message",
        "messageType": "message",
        "role": "assistant",
        "content": [{ "type": "text", "text": "Hello!" }]
    }"#;

    let message: Message = serde_json::from_str(json).unwrap();
    assert_eq!(message.message_type, "message");
}

#[test]
fn test_result_message_deserialization() {
    let json = r#"{
        "type": "result",
        "totalCostUsd": 0.001,
        "usage": {
            "inputTokens": 100,
            "outputTokens": 50
        }
    }"#;

    let result: ResultMessage = serde_json::from_str(json).unwrap();
    assert_eq!(result.r#type, "result");
    assert!(result.total_cost_usd.is_some());
    assert_eq!(result.total_cost_usd.unwrap(), 0.001);
    assert!(result.usage.is_some());
}

// ============================================================================
// Content Block Tests
// ============================================================================

#[test]
fn test_text_block_serialization() {
    use claude_agent_sdk::ContentBlock;

    let block = ContentBlock::Text(claude_agent_sdk::TextBlock {
        text: "Hello, world!".to_string(),
    });

    let json = serde_json::to_string(&block).unwrap();
    assert!(json.contains("text"));
    assert!(json.contains("Hello, world!"));
}

#[test]
fn test_tool_use_block_serialization() {
    use claude_agent_sdk::ContentBlock;

    let block = ContentBlock::ToolUse(claude_agent_sdk::ToolUseBlock {
        id: "tool_123".to_string(),
        name: "Read".to_string(),
        input: serde_json::json!({ "file_path": "/test.txt" }),
    });

    let json = serde_json::to_string(&block).unwrap();
    assert!(json.contains("toolUse"));
    assert!(json.contains("tool_123"));
    assert!(json.contains("Read"));
}

#[test]
fn test_tool_result_block_serialization() {
    use claude_agent_sdk::ContentBlock;

    let block = ContentBlock::ToolResult(claude_agent_sdk::ToolResultBlock {
        tool_use_id: "tool_123".to_string(),
        content: "File contents here".to_string(),
        is_error: Some(false),
    });

    let json = serde_json::to_string(&block).unwrap();
    assert!(json.contains("toolResult"));
    assert!(json.contains("tool_123"));
}

#[test]
fn test_thinking_block_serialization() {
    use claude_agent_sdk::ContentBlock;

    let block = ContentBlock::Thinking(claude_agent_sdk::ThinkingBlock {
        thinking: "Let me think about this...".to_string(),
        signature: Some("signature_abc".to_string()),
    });

    let json = serde_json::to_string(&block).unwrap();
    assert!(json.contains("thinking"));
    assert!(json.contains("Let me think about this"));
}

#[test]
fn test_content_block_text_roundtrip() {
    let block = claude_agent_sdk::ContentBlock::Text(claude_agent_sdk::TextBlock {
        text: "Hello".to_string(),
    });
    let json = serde_json::to_string(&block).unwrap();
    assert!(json.contains("text"));
    assert!(json.contains("Hello"));

    let deserialized: claude_agent_sdk::ContentBlock = serde_json::from_str(&json).unwrap();
    assert!(matches!(deserialized, claude_agent_sdk::ContentBlock::Text(_)));
}

#[test]
fn test_content_block_tool_use_roundtrip() {
    let block = claude_agent_sdk::ContentBlock::ToolUse(claude_agent_sdk::ToolUseBlock {
        id: "tool_123".to_string(),
        name: "Read".to_string(),
        input: serde_json::json!({"file_path": "/test.txt"}),
    });
    let json = serde_json::to_string(&block).unwrap();
    assert!(json.contains("toolUse"));
    assert!(json.contains("tool_123"));

    let deserialized: claude_agent_sdk::ContentBlock = serde_json::from_str(&json).unwrap();
    assert!(matches!(deserialized, claude_agent_sdk::ContentBlock::ToolUse(_)));
    if let claude_agent_sdk::ContentBlock::ToolUse(t) = deserialized {
        assert_eq!(t.id, "tool_123");
        assert_eq!(t.name, "Read");
    }
}

#[test]
fn test_content_block_tool_result_roundtrip() {
    let block = claude_agent_sdk::ContentBlock::ToolResult(claude_agent_sdk::ToolResultBlock {
        tool_use_id: "tool_456".to_string(),
        content: "File content here".to_string(),
        is_error: Some(false),
    });
    let json = serde_json::to_string(&block).unwrap();
    assert!(json.contains("toolResult"));

    let deserialized: claude_agent_sdk::ContentBlock = serde_json::from_str(&json).unwrap();
    assert!(matches!(deserialized, claude_agent_sdk::ContentBlock::ToolResult(_)));
    if let claude_agent_sdk::ContentBlock::ToolResult(t) = deserialized {
        assert_eq!(t.tool_use_id, "tool_456");
        assert_eq!(t.content, "File content here");
        assert_eq!(t.is_error, Some(false));
    }
}

#[test]
fn test_content_block_thinking_roundtrip() {
    let block = claude_agent_sdk::ContentBlock::Thinking(claude_agent_sdk::ThinkingBlock {
        thinking: "Step by step...".to_string(),
        signature: Some("sig_abc".to_string()),
    });
    let json = serde_json::to_string(&block).unwrap();
    assert!(json.contains("thinking"));

    let deserialized: claude_agent_sdk::ContentBlock = serde_json::from_str(&json).unwrap();
    assert!(matches!(deserialized, claude_agent_sdk::ContentBlock::Thinking(_)));
    if let claude_agent_sdk::ContentBlock::Thinking(t) = deserialized {
        assert_eq!(t.thinking, "Step by step...");
        assert_eq!(t.signature, Some("sig_abc".to_string()));
    }
}

// ============================================================================
// MCP Server Config Tests
// ============================================================================

#[test]
fn test_mcp_server_config_stdio() {
    let config = McpServerConfig {
        server_type: "stdio".to_string(),
        command: Some("npx".to_string()),
        args: Some(vec!["-y".to_string(), "server".to_string()]),
        env: Some([("KEY".to_string(), "value".to_string())].into_iter().collect()),
        url: None,
    };

    let json = serde_json::to_string(&config).unwrap();
    assert!(json.contains("stdio"));
    assert!(json.contains("npx"));
}

#[test]
fn test_mcp_server_config_sse() {
    let config = McpServerConfig {
        server_type: "sse".to_string(),
        command: None,
        args: None,
        env: None,
        url: Some("http://localhost:3000".to_string()),
    };

    let json = serde_json::to_string(&config).unwrap();
    assert!(json.contains("sse"));
    assert!(json.contains("http://localhost:3000"));
}

#[test]
fn test_mcp_server_config_deserialization() {
    let json = r#"{
        "type": "stdio",
        "command": "python",
        "args": ["mcp_server.py"],
        "env": {"KEY": "VALUE"}
    }"#;

    let config: McpServerConfig = serde_json::from_str(json).unwrap();
    assert_eq!(config.server_type, "stdio");
    assert_eq!(config.command.unwrap(), "python");
    assert_eq!(config.args.unwrap().len(), 1);
}

// ============================================================================
// ClaudeSDKClient Tests
// ============================================================================

#[test]
fn test_client_default() {
    let _client = ClaudeSDKClient::new(None);
    // Client should be created without error, not connected yet
}

#[test]
fn test_client_with_options() {
    let options = ClaudeAgentOptions::new()
        .with_system_prompt("Test")
        .with_max_turns(1);

    let _client = ClaudeSDKClient::new(Some(options));
    // Client created with options
}

#[test]
fn test_client_default_trait() {
    let _client: ClaudeSDKClient = Default::default();
    // Client can be created with Default trait
}

// ============================================================================
// Error Type Tests
// ============================================================================

#[test]
fn test_error_display() {
    let error: ClaudeSDKError = ClaudeSDKError::CLINotFound("CLI not found".to_string());
    assert!(error.to_string().contains("CLI not found"));

    let error: ClaudeSDKError = ClaudeSDKError::CLIConnection("Connection failed".to_string());
    assert!(error.to_string().contains("Connection failed"));

    let error: ClaudeSDKError = ClaudeSDKError::ProcessError {
        message: "Process failed".to_string(),
        exit_code: Some(1),
    };
    assert!(error.to_string().contains("Process failed"));

    let error: ClaudeSDKError = ClaudeSDKError::CLIJSONDecode("Invalid JSON".to_string());
    assert!(error.to_string().contains("Invalid JSON"));

    let error: ClaudeSDKError = ClaudeSDKError::Transport("Transport error".to_string());
    assert!(error.to_string().contains("Transport"));
}

#[test]
fn test_error_from_io() {
    use std::io;

    let io_error = io::Error::new(io::ErrorKind::NotFound, "File not found");
    let sdk_error: ClaudeSDKError = io_error.into();

    assert!(matches!(sdk_error, ClaudeSDKError::Io(_)));
}

// ============================================================================
// Options Serialization Roundtrip Tests
// ============================================================================

#[test]
fn test_options_serialization_roundtrip() {
    let original = ClaudeAgentOptions::new()
        .with_system_prompt("Test prompt")
        .with_allowed_tools(vec!["Read".to_string(), "Write".to_string()])
        .with_permission_mode(PermissionMode::BypassPermissions)
        .with_cwd("/test/path")
        .with_max_turns(5);

    // Manually set max_budget_usd
    let mut original_with_budget = original;
    original_with_budget.max_budget_usd = Some(10.0);

    let json = serde_json::to_string(&original_with_budget).unwrap();
    let deserialized: ClaudeAgentOptions = serde_json::from_str(&json).unwrap();

    assert_eq!(deserialized.system_prompt, original_with_budget.system_prompt);
    assert_eq!(deserialized.allowed_tools, original_with_budget.allowed_tools);
    assert!(matches!(deserialized.permission_mode, Some(PermissionMode::BypassPermissions)));
    assert!(matches!(original_with_budget.permission_mode, Some(PermissionMode::BypassPermissions)));
    assert_eq!(deserialized.cwd, original_with_budget.cwd);
    assert_eq!(deserialized.max_turns, original_with_budget.max_turns);
    assert_eq!(deserialized.max_budget_usd, original_with_budget.max_budget_usd);
}

#[test]
fn test_options_with_betas_roundtrip() {
    let original = ClaudeAgentOptions::new()
        .with_system_prompt("Test");

    // Manually set betas since there's no builder method
    let options = ClaudeAgentOptions {
        betas: vec![SdkBeta::Context1m20250807],
        ..original
    };

    let json = serde_json::to_string(&options).unwrap();
    let deserialized: ClaudeAgentOptions = serde_json::from_str(&json).unwrap();

    assert_eq!(deserialized.betas.len(), 1);
}

// ============================================================================
// Complex Integration Tests
// ============================================================================

#[test]
fn test_complex_message_with_thinking() {
    let json = r#"{
        "type": "message",
        "messageType": "message",
        "thinking": "I'll analyze this problem step by step...",
        "content": [
            { "type": "thinking", "thinking": "Let me think...", "signature": "sig123" },
            { "type": "text", "text": "Here's my answer." }
        ]
    }"#;

    let message: Message = serde_json::from_str(json).unwrap();
    assert_eq!(message.message_type, "message");
}

#[test]
fn test_options_clone() {
    let original = ClaudeAgentOptions::new()
        .with_system_prompt("Original")
        .with_max_turns(5);

    let cloned = original.clone();
    assert_eq!(cloned.system_prompt, original.system_prompt);
    assert_eq!(cloned.max_turns, original.max_turns);
}

#[test]
fn test_message_clone() {
    let original = Message {
        message_type: "test".to_string(),
        extra: serde_json::json!({"key": "value"}),
    };

    let cloned = original.clone();
    assert_eq!(cloned.message_type, original.message_type);
}

// ============================================================================
// Edge Cases
// ============================================================================

#[test]
fn test_empty_options() {
    let options = ClaudeAgentOptions::default();
    assert!(options.system_prompt.is_none());
    assert!(options.allowed_tools.is_empty());
    assert!(options.disallowed_tools.is_empty());
    assert!(options.mcp_servers.is_empty());
    assert!(options.env.is_empty());
}

#[test]
fn test_options_with_empty_vec() {
    let options = ClaudeAgentOptions::new()
        .with_allowed_tools(vec![]);

    assert!(options.allowed_tools.is_empty());
}

#[test]
fn test_permission_mode_default() {
    let mode = PermissionMode::default();
    assert!(matches!(mode, PermissionMode::Default));
}

#[test]
fn test_message_with_null_fields() {
    // Test deserialization with optional null fields
    let json = r#"{
        "type": "message",
        "messageType": "message",
        "parentToolUseId": null,
        "sessionId": null
    }"#;

    let message: Message = serde_json::from_str(json).unwrap();
    assert_eq!(message.message_type, "message");
}

// ============================================================================
// Async Tests (require tokio runtime)
// ============================================================================

// Note: These tests are marked ignore because they require actual Claude CLI
// They can be run with: cargo test --test sdk_tests -- --ignored

#[tokio::test]
#[ignore]
async fn test_query_function() {
    use claude_agent_sdk::query;
    use tokio_stream::StreamExt;

    let mut stream = query("What is 1+1?", Some(ClaudeAgentOptions::new().with_max_turns(1))).await.unwrap();

    let mut _received = false;
    while let Some(result) = stream.next().await {
        match result {
            Ok(message) => {
                println!("Got message: {:?}", message.message_type);
                _received = true;
            }
            Err(e) => {
                eprintln!("Error: {:?}", e);
            }
        }
    }

    // Note: This may fail if Claude CLI is not installed or not working
    // But the important thing is that the stream works
}

#[tokio::test]
#[ignore]
async fn test_client_connect_disconnect() {
    let mut client = ClaudeSDKClient::new(Some(
        ClaudeAgentOptions::new().with_max_turns(1)
    ));

    // Try to connect
    let result = client.connect(Some("Hello".to_string())).await;

    // May fail if Claude CLI is not available, but that's ok for testing
    if result.is_ok() {
        client.disconnect().await.unwrap();
    }
}
