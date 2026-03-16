# claude-agent-sdk-rs API 使用说明与示例

本文基于当前仓库中的 Rust crate `claude-agent-sdk` 编写，面向第一次接入这个 SDK 的使用者。它重点说明当前已经暴露的 API、推荐的调用方式，以及现阶段实现上的限制。

## 1. 项目定位

`claude-agent-sdk` 是一个围绕 Claude Code CLI 的 Rust 异步 SDK，当前主要提供两种使用方式：

- `query(prompt, options)`：一次性请求，返回消息流
- `ClaudeSDKClient`：交互式客户端，适合多轮会话

核心配置通过 `ClaudeAgentOptions` 传入，错误统一使用 `ClaudeSDKError`。

## 2. 使用前提

### 2.1 添加依赖

```toml
[dependencies]
anyhow = "1"
tokio = { version = "1", features = ["full"] }
tokio-stream = "0.1"
serde_json = "1"
claude-agent-sdk = "0.1"
```

### 2.2 安装 Claude Code CLI

SDK 通过子进程调用 Claude Code CLI，因此本机需要先安装：

```bash
npm install -g @anthropic-ai/claude-code
```

如果 `claude` 不在系统 `PATH` 中，也可以通过 `ClaudeAgentOptions::cli_path` 指定可执行文件路径。

## 3. 一次性调用：`query()`

`query()` 适合“给一个 prompt，持续读取这次任务输出”的场景。

```rust
use anyhow::Result;
use claude_agent_sdk::{query, ClaudeAgentOptions};
use tokio_stream::StreamExt;

#[tokio::main]
async fn main() -> Result<()> {
    let options = ClaudeAgentOptions::new()
        .with_system_prompt("You are a concise Rust assistant")
        .with_max_turns(1);

    let mut stream = query("请用一句话解释 Tokio 是什么", Some(options)).await?;

    while let Some(item) = stream.next().await {
        match item {
            Ok(message) => {
                println!("message type: {}", message.message_type);
                println!("raw payload: {}", message.extra);
            }
            Err(err) => {
                eprintln!("query failed: {err}");
                break;
            }
        }
    }

    Ok(())
}
```

### 3.1 适用场景

- 单次问答
- 单次代码生成或分析
- 不需要在同一个连接里持续发送多条用户消息

## 4. 交互式会话：`ClaudeSDKClient`

如果你希望先连接，再多次发送用户消息，使用 `ClaudeSDKClient` 更合适。

```rust
use anyhow::Result;
use claude_agent_sdk::{ClaudeAgentOptions, ClaudeSDKClient};
use tokio_stream::StreamExt;

#[tokio::main]
async fn main() -> Result<()> {
    let options = ClaudeAgentOptions::new()
        .with_system_prompt("You are a helpful coding assistant")
        .with_max_turns(3);

    let mut client = ClaudeSDKClient::new(Some(options));

    client.connect(None).await?;
    client.query("先介绍一下你能做什么").await?;

    {
        let mut messages = client.receive_messages()?;
        while let Some(item) = messages.next().await {
            match item {
                Ok(message) => {
                    println!("message type: {}", message.message_type);
                    println!("payload: {}", message.extra);
                }
                Err(err) => {
                    eprintln!("receive failed: {err}");
                    break;
                }
            }
        }
    }

    client.disconnect().await?;
    Ok(())
}
```

### 4.1 常用方法

- `ClaudeSDKClient::new(Some(options))`：创建客户端
- `connect(prompt)`：建立连接，可附带初始 prompt
- `query(prompt)`：发送一条用户消息
- `receive_messages()`：读取消息流
- `interrupt()`：发送中断请求
- `set_permission_mode(mode)`：切换权限模式
- `disconnect()`：关闭连接

## 5. 常用配置：`ClaudeAgentOptions`

`ClaudeAgentOptions` 是一个公开字段 struct，同时提供了一部分 builder 风格方法。

### 5.1 Builder 风格写法

```rust
use claude_agent_sdk::{ClaudeAgentOptions, PermissionMode};

let options = ClaudeAgentOptions::new()
    .with_system_prompt("You are a senior Rust engineer")
    .with_allowed_tools(vec!["Read".into(), "Write".into()])
    .with_permission_mode(PermissionMode::AcceptEdits)
    .with_cwd("D:/projects/demo")
    .with_max_turns(5)
    .with_mcp_server(
        "filesystem",
        serde_json::json!({
            "type": "stdio",
            "command": "npx",
            "args": [
                "-y",
                "@modelcontextprotocol/server-filesystem",
                "D:/projects/demo"
            ]
        }),
    );
```

当前已经提供 builder 方法的字段有：

- `system_prompt`
- `allowed_tools`
- `permission_mode`
- `cwd`
- `max_turns`
- `mcp_servers`

### 5.2 直接设置公开字段

有些配置项暂时没有 builder 方法，可以直接赋值：

```rust
use claude_agent_sdk::{ClaudeAgentOptions, SdkBeta, ThinkingConfig};

let mut options = ClaudeAgentOptions::new();
options.model = Some("claude-sonnet-4-5".to_string());
options.fallback_model = Some("claude-sonnet-4".to_string());
options.max_budget_usd = Some(2.5);
options.include_partial_messages = Some(true);
options.betas = vec![SdkBeta::Context1m20250807];
options.thinking = Some(ThinkingConfig::Enabled {
    budget_tokens: Some(2048),
});
options.cli_path = Some("C:/tools/claude.exe".to_string());
```

### 5.3 值得优先了解的配置项

- `model` / `fallback_model`：主模型与兜底模型
- `allowed_tools` / `disallowed_tools`：工具白名单与黑名单
- `permission_mode`：工具权限策略
- `cwd`：Claude CLI 工作目录
- `max_turns`：最大轮次
- `max_budget_usd`：预算上限
- `env`：额外环境变量
- `extra_args`：附加 CLI 参数
- `mcp_servers`：MCP 服务配置
- `thinking`：思考模式配置
- `include_partial_messages`：是否包含部分消息
- `output_format`：结构化输出格式

## 6. 解析返回消息

当前 SDK 暴露的通用消息结构是：

```rust
pub struct Message {
    pub message_type: String,
    pub extra: serde_json::Value,
}
```

也就是说，最稳妥的用法是先根据 `message_type` 分流，再从 `extra` 中提取你关心的字段。

```rust
fn print_message(message: &claude_agent_sdk::Message) {
    match message.message_type.as_str() {
        "message" => {
            println!("assistant/user message: {}", message.extra);
        }
        "result" => {
            println!("final result: {}", message.extra);
        }
        other => {
            println!("other event type: {other}, payload: {}", message.extra);
        }
    }
}
```

如果你需要自己构造或解析内容块，可以使用：

- `ContentBlock::Text`
- `ContentBlock::ToolUse`
- `ContentBlock::ToolResult`
- `ContentBlock::Thinking`

以及对应的 `TextBlock`、`ToolUseBlock`、`ToolResultBlock`、`ThinkingBlock`。

## 7. 错误处理

SDK 统一返回 `Result<T, ClaudeSDKError>`。常见错误有：

- `ClaudeSDKError::CLINotFound`
- `ClaudeSDKError::CLIConnection`
- `ClaudeSDKError::ProcessError`
- `ClaudeSDKError::CLIJSONDecode`
- `ClaudeSDKError::Transport`
- `ClaudeSDKError::Io`

示例：

```rust
use claude_agent_sdk::{query, ClaudeAgentOptions, ClaudeSDKError};

async fn run() {
    match query("hello", Some(ClaudeAgentOptions::new())).await {
        Ok(_) => {}
        Err(ClaudeSDKError::CLINotFound(msg)) => {
            eprintln!("Claude CLI not found: {msg}");
        }
        Err(ClaudeSDKError::CLIConnection(msg)) => {
            eprintln!("connection failed: {msg}");
        }
        Err(ClaudeSDKError::ProcessError { message, exit_code }) => {
            eprintln!("process failed, exit={exit_code:?}, message={message}");
        }
        Err(err) => {
            eprintln!("other sdk error: {err}");
        }
    }
}
```

## 8. 高级用法

### 8.1 自定义 transport

如果你有自己的 transport 实现，可以使用：

```rust
use claude_agent_sdk::query::query_with_transport;
```

它适合测试替身、嵌入式协议桥接、或者你自己封装的 Claude CLI 通道。

### 8.2 MCP 配置示例

```rust
use claude_agent_sdk::ClaudeAgentOptions;

let options = ClaudeAgentOptions::new().with_mcp_server(
    "filesystem",
    serde_json::json!({
        "type": "stdio",
        "command": "npx",
        "args": [
            "-y",
            "@modelcontextprotocol/server-filesystem",
            "D:/projects/claude-agent-sdk-rs"
        ]
    }),
);
```

## 9. 当前实现状态与限制

这一节非常重要，建议在真正接入前先看一遍。

### 9.1 已经具备的部分

- `ClaudeAgentOptions`、消息类型、错误类型已经定义完成
- `query()` / `ClaudeSDKClient` API 入口已经具备
- 子进程 transport 已能查找 `claude` 可执行文件并尝试启动
- 控制请求的基本数据结构已经定义

### 9.2 目前仍是占位实现的部分

- `SubprocessTransport::receive()` 当前返回的是占位消息流，尚未把 CLI stdout 真正桥接到对外 stream
- `ClaudeSDKClient::get_mcp_status()` 当前固定返回空列表
- 控制协议响应等待逻辑 `wait_for_response()` 目前返回的是占位成功结果
- `build_args()` 目前只拼接了部分 CLI 参数，`ClaudeAgentOptions` 中很多字段尚未真正映射到子进程参数

因此，当前版本更适合：

- 作为 SDK API 设计与类型定义的基础版本
- 先在项目中完成接口集成、错误流和配置结构对齐
- 后续继续补齐真正的消息收发实现

如果你准备把它用于生产环境，建议优先完善 `transport/subprocess.rs` 的 stdout/stderr 桥接和控制响应分发。

## 10. 仓库内可直接参考的示例

当前仓库已经包含两个最直接的示例文件：

- `examples/quick_start.rs`
- `examples/streaming_client.rs`

建议的阅读顺序：

1. 先看 `query()` 的一次性调用
2. 再看 `ClaudeSDKClient` 的连接、发消息与断开流程
3. 最后结合 `tests/sdk_tests.rs` 理解各类型的序列化格式

## 11. 最小接入建议

如果你只是想先把 SDK 接进现有 Rust 项目，可以按这个顺序开始：

1. 安装 Claude Code CLI
2. 在项目里引入 `claude-agent-sdk`、`tokio`、`tokio-stream`
3. 先用 `query()` 打通最小链路
4. 再根据需要切换到 `ClaudeSDKClient`
5. 最后再逐步补充 `model`、`thinking`、`mcp_servers` 等高级配置

这样可以先把接入复杂度压到最低。
