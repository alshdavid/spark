use std::ffi::OsStr;
use std::path::Path;
use std::path::PathBuf;

use super::ThinkingLevel;

/// How [`PiProcess::spawn`](super::PiProcess::spawn) starts `pi`. `None` leaves `pi`'s default.
#[derive(Debug, Default)]
pub struct PiOptions<'a> {
  /// Working directory of the process.
  pub cwd: Option<&'a Path>,
  /// Added to the environment the process inherits.
  pub env: &'a [(&'a str, &'a OsStr)],
  /// A model pattern, such as `provider/id`.
  pub model: Option<&'a str>,
  pub thinking_level: Option<ThinkingLevel>,
  /// Replaces the default system prompt. `pi` reads it from the file when it names an existing path.
  pub system_prompt: Option<&'a str>,
  /// Appended to the system prompt. `pi` reads it from the file when it names an existing path.
  pub append_system_prompt: Option<&'a str>,
  /// Skill directories or files loaded with `--skill`, in addition to those `pi` discovers.
  pub skills: &'a [PathBuf],
  /// Trusts project-local `.pi` resources in `cwd` instead of skipping them.
  pub approve: bool,
}
