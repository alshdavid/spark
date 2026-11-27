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
  pub repository_name: &'a str,
  pub repository_url: &'a str,
  pub ssh_url: &'a str,
}

pub fn user(ctx: &UserContext) -> anyhow::Result<String> {
  let mut reg = Handlebars::new();
  reg.register_escape_fn(handlebars::no_escape);
  let rendered = reg.render_template(USER_PROMPT, &ctx)?;
  Ok(rendered)
}
