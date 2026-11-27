/// A streaming update to the assistant message `pi` is generating.
#[derive(serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(crate) enum AssistantMessageEvent {
  TextDelta {
    delta: String,
  },
  ThinkingDelta {
    delta: String,
  },
  #[serde(other)]
  Other,
}
