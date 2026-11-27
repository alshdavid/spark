use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;

use super::HandlerContext;
use crate::cmd::serve::config::HarnessKind;
use crate::platform::harnesses::pi;
use crate::platform::harnesses::pi::PiError;
use crate::platform::harnesses::pi::PiOptions;
use crate::platform::harnesses::pi::PiProcess;

const PI_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(serde::Serialize)]
struct Harness<'a> {
  name: &'a str,
  kind: HarnessKind,
  models: Vec<Model>,
}

/// Fields other than `id`, `name` and `thinking_levels` are only known for harnesses that report
/// them, such as `pi`.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Model {
  id: String,
  name: String,
  #[serde(skip_serializing_if = "Option::is_none")]
  api: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  provider: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  base_url: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  reasoning: Option<bool>,
  #[serde(skip_serializing_if = "Option::is_none")]
  input: Option<Vec<String>>,
  #[serde(skip_serializing_if = "Option::is_none")]
  context_window: Option<u64>,
  #[serde(skip_serializing_if = "Option::is_none")]
  max_tokens: Option<u64>,
  thinking_levels: Vec<ThinkingLevel>,
}

#[derive(Clone, Copy, serde::Serialize)]
#[serde(rename_all = "lowercase")]
enum ThinkingLevel {
  Off,
  Minimal,
  Low,
  Medium,
  High,
  Xhigh,
  Max,
}

impl From<pi::ThinkingLevel> for ThinkingLevel {
  fn from(level: pi::ThinkingLevel) -> Self {
    match level {
      pi::ThinkingLevel::Off => Self::Off,
      pi::ThinkingLevel::Minimal => Self::Minimal,
      pi::ThinkingLevel::Low => Self::Low,
      pi::ThinkingLevel::Medium => Self::Medium,
      pi::ThinkingLevel::High => Self::High,
      pi::ThinkingLevel::Xhigh => Self::Xhigh,
      pi::ThinkingLevel::Max => Self::Max,
    }
  }
}

pub async fn api_harnesses_get(
  _req: uhttp::Request,
  res: uhttp::Response,
  HandlerContext { config, .. }: HandlerContext,
) -> uhttp::HandlerResult {
  let config = Arc::clone(&config.read());
  let mut harnesses = Vec::new();
  for harness in &config.config.harnesses {
    let models = match harness.kind {
      HarnessKind::Pi => tokio::time::timeout(PI_TIMEOUT, pi_models(&harness.bin))
        .await
        .with_context(|| format!("timed out listing models for harness {}", harness.name))?
        .with_context(|| format!("listing models for harness {}", harness.name))?,
      HarnessKind::Claude => configured_models(&harness.models, &CLAUDE_THINKING_LEVELS),
      HarnessKind::Codex => configured_models(&harness.models, &CODEX_THINKING_LEVELS),
      HarnessKind::Acp | HarnessKind::Opencode => Vec::new(),
    };
    harnesses.push(Harness {
      name: &harness.name,
      kind: harness.kind,
      models,
    });
  }
  res
    .status(200)
    .json(serde_json::json!({ "harnesses": harnesses }))
}

async fn pi_models(bin: &Path) -> Result<Vec<Model>, PiError> {
  let pi = PiProcess::spawn(bin, &PiOptions::default())?;
  let models: Vec<pi::Model> = pi.get_available_models().await?;
  let mut harness_models = Vec::with_capacity(models.len());
  for model in models {
    // Thinking levels are only reported for the selected model.
    pi.set_model(&model.provider, &model.id).await?;
    let thinking_levels = pi.get_available_thinking_levels().await?;
    harness_models.push(Model {
      id: model.id,
      name: model.name,
      api: Some(model.api),
      provider: Some(model.provider),
      base_url: Some(model.base_url),
      reasoning: Some(model.reasoning),
      input: Some(model.input),
      context_window: Some(model.context_window),
      max_tokens: Some(model.max_tokens),
      thinking_levels: thinking_levels
        .into_iter()
        .map(ThinkingLevel::from)
        .collect(),
    });
  }
  Ok(harness_models)
}

const CLAUDE_THINKING_LEVELS: [ThinkingLevel; 5] = [
  ThinkingLevel::Low,
  ThinkingLevel::Medium,
  ThinkingLevel::High,
  ThinkingLevel::Xhigh,
  ThinkingLevel::Max,
];

const CODEX_THINKING_LEVELS: [ThinkingLevel; 6] = [
  ThinkingLevel::Minimal,
  ThinkingLevel::Low,
  ThinkingLevel::Medium,
  ThinkingLevel::High,
  ThinkingLevel::Xhigh,
  ThinkingLevel::Max,
];

/// For harnesses that cannot list their models, the models come from the config. Every model
/// takes every one of `thinking_levels`.
fn configured_models(
  models: &[String],
  thinking_levels: &[ThinkingLevel],
) -> Vec<Model> {
  models
    .iter()
    .map(|model| Model {
      id: model.clone(),
      name: model.clone(),
      api: None,
      provider: None,
      base_url: None,
      reasoning: None,
      input: None,
      context_window: None,
      max_tokens: None,
      thinking_levels: thinking_levels.to_vec(),
    })
    .collect()
}
