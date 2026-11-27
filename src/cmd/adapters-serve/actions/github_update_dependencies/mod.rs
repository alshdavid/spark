mod prompt;
mod skills;

use std::collections::HashMap;

use super::super::config::Config;
use super::super::spark;

pub struct GithubUpdateDependenciesOptions {
  /// GitHub repository slug (`owner/name`)
  pub repository: String,
  /// Web URL of the repository, e.g. `https://github.com/owner/name`
  pub repository_url: String,
  /// SSH clone URL, e.g. `git@github.com:owner/name.git`
  pub ssh_url: String,
}

/// Starts an agent on spark that updates the repository's dependencies.
pub async fn main(
  config: &Config,
  http: &reqwest::Client,
  options: &GithubUpdateDependenciesOptions,
) -> anyhow::Result<()> {
  let user_prompt = prompt::user(&prompt::UserContext {
    repository_name: &options.repository,
    repository_url: &options.repository_url,
    ssh_url: &options.ssh_url,
  })?;
  let title = format!("{} dependency update", options.repository);
  let id = spark::start_prompt(
    http,
    &config.spark.url,
    &config.actions.github_update_dependencies,
    &title,
    prompt::system(),
    &user_prompt,
    &skills::all()?,
    &HashMap::new(),
  )
  .await?;
  eprintln!("started spark prompt {id}: {title}");
  Ok(())
}
