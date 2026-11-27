use std::collections::HashMap;

use anyhow::Context;

use super::config::ActionConfig;
use crate::platform::skill::Skill;

#[derive(serde::Serialize)]
struct PromptRequest<'a> {
  title: &'a str,
  harness: &'a str,
  model: Option<&'a str>,
  thinking_level: Option<&'a str>,
  system_prompt: SystemPrompt<'a>,
  prompt: &'a str,
  skills: &'a [Skill],
}

#[derive(serde::Serialize)]
struct SystemPrompt<'a> {
  content: &'a str,
}

#[derive(serde::Deserialize)]
struct PromptCreated {
  id: String,
}

/// Starts a prompt on the spark server at `spark_url`, run as `action` configures, and returns
/// its id. The `harness`, `model` and `effort` entries of `commands` override `action`.
#[expect(
  clippy::too_many_arguments,
  reason = "each argument is a distinct field of the prompt request"
)]
pub async fn start_prompt(
  http: &reqwest::Client,
  spark_url: &str,
  action: &ActionConfig,
  title: &str,
  system_prompt: &str,
  prompt: &str,
  skills: &[Skill],
  commands: &HashMap<String, String>,
) -> anyhow::Result<String> {
  let command = |key: &str| {
    commands
      .get(key)
      .map(String::as_str)
      .filter(|value| !value.is_empty())
  };
  let url = format!("{}/api/prompts", spark_url.trim_end_matches('/'));
  let response = http
    .post(&url)
    .json(&PromptRequest {
      title,
      harness: command("harness").unwrap_or(&action.harness),
      model: command("model").or(action.model.as_deref()),
      thinking_level: command("effort").or(action.effort.as_deref()),
      system_prompt: SystemPrompt {
        content: system_prompt,
      },
      prompt,
      skills,
    })
    .send()
    .await
    .with_context(|| format!("starting prompt on {url}"))?;

  let status = response.status();
  if !status.is_success() {
    let body = response
      .text()
      .await
      .with_context(|| format!("reading {status} response from {url}"))?;
    anyhow::bail!("{url} refused the prompt with {status}: {body}");
  }
  let created: PromptCreated = response
    .json()
    .await
    .with_context(|| format!("reading response from {url}"))?;
  Ok(created.id)
}
