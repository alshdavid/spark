mod prompt;

use super::super::config::Config;
use super::super::spark;
use crate::platform::mentions;

pub struct GithubPullRequestCommentOptions {
  /// GitHub repository slug (`owner/name`)
  pub repo: String,
  /// GitHub pull request number
  pub pull_request: u64,
  pub pull_request_url: String,
  /// GitHub pull request comment identifier
  pub comment_id: u64,
  pub comment_url: String,
  /// Login of the comment's author
  pub comment_author: String,
  pub comment_body: String,
  /// Treat `comment_id` as a review comment left on a line of the diff
  pub review_comment: bool,
}

/// Starts an agent on spark that answers the mention.
pub async fn main(
  config: &Config,
  http: &reqwest::Client,
  options: &GithubPullRequestCommentOptions,
) -> anyhow::Result<()> {
  let user_prompt = prompt::user(&prompt::UserContext {
    repo: &options.repo,
    pull_request: options.pull_request,
    pull_request_url: &options.pull_request_url,
    comment_id: options.comment_id,
    comment_url: &options.comment_url,
    comment_author: &options.comment_author,
    comment_body: &options.comment_body,
    review_comment: options.review_comment,
  })?;
  let title = format!("{}#{} mention", options.repo, options.pull_request);
  let id = spark::start_prompt(
    http,
    &config.spark.url,
    &config.actions.github_pull_request_mention,
    &title,
    prompt::system(),
    &user_prompt,
    &[],
    &mentions::parse(&options.comment_body, &config.github.machine_user_login),
  )
  .await?;
  eprintln!("started spark prompt {id}: {title}");
  Ok(())
}
