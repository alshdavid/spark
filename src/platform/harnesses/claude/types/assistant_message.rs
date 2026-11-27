use super::Content;

/// One content block of an assistant message; `claude` emits a record per block.
#[derive(serde::Deserialize)]
pub(crate) struct AssistantMessage {
  pub(crate) model: Option<String>,
  #[serde(default)]
  pub(crate) content: Vec<Content>,
}
