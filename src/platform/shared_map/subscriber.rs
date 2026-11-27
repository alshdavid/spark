//! A live feed of messages published to one topic.

use std::marker::PhantomData;
use std::sync::Weak;

use anyhow::Result;
use serde::de::DeserializeOwned;
use tokio::sync::mpsc::UnboundedReceiver;

use super::codec::decode;
use super::shared_map_memory::MapState;

/// A live feed of messages published to one topic of a shared map.
///
/// Cheap to hold: a subscriber is a channel and nothing more, so one per
/// streaming client is fine. Dropping it unsubscribes.
///
/// Messages published while nothing was subscribed are not replayed here; the
/// feed starts empty and carries only what arrives from now on.
pub struct MemorySubscriber<M> {
  // Weak on purpose: a subscriber must not keep the map alive. When the last
  // handle to the map drops, the map's listeners drop with it and the feed
  // ends, which is what `recv` returning `None` reports.
  state: Weak<MapState>,
  topic: String,
  id: u64,
  rx: UnboundedReceiver<Vec<u8>>,
  // `fn() -> M` rather than `M`, so a subscriber is `Send`/`Sync` whatever
  // the message type is: it hands out `M` values but never holds one.
  marker: PhantomData<fn() -> M>,
}

impl<M: DeserializeOwned> MemorySubscriber<M> {
  pub(super) fn new(
    state: Weak<MapState>,
    topic: String,
    id: u64,
    rx: UnboundedReceiver<Vec<u8>>,
  ) -> Self {
    Self {
      state,
      topic,
      id,
      rx,
      marker: PhantomData,
    }
  }

  /// The next message, or `None` once the map it came from is closed.
  ///
  /// A payload that does not decode into `M` is an error rather than the end
  /// of the feed, so one publisher sending the wrong shape does not silently
  /// kill a listener that is otherwise healthy.
  pub async fn recv(&mut self) -> Option<Result<M>> {
    let payload = self.rx.recv().await?;
    Some(decode(&self.topic, &payload))
  }

  /// The topic this subscriber was opened for.
  #[cfg_attr(not(test), expect(dead_code, reason = "no caller outside tests yet"))]
  pub fn topic(&self) -> &str {
    &self.topic
  }
}

impl<M> Drop for MemorySubscriber<M> {
  fn drop(&mut self) {
    // Gone already means the map went first, taking the listener with it.
    if let Some(state) = self.state.upgrade() {
      state.unsubscribe(&self.topic, self.id);
    }
  }
}
