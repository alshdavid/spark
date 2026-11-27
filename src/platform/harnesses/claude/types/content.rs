/// A content block of an assistant message. Blocks spark does not translate are `Other`.
#[derive(serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(crate) enum Content {
  Text {
    text: String,
  },
  Thinking {
    thinking: String,
  },
  ToolUse {
    id: String,
    name: String,
    #[serde(default)]
    input: serde_json::Value,
  },
  #[serde(other)]
  Other,
}
