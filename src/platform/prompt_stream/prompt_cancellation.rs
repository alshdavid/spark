use crate::platform::shared_map::MemorySubscriber;

/// Cancel requests for one prompt, from
/// [`PromptStream::cancellation`](super::PromptStream::cancellation).
pub struct PromptCancellation {
  requests: MemorySubscriber<()>,
}

impl PromptCancellation {
  pub(super) fn new(requests: MemorySubscriber<()>) -> Self {
    Self { requests }
  }

  /// Resolves once the prompt is cancelled. Never resolves if the prompt store closes first.
  pub async fn requested(&mut self) {
    if self.requests.recv().await.is_none() {
      std::future::pending::<()>().await;
    }
  }
}
