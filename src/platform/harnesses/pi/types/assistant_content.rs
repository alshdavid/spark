/// A content block of an assistant message. Blocks spark does not translate are `Other`.
#[derive(serde::Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub(crate) enum AssistantContent {
  Text {
    text: String,
  },
  Thinking {
    thinking: String,
  },
  ToolCall {
    id: String,
    name: String,
    #[serde(default)]
    arguments: serde_json::Value,
  },
  #[serde(other)]
  Other,
}
