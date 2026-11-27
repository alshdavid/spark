use super::HandlerContext;
use crate::platform::skill;
use crate::platform::skill::Skill;
use crate::platform::skill_files;
use crate::platform::skill_files::SavedSkill;

/// Validates and saves a new skill, then returns it.
pub async fn api_skills_post(
  mut req: uhttp::Request,
  res: uhttp::Response,
  HandlerContext { skills_dir, .. }: HandlerContext,
) -> uhttp::HandlerResult {
  let request = match uhttp::body::json::<Skill>(&mut req.body).await {
    Ok(request) => request,
    Err(error) => {
      return res
        .status(400)
        .json(serde_json::json!({ "error": format!("invalid request body: {error}") }));
    }
  };
  if let Err(error) = skill::validate(std::slice::from_ref(&request)) {
    return res
      .status(400)
      .json(serde_json::json!({ "error": error.to_string() }));
  }

  let id = uuid::Uuid::new_v4().to_string();
  skill_files::create(&skills_dir, &id, &request).await?;
  res.status(201).json(SavedSkill {
    id,
    name: request.name,
    files: request.files,
  })
}
