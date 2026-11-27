mod prompt;

use super::super::config::Config;
use super::super::spark;
use crate::platform::mentions;

pub struct GithubDiscussionOptions {
  /// GitHub repository slug (`owner/name`)
  pub repo: String,
  /// GitHub discussion number
  pub discussion: u64,
  /// GraphQL node id of the discussion
  pub discussion_node_id: String,
  pub discussion_url: String,
  pub discussion_title: String,
  /// Login of the discussion's author
  pub discussion_author: String,
  pub discussion_body: String,
  /// The comment that mentions the machine user, when the mention is not in the discussion body
  pub comment: Option<DiscussionComment>,
}

pub struct DiscussionComment {
  /// GraphQL node id of the comment
  pub node_id: String,
  pub url: String,
  /// Login of the comment's author
  pub author: String,
  pub body: String,
}

/// Starts an agent on spark that answers the mention.
pub async fn main(
  config: &Config,
  http: &reqwest::Client,
  options: &GithubDiscussionOptions,
) -> anyhow::Result<()> {
  let comment = options.comment.as_ref();
  let user_prompt = prompt::user(&prompt::UserContext {
    repo: &options.repo,
    discussion: options.discussion,
    discussion_node_id: &options.discussion_node_id,
    discussion_url: &options.discussion_url,
    discussion_title: &options.discussion_title,
    discussion_author: &options.discussion_author,
    discussion_body: &options.discussion_body,
    comment_node_id: comment.map(|comment| comment.node_id.as_str()),
    comment_url: comment.map(|comment| comment.url.as_str()),
    comment_author: comment.map(|comment| comment.author.as_str()),
    comment_body: comment.map(|comment| comment.body.as_str()),
  })?;
  let body = comment.map_or(options.discussion_body.as_str(), |comment| {
    comment.body.as_str()
  });
  let title = format!(
    "{} discussion #{} mention",
    options.repo, options.discussion
  );
  let id = spark::start_prompt(
    http,
    &config.spark.url,
    &config.actions.github_discussion_mention,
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
