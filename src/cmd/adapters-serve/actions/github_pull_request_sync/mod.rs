mod prompt;

use std::collections::HashMap;

use super::super::config::Config;
use super::super::spark;

pub struct GithubPullRequestSyncOptions {
  /// GitHub repository slug (`owner/name`)
  pub repo: String,
  /// GitHub pull request number
  pub pull_request: u64,
  pub pull_request_url: String,
}

/// Starts an agent on spark that reviews the pull request.
pub async fn main(
  config: &Config,
  http: &reqwest::Client,
  options: &GithubPullRequestSyncOptions,
) -> anyhow::Result<()> {
  let user_prompt = prompt::user(&prompt::UserContext {
    repo: &options.repo,
    pull_request: options.pull_request,
    pull_request_url: &options.pull_request_url,
    previous_run_id: None,
  })?;
  let title = format!("{}#{} review", options.repo, options.pull_request);
  let id = spark::start_prompt(
    http,
    &config.spark.url,
    &config.actions.github_pull_request_sync,
    &title,
    prompt::system(),
    &user_prompt,
    &[],
    &HashMap::new(),
  )
  .await?;
  eprintln!("started spark prompt {id}: {title}");
  Ok(())
}
