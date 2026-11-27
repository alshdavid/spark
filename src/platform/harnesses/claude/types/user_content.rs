use super::UserBlock;

/// The content of a user message: plain text, or blocks such as tool results.
#[derive(serde::Deserialize)]
#[serde(untagged)]
pub(crate) enum UserContent {
  Text(#[expect(dead_code, reason = "only tool results are translated")] String),
  Blocks(Vec<UserBlock>),
}
