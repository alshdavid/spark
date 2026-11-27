use super::HandlerContext;
use crate::platform::system_prompt_files;

#[derive(serde::Deserialize)]
struct SystemPromptPatch {
  name: Option<String>,
  content: Option<String>,
}

/// Replaces the fields present in the body and returns the updated system prompt.
pub async fn api_system_prompts_id_patch(
  mut req: uhttp::Request,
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
  let patch = match uhttp::body::json::<SystemPromptPatch>(&mut req.body).await {
    Ok(patch) => patch,
    Err(error) => {
      return res
        .status(400)
        .json(serde_json::json!({ "error": format!("invalid request body: {error}") }));
    }
  };

  match system_prompt_files::update(
    &system_prompts_dir,
    id,
    patch.name.as_deref(),
    patch.content.as_deref(),
  )
  .await?
  {
    Some(system_prompt) => res.status(200).json(system_prompt),
    None => res
      .status(404)
      .json(serde_json::json!({ "error": format!("unknown system prompt {id}") })),
  }
}
