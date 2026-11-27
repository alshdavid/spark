use std::path::Path;

use tokio::process::Command;

use super::ClaudeEvents;
use super::ClaudeOptions;
use super::events::INTERRUPT_REQUEST_PREFIX;
use crate::platform::process::ProcessError;
use crate::platform::process::ProcessInstance;

/// Failure to run or talk to a `claude` process.
#[derive(Debug, thiserror::Error)]
pub enum ClaudeError {
  /// The `claude` process could not be started or written to.
  #[error("claude process failed")]
  Process(#[source] ProcessError),
  /// A message to `claude` could not be encoded as JSON.
  #[error("unable to encode claude prompt")]
  Encode(#[source] serde_json::Error),
}

/// A headless `claude` process that reads prompts from stdin and streams JSON events, shut down as
/// described on [`ProcessInstance::write_stdin`] when dropped.
pub struct ClaudeProcess {
  process: ProcessInstance,
}

impl ClaudeProcess {
  /// Spawns `bin -p` with stream-json input and output, configured by `options`.
  pub fn spawn(
    bin: &Path,
    options: &ClaudeOptions<'_>,
  ) -> Result<Self, ClaudeError> {
    let mut cmd = Command::new(bin);
    cmd.args([
      "-p",
      "--input-format",
      "stream-json",
      "--output-format",
      "stream-json",
      "--verbose",
      "--include-partial-messages",
    ]);
    if let Some(cwd) = options.cwd {
      cmd.current_dir(cwd);
    }
    cmd.envs(options.env.iter().copied());
    if let Some(model) = options.model {
      cmd.arg("--model").arg(model);
    }
    if let Some(effort) = options.effort {
      cmd.args(["--effort", effort.as_arg()]);
    }
    if let Some(system_prompt) = options.system_prompt {
      cmd.arg("--system-prompt").arg(system_prompt);
    }
    if let Some(append_system_prompt) = options.append_system_prompt {
      cmd.arg("--append-system-prompt").arg(append_system_prompt);
    }
    if options.skip_permissions {
      cmd.arg("--dangerously-skip-permissions");
    }
    Ok(Self {
      process: ProcessInstance::spawn(cmd).map_err(ClaudeError::Process)?,
    })
  }

  /// Sends `message` as a prompt. The returned events end once `claude` reports the result.
  pub fn prompt(
    &self,
    message: &str,
  ) -> Result<ClaudeEvents, ClaudeError> {
    let user_message = serde_json::json!({
      "type": "user",
      "message": { "role": "user", "content": [{ "type": "text", "text": message }] },
    });
    let mut line = serde_json::to_vec(&user_message).map_err(ClaudeError::Encode)?;
    line.push(b'\n');

    let stdout = self.process.stdout();
    self
      .process
      .write_stdin(line)
      .map_err(ClaudeError::Process)?;
    Ok(ClaudeEvents::new(stdout))
  }

  /// Asks `claude` to stop the running prompt. Its events then end with `run_end` `aborted`.
  pub fn interrupt(&self) -> Result<(), ClaudeError> {
    let request = serde_json::json!({
      "type": "control_request",
      "request_id": format!("{INTERRUPT_REQUEST_PREFIX}{}", uuid::Uuid::new_v4()),
      "request": { "subtype": "interrupt" },
    });
    let mut line = serde_json::to_vec(&request).map_err(ClaudeError::Encode)?;
    line.push(b'\n');
    self.process.write_stdin(line).map_err(ClaudeError::Process)
  }
}
