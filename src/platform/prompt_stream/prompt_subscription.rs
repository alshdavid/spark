use super::PromptStreamError;
use super::prompt_record::PromptRecord;
use super::prompt_record::PromptUpdate;
use crate::platform::harness_event::RecordedEvent;
use crate::platform::shared_map::MemorySubscriber;

/// A reader of one prompt, from [`PromptStream::subscribe`](super::PromptStream::subscribe): its
/// history, then its live events.
pub struct PromptSubscription {
  history: Vec<RecordedEvent>,
  updates: MemorySubscriber<PromptUpdate>,
  finished: bool,
}

impl PromptSubscription {
  pub(super) fn new(
    record: PromptRecord,
    updates: MemorySubscriber<PromptUpdate>,
  ) -> Self {
    Self {
      history: record.events,
      updates,
      finished: record.done,
    }
  }

  /// The events recorded before subscribing, in order.
  pub fn history(&self) -> &[RecordedEvent] {
    &self.history
  }

  /// Whether the prompt is complete, so no live events will follow.
  pub fn is_finished(&self) -> bool {
    self.finished
  }

  /// The next event after the history. `None` once the prompt is complete.
  pub async fn next_live(&mut self) -> Option<Result<RecordedEvent, PromptStreamError>> {
    if self.finished {
      return None;
    }
    while let Some(update) = self.updates.recv().await {
      match update {
        // Events published while subscribing are already in the history.
        Ok(PromptUpdate::Event { seq, .. }) if seq < self.history.len() => {}
        Ok(PromptUpdate::Event { event, .. }) => return Some(Ok(event)),
        Ok(PromptUpdate::Done) => {
          self.finished = true;
          return None;
        }
        Err(error) => return Some(Err(PromptStreamError::Read(error))),
      }
    }
    None
  }
}
