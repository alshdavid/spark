use super::HandlerContext;
use crate::platform::repository;

pub async fn api_recipes_id_get(
  req: uhttp::Request,
  res: uhttp::Response,
  HandlerContext { db, .. }: HandlerContext,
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

  match repository::get_recipe(&db, id).await? {
    Some(recipe) => res.status(200).json(recipe),
    None => res
      .status(404)
      .json(serde_json::json!({ "error": format!("unknown recipe {id}") })),
  }
}
