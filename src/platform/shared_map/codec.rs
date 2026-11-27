//! How every backend turns values into stored bytes.
//!
//! Shared rather than per-backend so that a value written through one backend
//! reads back the same way through another, and so that a mistyped read fails
//! with the same message whichever one is in use.

use anyhow::Context;
use anyhow::Result;
use serde::Serialize;
use serde::de::DeserializeOwned;

pub(crate) fn encode<V>(
  key: &str,
  value: &V,
) -> Result<Vec<u8>>
where
  V: Serialize + ?Sized,
{
  serde_json::to_vec(value).with_context(|| format!("could not serialize value for {key:?}"))
}

pub(crate) fn decode<V: DeserializeOwned>(
  key: &str,
  bytes: &[u8],
) -> Result<V> {
  serde_json::from_slice(bytes).with_context(|| {
    format!(
      "value at key {key:?} is not a valid {}",
      std::any::type_name::<V>()
    )
  })
}
