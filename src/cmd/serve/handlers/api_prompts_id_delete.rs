use super::HandlerContext;
use crate::platform::prompt_stream::RemoveOutcome;
use crate::platform::repository;

/// Deletes a finished prompt from the history and from memory. A running prompt is refused.
pub async fn api_prompts_id_delete(
  req: uhttp::Request,
  res: uhttp::Response,
  HandlerContext { prompts, db, .. }: HandlerContext,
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

  let removed = match prompts.remove(id).await? {
    RemoveOutcome::Running => {
      return res
        .status(409)
        .json(serde_json::json!({ "error": format!("prompt {id} is still running") }));
    }
    RemoveOutcome::Removed => true,
    RemoveOutcome::NotFound => false,
  };
  let deleted = repository::delete_prompt_run(&db, id).await?;

  if removed || deleted {
    res.status(204).empty()
  } else {
    res
      .status(404)
      .json(serde_json::json!({ "error": format!("unknown prompt {id}") }))
  }
}
