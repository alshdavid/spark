use std::collections::HashMap;
use std::sync::Arc;

use parking_lot::Mutex;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::sync::mpsc::UnboundedSender;
use tokio::sync::mpsc::unbounded_channel;
use uuid::Uuid;

type Senders = Arc<Mutex<Option<HashMap<Uuid, UnboundedSender<Vec<u8>>>>>>;

/// Broadcasts to every live [`ContainerReceiver`] until [`close`](Self::close)d.
#[derive(Clone)]
pub(crate) struct ProcessListeners(Senders);

impl ProcessListeners {
  pub(crate) fn new() -> Self {
    Self(Arc::new(Mutex::new(Some(HashMap::new()))))
  }

  pub(crate) fn subscribe(&self) -> ContainerReceiver {
    let (tx, rx) = unbounded_channel();
    let id = Uuid::new_v4();
    if let Some(senders) = self.0.lock().as_mut() {
      senders.insert(id, tx);
    }
    ContainerReceiver {
      id,
      rx,
      listeners: self.clone(),
    }
  }

  pub(crate) fn broadcast(
    &self,
    data: &[u8],
  ) {
    if let Some(senders) = self.0.lock().as_mut() {
      senders.retain(|_, tx| tx.send(data.to_vec()).is_ok());
    }
  }

  pub(crate) fn close(&self) {
    *self.0.lock() = None;
  }

  fn remove(
    &self,
    id: &Uuid,
  ) {
    if let Some(senders) = self.0.lock().as_mut() {
      senders.remove(id);
    }
  }
}

pub struct ContainerReceiver {
  id: Uuid,
  rx: UnboundedReceiver<Vec<u8>>,
  listeners: ProcessListeners,
}

impl ContainerReceiver {
  pub async fn recv(&mut self) -> Option<Vec<u8>> {
    self.rx.recv().await
  }

  #[expect(dead_code, reason = "not used by a cmd yet")]
  pub fn blocking_recv(&mut self) -> Option<Vec<u8>> {
    self.rx.blocking_recv()
  }
}

impl Drop for ContainerReceiver {
  fn drop(&mut self) {
    self.listeners.remove(&self.id);
  }
}
