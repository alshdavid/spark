/// The output of a tool: plain text, or blocks of which only text is read.
#[derive(serde::Deserialize)]
#[serde(untagged)]
pub(crate) enum ToolResultContent {
  Text(String),
  Blocks(Vec<ToolResultBlock>),
}

#[derive(serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(crate) enum ToolResultBlock {
  Text {
    text: String,
  },
  #[serde(other)]
  Other,
}
