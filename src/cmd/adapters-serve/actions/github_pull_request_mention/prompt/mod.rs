use handlebars::Handlebars;
use serde::Serialize;

const SYSTEM_PROMPT: &str = include_str!("./prompt_system.hbs");
const USER_PROMPT: &str = include_str!("./prompt_user.hbs");

pub fn system() -> &'static str {
  SYSTEM_PROMPT
}

/// Values for `prompt_user.hbs`.
#[derive(Serialize)]
pub struct UserContext<'a> {
  /// GitHub repository slug (`owner/name`)
  pub repo: &'a str,
  pub pull_request: u64,
  pub pull_request_url: &'a str,
  pub comment_id: u64,
  pub comment_url: &'a str,
  /// Login of the comment's author
  pub comment_author: &'a str,
  pub comment_body: &'a str,
  /// Whether the comment is a review comment on a line of the diff
  pub review_comment: bool,
}

pub fn user(ctx: &UserContext) -> anyhow::Result<String> {
  let mut reg = Handlebars::new();
  reg.register_escape_fn(handlebars::no_escape);
  let rendered = reg.render_template(USER_PROMPT, &ctx)?;
  Ok(rendered)
}
