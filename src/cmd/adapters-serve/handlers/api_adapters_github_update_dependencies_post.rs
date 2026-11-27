use super::HandlerContext;
use crate::cmd::adapters_serve::actions::github_update_dependencies;
use crate::cmd::adapters_serve::actions::github_update_dependencies::GithubUpdateDependenciesOptions;

#[derive(serde::Deserialize)]
struct UpdateDependenciesRequest {
  /// GitHub repository slug (`owner/name`)
  repository_name: String,
  /// Web URL of the repository, e.g. `https://github.com/owner/name`
  repository_url: String,
  /// SSH clone URL, e.g. `git@github.com:owner/name.git`
  ssh_url: String,
}

/// Starts the dependency update action for a repository in the background, as the agent outlives
/// the calling workflow's request. Callers send `SPARK_TOKEN` as `Authorization: Bearer <token>`.
pub async fn api_adapters_github_update_dependencies_post(
  mut req: uhttp::Request,
  res: uhttp::Response,
  HandlerContext {
    config,
    http,
    spark_token,
  }: HandlerContext,
) -> uhttp::HandlerResult {
  // HMAC both sides so the token comparison runs in constant time
  let key = ring::hmac::Key::new(ring::hmac::HMAC_SHA256, spark_token.as_bytes());
  let expected = ring::hmac::sign(&key, spark_token.as_bytes());
  let authorized = req
    .headers
    .get("authorization")
    .and_then(|value| value.to_str().ok())
    .and_then(|value| value.strip_prefix("Bearer "))
    .is_some_and(|token| ring::hmac::verify(&key, token.as_bytes(), expected.as_ref()).is_ok());
  if !authorized {
    return res
      .status(401)
      .json(serde_json::json!({ "error": "invalid Authorization header" }));
  }

  if !config.actions.github_update_dependencies.enabled {
    return res.status(204).empty();
  }

  let body = uhttp::body::bytes(&mut req.body).await?;
  let request = match serde_json::from_slice::<UpdateDependenciesRequest>(&body) {
    Ok(request) => request,
    Err(error) => {
      return res
        .status(400)
        .json(serde_json::json!({ "error": format!("invalid request body: {error}") }));
    }
  };

  tokio::spawn(async move {
    let options = GithubUpdateDependenciesOptions {
      repository: request.repository_name,
      repository_url: request.repository_url,
      ssh_url: request.ssh_url,
    };
    if let Err(error) = github_update_dependencies::main(&config, &http, &options).await {
      eprintln!("github update dependencies action failed: {error:#}");
    }
  });

  res.status(204).empty()
}
