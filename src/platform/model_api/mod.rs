#[cfg(test)]
mod test;

use std::time::Duration;

use rig_core::completion::AssistantContent;
use rig_core::completion::CompletionRequest;
use rig_core::providers::anthropic;
use rig_core::providers::openai;

/// How long a model API may take to answer.
const TIMEOUT: Duration = Duration::from_secs(600);

/// Which HTTP API a model API speaks.
#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ModelApiKind {
  /// `OpenAI` Chat Completions.
  ChatCompletions,
  /// `OpenAI` Responses.
  Responses,
  /// Anthropic Messages.
  Messages,
}

/// A model API to send to, and how to reach it.
pub struct ModelApi<'a> {
  pub api: ModelApiKind,
  pub base_url: &'a str,
  pub api_key: Option<&'a str>,
}

/// The prompt to send and the model to answer it.
pub struct Request<'a> {
  pub model: &'a str,
  pub prompt: &'a str,
  pub system_prompt: Option<&'a str>,
  pub max_output_tokens: u64,
  pub temperature: Option<f64>,
  pub thinking_level: ThinkingLevel,
}

/// How much the model reasons before it answers.
#[derive(Debug, Clone, Copy)]
pub enum ThinkingLevel {
  Off,
  Low,
  Medium,
  High,
}

/// Why a model API call failed.
#[derive(Debug, thiserror::Error)]
pub enum ModelApiError {
  #[error("the model API did not answer in time")]
  Timeout,
  #[error("the request to the model API failed")]
  Request(#[source] Box<dyn std::error::Error + Send + Sync>),
  #[error("the model API answered without any text")]
  NoText,
  #[error("the max output tokens leave no room for the thinking budget")]
  MaxTokensOverflow,
}

/// Sends `request` to `api` and returns the text of the response.
pub async fn send(
  api: &ModelApi<'_>,
  request: &Request<'_>,
) -> Result<String, ModelApiError> {
  tokio::time::timeout(TIMEOUT, call(api, request))
    .await
    .map_err(|_| ModelApiError::Timeout)?
}

async fn call(
  api: &ModelApi<'_>,
  request: &Request<'_>,
) -> Result<String, ModelApiError> {
  let (max_tokens, params) = parameters(api.api, request)?;
  let mut prompt = CompletionRequest::new(request.prompt).max_tokens(max_tokens);
  if let Some(system_prompt) = request.system_prompt {
    prompt = prompt.preamble(system_prompt);
  }
  if let Some(temperature) = request.temperature {
    prompt = prompt.temperature(temperature);
  }
  if let Some(params) = params {
    prompt = prompt.additional_params(params);
  }
  let completion = match api.api {
    ModelApiKind::ChatCompletions => openai_client(api).chat(request.model).call(prompt).await,
    ModelApiKind::Responses => {
      openai_client(api)
        .responses(request.model)
        .call(prompt)
        .await
    }
    ModelApiKind::Messages => {
      anthropic_client(api)
        .completion(request.model)
        .call(prompt)
        .await
    }
  }
  .map_err(|error| ModelApiError::Request(Box::new(error)))?;
  let text = AssistantContent::concat_text(&completion.choice);
  if text.is_empty() {
    return Err(ModelApiError::NoText);
  }
  Ok(text)
}

fn openai_client(api: &ModelApi<'_>) -> openai::OpenAI {
  openai::OpenAIConfig::new(api.api_key.unwrap_or_default())
    .with_auth(openai::wire::Auth::OptionalBearer)
    .with_base_url(api.base_url)
    .client()
}

fn anthropic_client(api: &ModelApi<'_>) -> anthropic::Anthropic {
  let api_key = api.api_key.unwrap_or_default();
  // Anthropic's own dialect always sends `x-api-key`, so a keyless API takes the one Messages
  // dialect whose credential is optional.
  let dialect = if api_key.is_empty() {
    &anthropic::wire::OLLAMA
  } else {
    &anthropic::wire::ANTHROPIC
  };
  anthropic::AnthropicConfig::with_key(dialect, api_key)
    .with_base_url(api.base_url)
    .client()
}

/// The `max_tokens` to send, and the body fields the thinking level adds.
fn parameters(
  api: ModelApiKind,
  request: &Request<'_>,
) -> Result<(u64, Option<serde_json::Value>), ModelApiError> {
  let Some((effort, budget)) = reasoning(request.thinking_level) else {
    return Ok((request.max_output_tokens, None));
  };
  Ok(match api {
    ModelApiKind::ChatCompletions => (
      request.max_output_tokens,
      Some(serde_json::json!({ "reasoning_effort": effort })),
    ),
    ModelApiKind::Responses => (
      request.max_output_tokens,
      Some(serde_json::json!({ "reasoning": { "effort": effort } })),
    ),
    ModelApiKind::Messages => {
      // Anthropic rejects a `max_tokens` that does not exceed the thinking budget.
      let max_tokens = request
        .max_output_tokens
        .checked_add(budget)
        .ok_or(ModelApiError::MaxTokensOverflow)?;
      (
        max_tokens,
        Some(serde_json::json!({
          "thinking": { "type": "enabled", "budget_tokens": budget },
        })),
      )
    }
  })
}

/// The effort a level asks for, and the token budget Anthropic's thinking takes for it.
fn reasoning(level: ThinkingLevel) -> Option<(&'static str, u64)> {
  match level {
    ThinkingLevel::Off => None,
    ThinkingLevel::Low => Some(("low", 1024)),
    ThinkingLevel::Medium => Some(("medium", 4096)),
    ThinkingLevel::High => Some(("high", 16_384)),
  }
}
