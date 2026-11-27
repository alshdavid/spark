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
  pub discussion: u64,
  /// GraphQL node id of the discussion
  pub discussion_node_id: &'a str,
  pub discussion_url: &'a str,
  pub discussion_title: &'a str,
  /// Login of the discussion's author
  pub discussion_author: &'a str,
  pub discussion_body: &'a str,
  /// GraphQL node id of the comment
  pub comment_node_id: Option<&'a str>,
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
