use std::ffi::OsStr;
use std::path::Path;

/// How [`AcpProcess::spawn`](super::AcpProcess::spawn) starts an ACP agent.
#[derive(Debug)]
pub struct AcpOptions<'a> {
  /// Working directory of the agent and of its session.
  pub cwd: &'a Path,
  /// Added to the environment the process inherits.
  pub env: &'a [(&'a str, &'a OsStr)],
  /// Arguments that make the binary speak ACP over stdio, such as `--acp`.
  pub args: &'a [String],
}
