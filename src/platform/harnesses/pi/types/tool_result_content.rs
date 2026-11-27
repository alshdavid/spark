/// A content block of a tool result. Non-text blocks, such as images, are `Other`.
#[derive(serde::Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub(crate) enum ToolResultContent {
  Text {
    text: String,
  },
  #[serde(other)]
  Other,
}
