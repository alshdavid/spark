#[derive(serde::Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(crate) enum RpcCommand<'a> {
  Prompt {
    message: &'a str,
  },
  GetAvailableModels,
  SetModel {
    provider: &'a str,
    #[serde(rename = "modelId")]
    model_id: &'a str,
  },
  GetAvailableThinkingLevels,
  Abort,
}
