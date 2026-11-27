use super::HandlerContext;
use crate::platform::repository;

/// Lists saved recipes, ordered by name.
pub async fn api_recipes_get(
  _req: uhttp::Request,
  res: uhttp::Response,
  HandlerContext { db, .. }: HandlerContext,
) -> uhttp::HandlerResult {
  let recipes = repository::list_recipes(&db).await?;
  res
    .status(200)
    .json(serde_json::json!({ "recipes": recipes }))
}
