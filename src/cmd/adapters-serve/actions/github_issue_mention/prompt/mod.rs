use handlebars::Handlebars;
use serde::Serialize;

const SYSTEM_PROMPT: &str = include_str!("./prompt_system.hbs");
const USER_PROMPT: &str = include_str!("./prompt_user.hbs");

pub fn system() -> &'static str {
  SYSTEM_PROMPT
}

/// Values for `prompt_user.hbs`. The `comment_*` fields are set when the mention is in a comment.
#[derive(Serialize)]
pub struct UserContext<'a> {
  /// GitHub repository slug (`owner/name`)
  pub repo: &'a str,
  pub issue: u64,
  pub issue_url: &'a str,
  pub issue_title: &'a str,
  /// Login of the issue's author
  pub issue_author: &'a str,
  pub issue_body: &'a str,
  pub comment_id: Option<u64>,
  pub comment_url: Option<&'a str>,
  /// Login of the comment's author
  pub comment_author: Option<&'a str>,
  pub comment_body: Option<&'a str>,
}

pub fn user(ctx: &UserContext) -> anyhow::Result<String> {
  let mut reg = Handlebars::new();
  reg.register_escape_fn(handlebars::no_escape);
  let rendered = reg.render_template(USER_PROMPT, &ctx)?;
  Ok(rendered)
}
