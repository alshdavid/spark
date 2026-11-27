/// Part of a completed assistant message.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ContentBlock {
  Text {
    text: String,
  },
  Thinking {
    text: String,
  },
  /// A request to run a tool. Its output arrives as a `tool_result` event with the same `id`.
  ToolCall {
    id: String,
    name: String,
    input: serde_json::Value,
  },
}
