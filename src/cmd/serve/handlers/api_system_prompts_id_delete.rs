use super::HandlerContext;
use crate::platform::system_prompt_files;

pub async fn api_system_prompts_id_delete(
  req: uhttp::Request,
  res: uhttp::Response,
  HandlerContext {
    system_prompts_dir, ..
  }: HandlerContext,
) -> uhttp::HandlerResult {
  let Some(id) = req
    .params
    .get("id")
    .filter(|id| system_prompt_files::is_valid_id(id))
  else {
    return res
      .status(400)
      .json(serde_json::json!({ "error": "invalid system prompt id" }));
  };

  if system_prompt_files::delete(&system_prompts_dir, id).await? {
    res.status(204).empty()
  } else {
    res
      .status(404)
      .json(serde_json::json!({ "error": format!("unknown system prompt {id}") }))
  }
}
