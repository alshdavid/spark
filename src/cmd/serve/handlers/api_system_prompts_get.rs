use super::HandlerContext;
use crate::platform::system_prompt_files;

/// Lists saved system prompts, ordered by name.
pub async fn api_system_prompts_get(
  _req: uhttp::Request,
  res: uhttp::Response,
  HandlerContext {
    system_prompts_dir, ..
  }: HandlerContext,
) -> uhttp::HandlerResult {
  let system_prompts = system_prompt_files::list(&system_prompts_dir).await?;
  res
    .status(200)
    .json(serde_json::json!({ "system_prompts": system_prompts }))
}
