use std::collections::HashMap;

use super::HandlerContext;
use super::api_prompts_post::PromptRequest;
use super::api_prompts_post::SkillReference;
use super::api_prompts_post::SystemPromptReference;
use super::api_prompts_post::ThinkingLevel;
use super::api_prompts_post::start_prompt;
use crate::platform::repository;
use crate::platform::repository::RecipeSkill;
use crate::platform::repository::RecipeSystemPrompt;

#[derive(Default, serde::Deserialize)]
struct RunRequest {
  /// Replaces the recipe's prompt for this run.
  prompt: Option<String>,
  metadata: Option<HashMap<String, String>>,
  /// Running prompts with the same key are cancelled when this one starts.
  concurrency_key: Option<String>,
}

/// Starts a prompt run from the recipe and responds with the run's id. The body is optional.
pub async fn api_recipes_id_run_post(
  mut req: uhttp::Request,
  res: uhttp::Response,
  ctx: HandlerContext,
) -> uhttp::HandlerResult {
  let Some(id) = req
    .params
    .get("id")
    .filter(|id| uuid::Uuid::parse_str(id).is_ok())
  else {
    return res
      .status(400)
      .json(serde_json::json!({ "error": "id is not a UUID" }));
  };
  let body = match uhttp::body::utf8(&mut req.body).await {
    Ok(body) => body,
    Err(error) => {
      return res
        .status(400)
        .json(serde_json::json!({ "error": format!("invalid request body: {error}") }));
    }
  };
  let run = if body.trim().is_empty() {
    RunRequest::default()
  } else {
    match serde_json::from_str::<RunRequest>(&body) {
      Ok(run) => run,
      Err(error) => {
        return res
          .status(400)
          .json(serde_json::json!({ "error": format!("invalid request body: {error}") }));
      }
    }
  };

  let Some(recipe) = repository::get_recipe(&ctx.db, id).await? else {
    return res
      .status(404)
      .json(serde_json::json!({ "error": format!("unknown recipe {id}") }));
  };
  let thinking_level = match recipe
    .thinking_level
    .map(|level| serde_json::from_value::<ThinkingLevel>(serde_json::Value::String(level)))
    .transpose()
  {
    Ok(thinking_level) => thinking_level,
    Err(error) => {
      return res
        .status(400)
        .json(serde_json::json!({ "error": format!("unsupported thinking level: {error}") }));
    }
  };

  let request = PromptRequest {
    title: Some(recipe.name),
    system_prompt: recipe
      .system_prompt
      .map(|system_prompt| match system_prompt {
        RecipeSystemPrompt::Inline { content } => SystemPromptReference::Inline { content },
        RecipeSystemPrompt::Saved { id } => SystemPromptReference::Saved { id },
      }),
    system_prompt_try_replace: recipe.system_prompt_try_replace,
    prompt: run.prompt.unwrap_or(recipe.prompt),
    harness: recipe.harness,
    model: recipe.model,
    thinking_level,
    skills: recipe
      .skills
      .into_iter()
      .map(|skill| match skill {
        RecipeSkill::Inline { name, files } => SkillReference::Inline { name, files },
        RecipeSkill::Saved { id } => SkillReference::Saved { id },
      })
      .collect(),
    metadata: run.metadata,
    concurrency_key: run.concurrency_key,
    system_prompt_content: None,
    skill_contents: Vec::new(),
    workspace: None,
  };
  start_prompt(res, ctx, request).await
}
