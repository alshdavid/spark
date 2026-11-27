mod prompt;

use super::super::config::Config;
use super::super::spark;
use crate::platform::mentions;

pub struct GithubIssueOptions {
  /// GitHub repository slug (`owner/name`)
  pub repo: String,
  /// GitHub issue number
  pub issue: u64,
  pub issue_url: String,
  pub issue_title: String,
  /// Login of the issue's author
  pub issue_author: String,
  pub issue_body: String,
  /// The comment that mentions the machine user, when the mention is not in the issue body
  pub comment: Option<IssueComment>,
}

pub struct IssueComment {
  /// GitHub issue comment identifier
  pub id: u64,
  pub url: String,
  /// Login of the comment's author
  pub author: String,
  pub body: String,
}

/// Starts an agent on spark that answers the mention.
pub async fn main(
  config: &Config,
  http: &reqwest::Client,
  options: &GithubIssueOptions,
) -> anyhow::Result<()> {
  let comment = options.comment.as_ref();
  let user_prompt = prompt::user(&prompt::UserContext {
    repo: &options.repo,
    issue: options.issue,
    issue_url: &options.issue_url,
    issue_title: &options.issue_title,
    issue_author: &options.issue_author,
    issue_body: &options.issue_body,
    comment_id: comment.map(|comment| comment.id),
    comment_url: comment.map(|comment| comment.url.as_str()),
    comment_author: comment.map(|comment| comment.author.as_str()),
    comment_body: comment.map(|comment| comment.body.as_str()),
  })?;
  let body = comment.map_or(options.issue_body.as_str(), |comment| comment.body.as_str());
  let title = format!("{}#{} mention", options.repo, options.issue);
  let id = spark::start_prompt(
    http,
    &config.spark.url,
    &config.actions.github_issue_mention,
    &title,
    prompt::system(),
    &user_prompt,
    &[],
    &mentions::parse(body, &config.github.machine_user_login),
  )
  .await?;
  eprintln!("started spark prompt {id}: {title}");
  Ok(())
}
