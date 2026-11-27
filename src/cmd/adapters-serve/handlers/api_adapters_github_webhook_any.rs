use super::HandlerContext;
use crate::cmd::adapters_serve::actions::github_discussion_mention;
use crate::cmd::adapters_serve::actions::github_discussion_mention::DiscussionComment;
use crate::cmd::adapters_serve::actions::github_discussion_mention::GithubDiscussionOptions;
use crate::cmd::adapters_serve::actions::github_issue_mention;
use crate::cmd::adapters_serve::actions::github_issue_mention::GithubIssueOptions;
use crate::cmd::adapters_serve::actions::github_issue_mention::IssueComment;
use crate::cmd::adapters_serve::actions::github_pull_request_mention;
use crate::cmd::adapters_serve::actions::github_pull_request_mention::GithubPullRequestCommentOptions;
use crate::cmd::adapters_serve::actions::github_pull_request_sync;
use crate::cmd::adapters_serve::actions::github_pull_request_sync::GithubPullRequestSyncOptions;
use crate::cmd::adapters_serve::config::GithubActionsConfig;
use crate::cmd::adapters_serve::config::GithubConfig;
use crate::platform::github;

#[derive(serde::Deserialize)]
struct Repository {
  full_name: String,
}

#[derive(serde::Deserialize)]
struct User {
  id: u64,
  login: String,
}

#[derive(serde::Deserialize)]
struct PullRequest {
  number: u64,
  html_url: String,
}

#[derive(serde::Deserialize)]
struct PullRequestEvent {
  action: String,
  pull_request: PullRequest,
  repository: Repository,
  sender: User,
}

#[derive(serde::Deserialize)]
struct Issue {
  number: u64,
  html_url: String,
  title: String,
  user: User,
  body: Option<String>,
  /// Present when the issue is a pull request.
  pull_request: Option<serde::de::IgnoredAny>,
}

#[derive(serde::Deserialize)]
struct IssuesEvent {
  action: String,
  issue: Issue,
  repository: Repository,
  sender: User,
}

#[derive(serde::Deserialize)]
struct Comment {
  id: u64,
  html_url: String,
  body: String,
  user: User,
}

/// Fired for comments on both issues and pull requests.
#[derive(serde::Deserialize)]
struct IssueCommentEvent {
  action: String,
  issue: Issue,
  comment: Comment,
  repository: Repository,
}

#[derive(serde::Deserialize)]
struct PullRequestReviewCommentEvent {
  action: String,
  pull_request: PullRequest,
  comment: Comment,
  repository: Repository,
}

#[derive(serde::Deserialize)]
struct Discussion {
  number: u64,
  node_id: String,
  html_url: String,
  title: String,
  user: User,
  body: Option<String>,
}

#[derive(serde::Deserialize)]
struct DiscussionEvent {
  action: String,
  discussion: Discussion,
  repository: Repository,
  sender: User,
}

#[derive(serde::Deserialize)]
struct DiscussionCommentPayload {
  node_id: String,
  html_url: String,
  body: String,
  user: User,
}

#[derive(serde::Deserialize)]
struct DiscussionCommentEvent {
  action: String,
  discussion: Discussion,
  comment: DiscussionCommentPayload,
  repository: Repository,
}

enum Action {
  PullRequestSync(GithubPullRequestSyncOptions),
  PullRequestMention(GithubPullRequestCommentOptions),
  IssueMention(GithubIssueOptions),
  DiscussionMention(GithubDiscussionOptions),
}

/// Receives GitHub webhooks and starts the action an event calls for in the background, since
/// GitHub gives up on a delivery after 10 seconds. Events from users who aren't permitted, and
/// events that call for no action, are acknowledged and ignored.
pub async fn api_adapters_github_webhook_any(
  mut req: uhttp::Request,
  res: uhttp::Response,
  HandlerContext {
    config,
    http,
    spark_token,
  }: HandlerContext,
) -> uhttp::HandlerResult {
  let Some(event) = req
    .headers
    .get("x-github-event")
    .and_then(|value| value.to_str().ok())
  else {
    return res
      .status(400)
      .json(serde_json::json!({ "error": "missing X-GitHub-Event header" }));
  };
  let body = uhttp::body::bytes(&mut req.body).await?;
  let signed = req
    .headers
    .get("x-hub-signature-256")
    .and_then(|value| value.to_str().ok())
    .is_some_and(|signature| github::verify_signature(spark_token.as_bytes(), signature, &body));
  if !signed {
    return res
      .status(401)
      .json(serde_json::json!({ "error": "invalid X-Hub-Signature-256 header" }));
  }

  let action = match action(&config.github, &config.actions, event, &body) {
    Ok(Some(action)) => action,
    Ok(None) => return res.status(204).empty(),
    Err(error) => {
      return res
        .status(400)
        .json(serde_json::json!({ "error": format!("invalid {event} payload: {error}") }));
    }
  };

  tokio::spawn(async move {
    let result = match &action {
      Action::PullRequestSync(options) => {
        github_pull_request_sync::main(&config, &http, options).await
      }
      Action::PullRequestMention(options) => {
        github_pull_request_mention::main(&config, &http, options).await
      }
      Action::IssueMention(options) => github_issue_mention::main(&config, &http, options).await,
      Action::DiscussionMention(options) => {
        github_discussion_mention::main(&config, &http, options).await
      }
    };
    if let Err(error) = result {
      eprintln!("github webhook action failed: {error:#}");
    }
  });

  res.status(204).empty()
}

/// The enabled action GitHub webhook `event` with payload `body` calls for, if any.
fn action(
  github: &GithubConfig,
  actions: &GithubActionsConfig,
  event: &str,
  body: &[u8],
) -> Result<Option<Action>, serde_json::Error> {
  let action = match event {
    "pull_request" => {
      let event: PullRequestEvent = serde_json::from_slice(body)?;
      let changed = matches!(
        event.action.as_str(),
        "opened" | "synchronize" | "reopened" | "ready_for_review"
      );
      if changed && permitted(github, event.sender.id) {
        Some(Action::PullRequestSync(GithubPullRequestSyncOptions {
          repo: event.repository.full_name,
          pull_request: event.pull_request.number,
          pull_request_url: event.pull_request.html_url,
        }))
      } else {
        None
      }
    }
    "issues" => {
      let event: IssuesEvent = serde_json::from_slice(body)?;
      let issue_body = event.issue.body.unwrap_or_default();
      if event.action == "opened" && mentioned_by_permitted(github, event.sender.id, &issue_body) {
        Some(Action::IssueMention(GithubIssueOptions {
          repo: event.repository.full_name,
          issue: event.issue.number,
          issue_url: event.issue.html_url,
          issue_title: event.issue.title,
          issue_author: event.issue.user.login,
          issue_body,
          comment: None,
        }))
      } else {
        None
      }
    }
    "issue_comment" => issue_comment_action(github, serde_json::from_slice(body)?),
    "pull_request_review_comment" => {
      let event: PullRequestReviewCommentEvent = serde_json::from_slice(body)?;
      if event.action == "created"
        && mentioned_by_permitted(github, event.comment.user.id, &event.comment.body)
      {
        Some(Action::PullRequestMention(
          GithubPullRequestCommentOptions {
            repo: event.repository.full_name,
            pull_request: event.pull_request.number,
            pull_request_url: event.pull_request.html_url,
            comment_id: event.comment.id,
            comment_url: event.comment.html_url,
            comment_author: event.comment.user.login,
            comment_body: event.comment.body,
            review_comment: true,
          },
        ))
      } else {
        None
      }
    }
    "discussion" => {
      let event: DiscussionEvent = serde_json::from_slice(body)?;
      let discussion_body = event.discussion.body.unwrap_or_default();
      if event.action == "created"
        && mentioned_by_permitted(github, event.sender.id, &discussion_body)
      {
        Some(Action::DiscussionMention(GithubDiscussionOptions {
          repo: event.repository.full_name,
          discussion: event.discussion.number,
          discussion_node_id: event.discussion.node_id,
          discussion_url: event.discussion.html_url,
          discussion_title: event.discussion.title,
          discussion_author: event.discussion.user.login,
          discussion_body,
          comment: None,
        }))
      } else {
        None
      }
    }
    "discussion_comment" => discussion_comment_action(github, serde_json::from_slice(body)?),
    _ => None,
  };
  Ok(action.filter(|action| enabled(actions, action)))
}

fn issue_comment_action(
  github: &GithubConfig,
  event: IssueCommentEvent,
) -> Option<Action> {
  if event.action != "created"
    || !mentioned_by_permitted(github, event.comment.user.id, &event.comment.body)
  {
    None
  } else if event.issue.pull_request.is_some() {
    Some(Action::PullRequestMention(
      GithubPullRequestCommentOptions {
        repo: event.repository.full_name,
        pull_request: event.issue.number,
        pull_request_url: event.issue.html_url,
        comment_id: event.comment.id,
        comment_url: event.comment.html_url,
        comment_author: event.comment.user.login,
        comment_body: event.comment.body,
        review_comment: false,
      },
    ))
  } else {
    Some(Action::IssueMention(GithubIssueOptions {
      repo: event.repository.full_name,
      issue: event.issue.number,
      issue_url: event.issue.html_url,
      issue_title: event.issue.title,
      issue_author: event.issue.user.login,
      issue_body: event.issue.body.unwrap_or_default(),
      comment: Some(IssueComment {
        id: event.comment.id,
        url: event.comment.html_url,
        author: event.comment.user.login,
        body: event.comment.body,
      }),
    }))
  }
}

fn discussion_comment_action(
  github: &GithubConfig,
  event: DiscussionCommentEvent,
) -> Option<Action> {
  if event.action == "created"
    && mentioned_by_permitted(github, event.comment.user.id, &event.comment.body)
  {
    Some(Action::DiscussionMention(GithubDiscussionOptions {
      repo: event.repository.full_name,
      discussion: event.discussion.number,
      discussion_node_id: event.discussion.node_id,
      discussion_url: event.discussion.html_url,
      discussion_title: event.discussion.title,
      discussion_author: event.discussion.user.login,
      discussion_body: event.discussion.body.unwrap_or_default(),
      comment: Some(DiscussionComment {
        node_id: event.comment.node_id,
        url: event.comment.html_url,
        author: event.comment.user.login,
        body: event.comment.body,
      }),
    }))
  } else {
    None
  }
}

fn enabled(
  actions: &GithubActionsConfig,
  action: &Action,
) -> bool {
  match action {
    Action::PullRequestSync(_) => actions.github_pull_request_sync.enabled,
    Action::PullRequestMention(_) => actions.github_pull_request_mention.enabled,
    Action::IssueMention(_) => actions.github_issue_mention.enabled,
    Action::DiscussionMention(_) => actions.github_discussion_mention.enabled,
  }
}

/// Whether `user` may trigger actions. Everyone but the machine user may when `user_reply_allowlist` is
/// empty or omitted.
fn permitted(
  github: &GithubConfig,
  user: u64,
) -> bool {
  user != github.machine_user_id
    && github
      .user_reply_allowlist
      .as_ref()
      .is_none_or(|users| users.is_empty() || users.contains(&user))
}

fn mentioned_by_permitted(
  github: &GithubConfig,
  author: u64,
  body: &str,
) -> bool {
  permitted(github, author) && github::mentions(body, &github.machine_user_login)
}
