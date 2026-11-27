use super::ToolResultContent;

/// A content block of a user message. Blocks other than tool results are `Other`.
#[derive(serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(crate) enum UserBlock {
  ToolResult {
    tool_use_id: String,
    content: Option<ToolResultContent>,
    #[serde(default)]
    is_error: bool,
  },
  #[serde(other)]
  Other,
}
