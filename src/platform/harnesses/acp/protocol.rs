use serde_json::Value;
use serde_json::json;

pub(super) const PROTOCOL_VERSION: u16 = 1;
const METHOD_NOT_FOUND: i64 = -32601;

/// A JSON-RPC message from the agent: a response when it has no `method`, otherwise a request
/// (with `id`) or a notification.
#[derive(Debug, serde::Deserialize)]
pub(super) struct Incoming {
  #[serde(default)]
  pub(super) id: Option<Value>,
  #[serde(default)]
  pub(super) method: Option<String>,
  #[serde(default)]
  pub(super) params: Value,
  #[serde(default)]
  pub(super) result: Value,
  #[serde(default)]
  pub(super) error: Option<RpcError>,
}

impl Incoming {
  pub(super) fn is_response_to(
    &self,
    id: &str,
  ) -> bool {
    self.method.is_none() && self.id.as_ref().and_then(Value::as_str) == Some(id)
  }
}

#[derive(Debug, serde::Deserialize)]
pub(super) struct RpcError {
  message: String,
  #[serde(default)]
  data: Option<Value>,
}

impl RpcError {
  /// The message, followed by `data`, where agents often put the actual cause.
  pub(super) fn into_message(self) -> String {
    match self.data {
      Some(Value::String(data)) => format!("{}: {data}", self.message),
      Some(Value::Null) | None => self.message,
      Some(data) => format!("{}: {data}", self.message),
    }
  }
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct NewSessionResponse {
  pub(super) session_id: String,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct PromptResponse {
  pub(super) stop_reason: String,
}

#[derive(Debug, serde::Deserialize)]
pub(super) struct SessionNotification {
  pub(super) update: SessionUpdate,
}

#[derive(Debug, serde::Deserialize)]
#[serde(tag = "sessionUpdate", rename_all = "snake_case")]
pub(super) enum SessionUpdate {
  AgentMessageChunk {
    content: ContentChunk,
  },
  AgentThoughtChunk {
    content: ContentChunk,
  },
  #[serde(rename_all = "camelCase")]
  ToolCall {
    tool_call_id: String,
    title: String,
    #[serde(default)]
    raw_input: Value,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    content: Vec<ToolCallContent>,
    #[serde(default)]
    raw_output: Option<Value>,
  },
  #[serde(rename_all = "camelCase")]
  ToolCallUpdate {
    tool_call_id: String,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    content: Vec<ToolCallContent>,
    #[serde(default)]
    raw_output: Option<Value>,
  },
  #[serde(other)]
  Other,
}

#[derive(Debug, serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(super) enum ContentChunk {
  Text {
    text: String,
  },
  #[serde(other)]
  Other,
}

#[derive(Debug, serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(super) enum ToolCallContent {
  Content {
    content: ContentChunk,
  },
  Diff {
    path: String,
  },
  #[serde(other)]
  Other,
}

#[derive(Debug, serde::Deserialize)]
struct PermissionRequest {
  options: Vec<PermissionOption>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct PermissionOption {
  option_id: String,
  kind: String,
}

pub(super) fn request(
  id: &str,
  method: &str,
  params: &Value,
) -> Vec<u8> {
  line(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }))
}

pub(super) fn notification(
  method: &str,
  params: &Value,
) -> Vec<u8> {
  line(&json!({ "jsonrpc": "2.0", "method": method, "params": params }))
}

/// The reply to `message` if it is a request from the agent. Permission is granted, as it is for
/// every other harness. Anything else is refused, since no client capabilities are advertised.
pub(super) fn answer(message: Incoming) -> Option<Vec<u8>> {
  let id = message.id?;
  let reply = match message.method.as_deref()? {
    "session/request_permission" => {
      json!({ "jsonrpc": "2.0", "id": id, "result": { "outcome": grant(message.params) } })
    }
    method => json!({
      "jsonrpc": "2.0",
      "id": id,
      "error": { "code": METHOD_NOT_FOUND, "message": format!("unsupported method {method}") },
    }),
  };
  Some(line(&reply))
}

/// Prefers allowing once, so the agent does not persist a rule for later sessions.
fn grant(params: Value) -> Value {
  let request = match serde_json::from_value::<PermissionRequest>(params) {
    Ok(request) => request,
    Err(error) => {
      eprintln!("unable to read acp permission request: {error}");
      return json!({ "outcome": "cancelled" });
    }
  };
  let allow = |kind: &str| request.options.iter().find(|option| option.kind == kind);
  match allow("allow_once").or_else(|| allow("allow_always")) {
    Some(option) => json!({ "outcome": "selected", "optionId": option.option_id }),
    None => json!({ "outcome": "cancelled" }),
  }
}

fn line(message: &Value) -> Vec<u8> {
  let mut line = message.to_string().into_bytes();
  line.push(b'\n');
  line
}
