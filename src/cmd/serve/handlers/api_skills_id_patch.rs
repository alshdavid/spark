use std::collections::BTreeMap;

use super::HandlerContext;
use crate::platform::skill;
use crate::platform::skill::Skill;
use crate::platform::skill_files;
use crate::platform::skill_files::SavedSkill;

#[derive(serde::Deserialize)]
struct SkillPatch {
  name: Option<String>,
  /// Replaces every file of the skill.
  files: Option<BTreeMap<String, String>>,
}

/// Replaces the fields present in the body, validates the result and returns the updated skill.
pub async fn api_skills_id_patch(
  mut req: uhttp::Request,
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
  let patch = match uhttp::body::json::<SkillPatch>(&mut req.body).await {
    Ok(patch) => patch,
    Err(error) => {
      return res
        .status(400)
        .json(serde_json::json!({ "error": format!("invalid request body: {error}") }));
    }
  };

  let Some(saved) = skill_files::get(&skills_dir, id).await? else {
    return not_found(res, id);
  };
  let updated = Skill {
    name: patch.name.unwrap_or(saved.name),
    files: patch.files.unwrap_or(saved.files),
  };
  if let Err(error) = skill::validate(std::slice::from_ref(&updated)) {
    return res
      .status(400)
      .json(serde_json::json!({ "error": error.to_string() }));
  }

  if !skill_files::update(&skills_dir, id, &updated).await? {
    return not_found(res, id);
  }
  res.status(200).json(SavedSkill {
    id: saved.id,
    name: updated.name,
    files: updated.files,
  })
}

fn not_found(
  res: uhttp::Response,
  id: &str,
) -> uhttp::HandlerResult {
  res
    .status(404)
    .json(serde_json::json!({ "error": format!("unknown skill {id}") }))
}
