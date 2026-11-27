use super::HandlerContext;
use crate::platform::skill_files;

/// Lists saved skills with their files, ordered by name.
pub async fn api_skills_get(
  _req: uhttp::Request,
  res: uhttp::Response,
  HandlerContext { skills_dir, .. }: HandlerContext,
) -> uhttp::HandlerResult {
  let skills = skill_files::list(&skills_dir).await?;
  res
    .status(200)
    .json(serde_json::json!({ "skills": skills }))
}
