use super::AgentMessage;
use super::AssistantMessageEvent;

/// A record `pi` writes to stdout. Records nothing in spark reads are `Other`.
#[derive(serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(crate) enum RpcOutput {
  Response {
    id: Option<String>,
    success: bool,
    #[serde(default)]
    data: serde_json::Value,
    error: Option<String>,
  },
  AgentStart,
  MessageStart {
    message: AgentMessage,
  },
  MessageUpdate {
    #[serde(rename = "assistantMessageEvent")]
    assistant_message_event: AssistantMessageEvent,
  },
  MessageEnd {
    message: AgentMessage,
  },
  AgentSettled {
    #[serde(default)]
    aborted: bool,
  },
  #[serde(other)]
  Other,
}
