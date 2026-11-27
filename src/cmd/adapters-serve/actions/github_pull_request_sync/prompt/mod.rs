use handlebars::Handlebars;
use serde::Serialize;

const SYSTEM_PROMPT: &str = include_str!("./prompt_system.hbs");
const USER_PROMPT: &str = include_str!("./prompt_user.hbs");

pub fn system() -> &'static str {
  SYSTEM_PROMPT
}

#[derive(Serialize)]
pub struct UserContext<'a> {
  /// GitHub repository slug (`owner/name`)
  pub repo: &'a str,
  /// GitHub pull request number
  pub pull_request: u64,
  /// Web URL of the pull request
  pub pull_request_url: &'a str,
  /// The cancelled earlier review of this pull request, if any
  pub previous_run_id: Option<&'a str>,
}

pub fn user(ctx: &UserContext) -> anyhow::Result<String> {
  let mut reg = Handlebars::new();
  reg.register_escape_fn(handlebars::no_escape);
  let rendered = reg.render_template(USER_PROMPT, &ctx)?;
  Ok(rendered)
}
