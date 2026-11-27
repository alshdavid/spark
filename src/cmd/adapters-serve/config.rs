/// Adapter configuration, as loaded from `adapters.yml`.
#[derive(Debug, serde::Deserialize)]
pub struct Config {
  pub spark: SparkConfig,
  pub github: GithubConfig,
  pub actions: GithubActionsConfig,
}

#[derive(Debug, serde::Deserialize)]
pub struct SparkConfig {
  /// Base URL of the `spark serve` instance that runs the agents, e.g. `http://localhost:8088`
  pub url: String,
}

#[derive(Debug, serde::Deserialize)]
pub struct GithubConfig {
  /// Numeric ids of the users who may trigger actions. Everyone may when omitted or empty.
  pub user_reply_allowlist: Option<Vec<u64>>,
  pub machine_user_id: u64,
  /// Login of the machine user, as written in `@` mentions
  pub machine_user_login: String,
}

#[derive(Debug, serde::Deserialize)]
#[expect(
  clippy::struct_field_names,
  reason = "field names are the action names used as keys in adapters.yml"
)]
pub struct GithubActionsConfig {
  pub github_discussion_mention: ActionConfig,
  pub github_issue_mention: ActionConfig,
  pub github_pull_request_mention: ActionConfig,
  pub github_pull_request_sync: ActionConfig,
  pub github_update_dependencies: ActionConfig,
}

/// How an action runs its agent on spark.
#[derive(Debug, serde::Deserialize)]
pub struct ActionConfig {
  #[serde(default = "enabled_by_default")]
  pub enabled: bool,
  /// Name of a harness configured on spark
  pub harness: String,
  pub model: Option<String>,
  /// Thinking level passed to the harness
  pub effort: Option<String>,
}

fn enabled_by_default() -> bool {
  true
}
