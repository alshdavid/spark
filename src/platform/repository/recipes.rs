use std::collections::BTreeMap;

use sqlx::Row;
use sqlx::SqlitePool;
use sqlx::sqlite::SqliteRow;

use super::RepositoryError;

/// A saved, preconfigured prompt.
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub struct Recipe {
  pub id: String,
  pub name: String,
  pub prompt: String,
  /// Name of a harness in the config file.
  pub harness: String,
  pub model: Option<String>,
  /// Kept as given, since vendors name their thinking levels differently.
  pub thinking_level: Option<String>,
  pub system_prompt: Option<RecipeSystemPrompt>,
  pub system_prompt_try_replace: bool,
  pub skills: Vec<RecipeSkill>,
}

/// A recipe's system prompt: its content, or the id of a saved system prompt.
#[derive(Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum RecipeSystemPrompt {
  Inline { content: String },
  Saved { id: String },
}

/// A recipe's skill: its name and files, or the id of a saved skill.
#[derive(Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum RecipeSkill {
  Inline {
    name: String,
    files: BTreeMap<String, String>,
  },
  Saved {
    id: String,
  },
}

pub(super) async fn migrate(pool: &SqlitePool) -> Result<(), RepositoryError> {
  sqlx::query(
    "CREATE TABLE IF NOT EXISTS recipes (
      id TEXT PRIMARY KEY NOT NULL,
      name TEXT NOT NULL,
      prompt TEXT NOT NULL,
      harness TEXT NOT NULL,
      model TEXT,
      thinking_level TEXT,
      system_prompt TEXT,
      system_prompt_try_replace INTEGER NOT NULL,
      skills TEXT NOT NULL
    )",
  )
  .execute(pool)
  .await
  .map_err(RepositoryError::Migrate)?;
  Ok(())
}

/// Saves a recipe. Fails if one with its id is already saved.
pub async fn insert_recipe(
  pool: &SqlitePool,
  recipe: &Recipe,
) -> Result<(), RepositoryError> {
  let (system_prompt, skills) = encode(recipe)?;
  sqlx::query(
    "INSERT INTO recipes
    (id, name, prompt, harness, model, thinking_level, system_prompt, system_prompt_try_replace, skills)
    VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
  )
  .bind(&recipe.id)
  .bind(&recipe.name)
  .bind(&recipe.prompt)
  .bind(&recipe.harness)
  .bind(&recipe.model)
  .bind(&recipe.thinking_level)
  .bind(system_prompt)
  .bind(recipe.system_prompt_try_replace)
  .bind(skills)
  .execute(pool)
  .await
  .map_err(RepositoryError::InsertRecipe)?;
  Ok(())
}

/// Every saved recipe, ordered by name.
pub async fn list_recipes(pool: &SqlitePool) -> Result<Vec<Recipe>, RepositoryError> {
  let rows = sqlx::query(
    "SELECT id, name, prompt, harness, model, thinking_level, system_prompt, system_prompt_try_replace, skills
    FROM recipes ORDER BY name, id",
  )
  .fetch_all(pool)
  .await
  .map_err(RepositoryError::ListRecipes)?;
  let mut recipes = Vec::with_capacity(rows.len());
  for row in &rows {
    recipes.push(from_row(row, RepositoryError::ListRecipes)?);
  }
  Ok(recipes)
}

/// Recipe `id`, or `None` if it is not saved.
pub async fn get_recipe(
  pool: &SqlitePool,
  id: &str,
) -> Result<Option<Recipe>, RepositoryError> {
  let row = sqlx::query(
    "SELECT id, name, prompt, harness, model, thinking_level, system_prompt, system_prompt_try_replace, skills
    FROM recipes WHERE id = ?",
  )
  .bind(id)
  .fetch_optional(pool)
  .await
  .map_err(RepositoryError::GetRecipe)?;
  row
    .as_ref()
    .map(|row| from_row(row, RepositoryError::GetRecipe))
    .transpose()
}

/// Replaces every field of the recipe with its id. Returns whether it was saved.
pub async fn update_recipe(
  pool: &SqlitePool,
  recipe: &Recipe,
) -> Result<bool, RepositoryError> {
  let (system_prompt, skills) = encode(recipe)?;
  let result = sqlx::query(
    "UPDATE recipes
    SET name = ?, prompt = ?, harness = ?, model = ?, thinking_level = ?, system_prompt = ?,
      system_prompt_try_replace = ?, skills = ?
    WHERE id = ?",
  )
  .bind(&recipe.name)
  .bind(&recipe.prompt)
  .bind(&recipe.harness)
  .bind(&recipe.model)
  .bind(&recipe.thinking_level)
  .bind(system_prompt)
  .bind(recipe.system_prompt_try_replace)
  .bind(skills)
  .bind(&recipe.id)
  .execute(pool)
  .await
  .map_err(RepositoryError::UpdateRecipe)?;
  Ok(result.rows_affected() > 0)
}

/// Deletes recipe `id`. Returns whether it was saved.
pub async fn delete_recipe(
  pool: &SqlitePool,
  id: &str,
) -> Result<bool, RepositoryError> {
  let result = sqlx::query("DELETE FROM recipes WHERE id = ?")
    .bind(id)
    .execute(pool)
    .await
    .map_err(RepositoryError::DeleteRecipe)?;
  Ok(result.rows_affected() > 0)
}

/// The recipe's system prompt and skills as JSON.
fn encode(recipe: &Recipe) -> Result<(Option<String>, String), RepositoryError> {
  let system_prompt = recipe
    .system_prompt
    .as_ref()
    .map(serde_json::to_string)
    .transpose()
    .map_err(RepositoryError::EncodeRecipe)?;
  let skills = serde_json::to_string(&recipe.skills).map_err(RepositoryError::EncodeRecipe)?;
  Ok((system_prompt, skills))
}

fn from_row(
  row: &SqliteRow,
  query_error: fn(sqlx::Error) -> RepositoryError,
) -> Result<Recipe, RepositoryError> {
  let system_prompt: Option<String> = row.try_get("system_prompt").map_err(query_error)?;
  let skills: String = row.try_get("skills").map_err(query_error)?;
  Ok(Recipe {
    id: row.try_get("id").map_err(query_error)?,
    name: row.try_get("name").map_err(query_error)?,
    prompt: row.try_get("prompt").map_err(query_error)?,
    harness: row.try_get("harness").map_err(query_error)?,
    model: row.try_get("model").map_err(query_error)?,
    thinking_level: row.try_get("thinking_level").map_err(query_error)?,
    system_prompt: system_prompt
      .as_deref()
      .map(serde_json::from_str)
      .transpose()
      .map_err(RepositoryError::DecodeRecipe)?,
    system_prompt_try_replace: row
      .try_get("system_prompt_try_replace")
      .map_err(query_error)?,
    skills: serde_json::from_str(&skills).map_err(RepositoryError::DecodeRecipe)?,
  })
}
