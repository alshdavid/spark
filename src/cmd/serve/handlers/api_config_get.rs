use std::sync::Arc;

use super::HandlerContext;

/// The server's config file, as last saved.
pub async fn api_config_get(
  _req: uhttp::Request,
  res: uhttp::Response,
  HandlerContext { config, .. }: HandlerContext,
) -> uhttp::HandlerResult {
  let config = Arc::clone(&config.read());
  res
    .status(200)
    .json(serde_json::json!({ "yaml": &config.yaml }))
}
