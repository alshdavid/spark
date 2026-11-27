use std::collections::HashMap;
use std::sync::Arc;

use parking_lot::Mutex;
use tokio_util::sync::CancellationToken;

/// The run holding each concurrency key of each workflow. Clones share the claims.
#[derive(Clone, Default)]
pub struct ConcurrencyKeys {
  claims: Arc<Mutex<HashMap<(String, String), Entry>>>,
}

struct Entry {
  run_id: String,
  cancel: CancellationToken,
  stopped: CancellationToken,
}

impl ConcurrencyKeys {
  /// Gives `key` of `workflow_id` to run `run_id`, and cancels the run that held it.
  pub fn claim(
    &self,
    workflow_id: &str,
    key: &str,
    run_id: &str,
  ) -> Claim {
    let cancel = CancellationToken::new();
    let stopped = CancellationToken::new();
    let previous = self
      .claims
      .lock()
      .insert(
        (workflow_id.to_owned(), key.to_owned()),
        Entry {
          run_id: run_id.to_owned(),
          cancel: cancel.clone(),
          stopped: stopped.clone(),
        },
      )
      .map(|old| {
        old.cancel.cancel();
        (old.run_id, old.stopped)
      });
    Claim {
      keys: self.clone(),
      workflow_id: workflow_id.to_owned(),
      key: key.to_owned(),
      run_id: run_id.to_owned(),
      cancel,
      stopped,
      previous,
    }
  }
}

/// A run's hold on a concurrency key. Dropping it releases the key, unless a later run has taken
/// it, and lets the run that replaced this one start.
pub struct Claim {
  keys: ConcurrencyKeys,
  workflow_id: String,
  key: String,
  run_id: String,
  cancel: CancellationToken,
  stopped: CancellationToken,
  previous: Option<(String, CancellationToken)>,
}

impl Claim {
  /// Cancelled when a later run claims the key.
  pub fn cancel(&self) -> &CancellationToken {
    &self.cancel
  }

  /// The id of the run this claim replaced, if any.
  pub fn previous(&self) -> Option<&str> {
    self.previous.as_ref().map(|(run_id, _)| run_id.as_str())
  }

  /// Waits until the run this claim replaced has dropped its claim. Returns at once when there
  /// was none.
  pub async fn previous_stopped(&self) {
    if let Some((_, stopped)) = &self.previous {
      stopped.cancelled().await;
    }
  }
}

impl Drop for Claim {
  fn drop(&mut self) {
    let key = (self.workflow_id.clone(), self.key.clone());
    let mut claims = self.keys.claims.lock();
    if matches!(claims.get(&key), Some(entry) if entry.run_id == self.run_id) {
      claims.remove(&key);
    }
    drop(claims);
    self.stopped.cancel();
  }
}
