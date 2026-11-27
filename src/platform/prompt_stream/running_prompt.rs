use std::collections::HashMap;

/// A prompt that was created and has not finished yet. `started_at` is milliseconds since the Unix
/// epoch.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RunningPrompt {
  pub id: String,
  pub title: Option<String>,
  pub harness: String,
  pub model: Option<String>,
  pub thinking_level: Option<String>,
  pub system_prompt: Option<String>,
  pub system_prompt_try_replace: bool,
  pub prompt: String,
  pub metadata: Option<HashMap<String, String>>,
  /// Running prompts with the same key are cancelled when this one is created.
  pub concurrency_key: Option<String>,
  pub started_at: i64,
}
