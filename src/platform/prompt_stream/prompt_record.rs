use crate::platform::harness_event::RecordedEvent;

/// Everything a prompt run has produced, stored under the prompt id.
#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct PromptRecord {
  pub(super) events: Vec<RecordedEvent>,
  /// Set once no more events will be added.
  pub(super) done: bool,
}

/// Published on the prompt id's topic after each change to its [`PromptRecord`].
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(super) enum PromptUpdate {
  /// `event` was stored at `events[seq]`.
  Event {
    seq: usize,
    event: RecordedEvent,
  },
  Done,
}
