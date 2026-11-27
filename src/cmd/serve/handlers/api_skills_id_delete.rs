use super::HandlerContext;
use crate::platform::skill_files;

pub async fn api_skills_id_delete(
  req: uhttp::Request,
  res: uhttp::Response,
  HandlerContext { skills_dir, .. }: HandlerContext,
) -> uhttp::HandlerResult {
  let Some(id) = req
    .params
    .get("id")
    .filter(|id| skill_files::is_valid_id(id))
  else {
    return res
      .status(400)
      .json(serde_json::json!({ "error": "invalid skill id" }));
  };

  if skill_files::delete(&skills_dir, id).await? {
    res.status(204).empty()
  } else {
    res
      .status(404)
      .json(serde_json::json!({ "error": format!("unknown skill {id}") }))
  }
}
