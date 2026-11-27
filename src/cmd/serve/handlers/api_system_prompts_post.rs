use super::HandlerContext;
use crate::platform::system_prompt_files;
use crate::platform::system_prompt_files::SystemPrompt;

#[derive(serde::Deserialize)]
struct SystemPromptRequest {
  name: String,
  content: String,
}

/// Saves a new system prompt and returns it.
pub async fn api_system_prompts_post(
  mut req: uhttp::Request,
  res: uhttp::Response,
  HandlerContext {
    system_prompts_dir, ..
  }: HandlerContext,
) -> uhttp::HandlerResult {
  let request = match uhttp::body::json::<SystemPromptRequest>(&mut req.body).await {
    Ok(request) => request,
    Err(error) => {
      return res
        .status(400)
        .json(serde_json::json!({ "error": format!("invalid request body: {error}") }));
    }
  };

  let id = uuid::Uuid::new_v4().to_string();
  system_prompt_files::create(&system_prompts_dir, &id, &request.name, &request.content).await?;
  res.status(201).json(SystemPrompt {
    id,
    name: request.name,
    content: request.content,
  })
}
