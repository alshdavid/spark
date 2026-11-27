use std::collections::BTreeMap;
use std::sync::Arc;

use super::HandlerContext;
use crate::cmd::serve::config::Config;
use crate::platform::repository;
use crate::platform::repository::Recipe;
use crate::platform::repository::RecipeSkill;
use crate::platform::repository::RecipeSystemPrompt;
use crate::platform::skill;
use crate::platform::skill::Skill;
use crate::platform::skill_files;
use crate::platform::system_prompt_files;

#[derive(serde::Deserialize)]
struct RecipeRequest {
  name: String,
  prompt: String,
  // Corresponds to the harness name in the config file.
  harness: String,
  model: Option<String>,
  thinking_level: Option<String>,
  system_prompt: Option<SystemPromptReference>,
  #[serde(default)]
  system_prompt_try_replace: bool,
  #[serde(default)]
  skills: Vec<SkillReference>,
}

/// A system prompt given inline as `{ "content": "..." }`, or a saved one as `{ "id": "..." }`.
#[derive(serde::Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum SystemPromptReference {
  Inline { content: String },
  Saved { id: String },
}

/// A skill given inline as `{ "name": "...", "files": { ... } }`, or a saved one as
/// `{ "id": "..." }`.
#[derive(serde::Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum SkillReference {
  Inline {
    name: String,
    files: BTreeMap<String, String>,
  },
  Saved {
    id: String,
  },
}

/// Validates the body, replaces every field of the recipe with it and returns the updated recipe.
pub async fn api_recipes_id_patch(
  mut req: uhttp::Request,
  res: uhttp::Response,
  HandlerContext {
    db,
    config,
    skills_dir,
    system_prompts_dir,
    ..
  }: HandlerContext,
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
  let request = match uhttp::body::json::<RecipeRequest>(&mut req.body).await {
    Ok(request) => request,
    Err(error) => {
      return res
        .status(400)
        .json(serde_json::json!({ "error": format!("invalid request body: {error}") }));
    }
  };

  let recipe = into_recipe(id.to_owned(), request);
  let config = Arc::clone(&config.read());
  if let Err(error) = check(&skills_dir, &system_prompts_dir, &config.config, &recipe).await? {
    return res.status(400).json(serde_json::json!({ "error": error }));
  }

  if !repository::update_recipe(&db, &recipe).await? {
    return res
      .status(404)
      .json(serde_json::json!({ "error": format!("unknown recipe {id}") }));
  }
  res.status(200).json(recipe)
}

fn into_recipe(
  id: String,
  request: RecipeRequest,
) -> Recipe {
  Recipe {
    id,
    name: request.name,
    prompt: request.prompt,
    harness: request.harness,
    model: request.model,
    thinking_level: request.thinking_level,
    system_prompt: request.system_prompt.map(|reference| match reference {
      SystemPromptReference::Inline { content } => RecipeSystemPrompt::Inline { content },
      SystemPromptReference::Saved { id } => RecipeSystemPrompt::Saved { id },
    }),
    system_prompt_try_replace: request.system_prompt_try_replace,
    skills: request
      .skills
      .into_iter()
      .map(|reference| match reference {
        SkillReference::Inline { name, files } => RecipeSkill::Inline { name, files },
        SkillReference::Saved { id } => RecipeSkill::Saved { id },
      })
      .collect(),
  }
}

/// Checks that the recipe's harness and the saved system prompt and skills it refers to exist, and
/// that its skills are valid. The inner error says why the recipe is invalid.
async fn check(
  skills_dir: &std::path::Path,
  system_prompts_dir: &std::path::Path,
  config: &Config,
  recipe: &Recipe,
) -> anyhow::Result<Result<(), String>> {
  if !config
    .harnesses
    .iter()
    .any(|harness| harness.name == recipe.harness)
  {
    return Ok(Err(format!("unknown harness {}", recipe.harness)));
  }
  if let Some(RecipeSystemPrompt::Saved { id }) = &recipe.system_prompt
    && system_prompt_files::get(system_prompts_dir, id)
      .await?
      .is_none()
  {
    return Ok(Err(format!("unknown system prompt {id}")));
  }
  let mut skills = Vec::with_capacity(recipe.skills.len());
  for reference in &recipe.skills {
    let skill = match reference {
      RecipeSkill::Inline { name, files } => Skill {
        name: name.clone(),
        files: files.clone(),
      },
      RecipeSkill::Saved { id } => {
        let Some(saved) = skill_files::get(skills_dir, id).await? else {
          return Ok(Err(format!("unknown skill {id}")));
        };
        Skill {
          name: saved.name,
          files: saved.files,
        }
      }
    };
    skills.push(skill);
  }
  Ok(skill::validate(&skills).map_err(|error| error.to_string()))
}
