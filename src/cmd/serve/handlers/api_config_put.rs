use std::sync::Arc;

use anyhow::Context;

use super::HandlerContext;
use crate::cmd::serve::config;

#[derive(serde::Deserialize)]
struct ConfigRequest {
  yaml: String,
}

/// Validates, saves and reloads the config, then returns it as saved.
pub async fn api_config_put(
  mut req: uhttp::Request,
  res: uhttp::Response,
  ctx: HandlerContext,
) -> uhttp::HandlerResult {
  let request = match uhttp::body::json::<ConfigRequest>(&mut req.body).await {
    Ok(request) => request,
    Err(error) => {
      return res
        .status(400)
        .json(serde_json::json!({ "error": format!("invalid request body: {error}") }));
    }
  };

  let loaded = match config::load(request.yaml).await {
    Ok(loaded) => loaded,
    Err(error) => {
      return res
        .status(400)
        .json(serde_json::json!({ "error": format!("{error:#}") }));
    }
  };

  let path = ctx.home_dir.join("config.yml");
  tokio::fs::write(&path, &loaded.yaml)
    .await
    .with_context(|| format!("writing config {}", path.display()))?;

  let loaded = Arc::new(loaded);
  *ctx.config.write() = Arc::clone(&loaded);
  res
    .status(200)
    .json(serde_json::json!({ "yaml": &loaded.yaml }))
}
