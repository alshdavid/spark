use super::AssistantContent;
use super::ToolResultContent;

/// A message in `pi`'s transcript. Roles spark does not translate are `Other`.
#[derive(serde::Deserialize)]
#[serde(
  tag = "role",
  rename_all = "camelCase",
  rename_all_fields = "camelCase"
)]
pub(crate) enum AgentMessage {
  Assistant {
    #[serde(default)]
    content: Vec<AssistantContent>,
    model: Option<String>,
    stop_reason: Option<String>,
    error_message: Option<String>,
  },
  ToolResult {
    tool_call_id: String,
    #[serde(default)]
    content: Vec<ToolResultContent>,
    #[serde(default)]
    is_error: bool,
  },
  #[serde(other)]
  Other,
}
