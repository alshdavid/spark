use super::ContentBlock;
use super::HarnessEvent;
use super::RecordedEvent;

/// The response of a run: the text of its last assistant message that has any, or an empty string
/// if none has.
#[must_use]
pub fn response(events: &[RecordedEvent]) -> String {
  for recorded in events.iter().rev() {
    if let HarnessEvent::MessageEnd { content, .. } = &recorded.event {
      let mut text = String::new();
      for block in content {
        if let ContentBlock::Text { text: part } = block {
          text.push_str(part);
        }
      }
      if !text.is_empty() {
        return text;
      }
    }
  }
  String::new()
}
