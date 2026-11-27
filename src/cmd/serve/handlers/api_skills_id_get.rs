use super::HandlerContext;
use crate::platform::skill_files;

pub async fn api_skills_id_get(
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

  match skill_files::get(&skills_dir, id).await? {
    Some(skill) => res.status(200).json(skill),
    None => res
      .status(404)
      .json(serde_json::json!({ "error": format!("unknown skill {id}") })),
  }
}
