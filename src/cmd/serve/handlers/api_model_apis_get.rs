use std::sync::Arc;

use super::HandlerContext;
use crate::platform::model_api::ModelApiKind;

#[derive(serde::Serialize)]
struct ModelApi<'a> {
  name: &'a str,
  api: ModelApiKind,
}

/// Lists the configured model APIs without their base URL or key.
pub async fn api_model_apis_get(
  _req: uhttp::Request,
  res: uhttp::Response,
  HandlerContext { config, .. }: HandlerContext,
) -> uhttp::HandlerResult {
  let config = Arc::clone(&config.read());
  let model_apis = config
    .config
    .model_apis
    .iter()
    .map(|api| ModelApi {
      name: &api.name,
      api: api.api,
    })
    .collect::<Vec<_>>();
  res
    .status(200)
    .json(serde_json::json!({ "model_apis": model_apis }))
}
