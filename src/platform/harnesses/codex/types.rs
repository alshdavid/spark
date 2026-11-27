use serde_json::Value;

/// A line of `codex exec --json` output.
#[derive(Debug, serde::Deserialize)]
#[serde(tag = "type")]
pub(super) enum ExecEvent {
  #[serde(rename = "turn.started")]
  TurnStarted,
  #[serde(rename = "turn.completed")]
  TurnCompleted,
  #[serde(rename = "turn.failed")]
  TurnFailed { error: ErrorMessage },
  #[serde(rename = "item.started")]
  ItemStarted { item: Item },
  #[serde(rename = "item.completed")]
  ItemCompleted { item: Item },
  #[serde(rename = "error")]
  Error { message: String },
  #[serde(other)]
  Other,
}

#[derive(Debug, serde::Deserialize)]
pub(super) struct ErrorMessage {
  pub(super) message: String,
}

#[derive(Debug, serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(super) enum Item {
  AgentMessage {
    text: String,
  },
  Reasoning {
    text: String,
  },
  CommandExecution {
    id: String,
    command: String,
    #[serde(default)]
    aggregated_output: String,
    #[serde(default)]
    exit_code: Option<i64>,
    #[serde(default)]
    status: Option<String>,
  },
  FileChange {
    id: String,
    #[serde(default)]
    changes: Value,
    #[serde(default)]
    status: Option<String>,
  },
  McpToolCall {
    id: String,
    server: String,
    tool: String,
    #[serde(default)]
    arguments: Value,
    #[serde(default)]
    result: Option<Value>,
    #[serde(default)]
    error: Option<ErrorMessage>,
    #[serde(default)]
    status: Option<String>,
  },
  WebSearch {
    id: String,
    query: String,
  },
  Error {
    message: String,
  },
  #[serde(other)]
  Other,
}
