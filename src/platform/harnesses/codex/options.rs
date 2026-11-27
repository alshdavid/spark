use std::ffi::OsStr;
use std::path::Path;

use super::CodexEffort;

/// How [`CodexProcess::spawn`](super::CodexProcess::spawn) starts `codex exec`. `None` leaves
/// `codex`'s default.
#[derive(Debug, Default)]
pub struct CodexOptions<'a> {
  /// Working directory of the process.
  pub cwd: Option<&'a Path>,
  /// Added to the environment the process inherits.
  pub env: &'a [(&'a str, &'a OsStr)],
  pub model: Option<&'a str>,
  pub effort: Option<CodexEffort>,
  /// Added to the model's instructions (`developer_instructions`).
  pub developer_instructions: Option<&'a str>,
  /// Runs every command without asking and without a sandbox.
  pub skip_permissions: bool,
}
