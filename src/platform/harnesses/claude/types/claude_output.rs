use super::AssistantMessage;
use super::StreamEvent;
use super::UserContent;

/// A record `claude` writes to stdout in stream-json mode. Records spark does not read are `Other`.
///
/// `parent_tool_use_id` is set on records from a subagent rather than the main conversation.
#[derive(serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(crate) enum ClaudeOutput {
  System {
    subtype: String,
  },
  StreamEvent {
    event: StreamEvent,
    parent_tool_use_id: Option<String>,
  },
  Assistant {
    message: AssistantMessage,
    parent_tool_use_id: Option<String>,
  },
  User {
    message: UserMessage,
    parent_tool_use_id: Option<String>,
  },
  ControlResponse {
    response: ControlResponse,
  },
  Result {
    subtype: String,
    #[serde(default)]
    is_error: bool,
    result: Option<String>,
  },
  #[serde(other)]
  Other,
}

/// `claude`'s answer to a `control_request` spark sent.
#[derive(serde::Deserialize)]
pub(crate) struct ControlResponse {
  pub(crate) subtype: String,
  pub(crate) request_id: String,
}

#[derive(serde::Deserialize)]
pub(crate) struct UserMessage {
  pub(crate) content: UserContent,
}
