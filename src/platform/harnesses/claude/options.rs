use std::ffi::OsStr;
use std::path::Path;

use super::ClaudeEffort;

/// How [`ClaudeProcess::spawn`](super::ClaudeProcess::spawn) starts `claude`. `None` leaves
/// `claude`'s default.
#[derive(Debug, Default)]
pub struct ClaudeOptions<'a> {
  /// Working directory of the process.
  pub cwd: Option<&'a Path>,
  /// Added to the environment the process inherits.
  pub env: &'a [(&'a str, &'a OsStr)],
  /// A model alias, such as `sonnet`, or a full model name.
  pub model: Option<&'a str>,
  pub effort: Option<ClaudeEffort>,
  /// Replaces the default system prompt.
  pub system_prompt: Option<&'a str>,
  /// Appended to the default system prompt.
  pub append_system_prompt: Option<&'a str>,
  /// Runs every tool without asking for permission.
  pub skip_permissions: bool,
}
