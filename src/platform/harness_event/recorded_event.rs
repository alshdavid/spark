use super::HarnessEvent;

/// A [`HarnessEvent`] with the time spark recorded it. Serializes as the event with an `at` field.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RecordedEvent {
  /// Milliseconds since the Unix epoch. `None` for runs saved before events were timed.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub at: Option<i64>,
  #[serde(flatten)]
  pub event: HarnessEvent,
}
