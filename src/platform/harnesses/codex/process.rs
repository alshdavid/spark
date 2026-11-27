use std::path::Path;

use tokio::process::Command;

use super::CodexEvents;
use super::CodexOptions;
use crate::platform::process::ProcessError;
use crate::platform::process::ProcessInstance;

/// Failure to start or prompt `codex`.
#[derive(Debug, thiserror::Error)]
pub enum CodexError {
  /// The `codex` process could not be started or written to.
  #[error("codex process failed")]
  Process(#[source] ProcessError),
  /// The developer instructions could not be encoded as a config value.
  #[error("unable to encode codex developer instructions")]
  Encode(#[source] serde_json::Error),
}

/// A `codex exec --json` process, waiting for its prompt on stdin.
pub struct CodexProcess {
  process: ProcessInstance,
}

impl CodexProcess {
  /// Spawns `bin exec --json -` configured by `options`.
  pub fn spawn(
    bin: &Path,
    options: &CodexOptions<'_>,
  ) -> Result<Self, CodexError> {
    let mut cmd = Command::new(bin);
    cmd.args(["exec", "--json", "--skip-git-repo-check"]);
    if let Some(cwd) = options.cwd {
      cmd.current_dir(cwd);
    }
    cmd.envs(options.env.iter().copied());
    if let Some(model) = options.model {
      cmd.arg("--model").arg(model);
    }
    if let Some(effort) = options.effort {
      cmd
        .arg("--config")
        .arg(format!("model_reasoning_effort=\"{}\"", effort.as_arg()));
    }
    if let Some(instructions) = options.developer_instructions {
      cmd.arg("--config").arg(format!(
        "developer_instructions={}",
        toml_string(instructions)?
      ));
    }
    if options.skip_permissions {
      cmd.arg("--dangerously-bypass-approvals-and-sandbox");
    }
    // Read from stdin, so a prompt is never mistaken for a flag and has no length limit.
    cmd.arg("-");
    Ok(Self {
      process: ProcessInstance::spawn(cmd).map_err(CodexError::Process)?,
    })
  }

  /// Sends `text` as the prompt. The returned events cover the whole run.
  pub fn prompt(
    self,
    text: &str,
  ) -> Result<CodexEvents, CodexError> {
    let stdout = self.process.stdout();
    self
      .process
      .write_stdin(text.as_bytes().to_vec())
      .map_err(CodexError::Process)?;
    // `codex exec` waits for stdin to end before it starts.
    self.process.close_stdin();
    Ok(CodexEvents::new(self.process, stdout))
  }
}

/// `text` as a TOML basic string. A JSON string is one, except that TOML also requires DEL to be
/// escaped; without the escape `codex` would take the whole value, quotes included, literally.
fn toml_string(text: &str) -> Result<String, CodexError> {
  let json = serde_json::to_string(text).map_err(CodexError::Encode)?;
  Ok(json.replace('\u{7f}', "\\u007F"))
}
