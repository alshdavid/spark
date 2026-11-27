/// An increment of a content block. Increments spark does not translate are `Other`.
#[derive(serde::Deserialize)]
#[serde(tag = "type")]
pub(crate) enum Delta {
  #[serde(rename = "text_delta")]
  Text { text: String },
  #[serde(rename = "thinking_delta")]
  Thinking { thinking: String },
  #[serde(other)]
  Other,
}
