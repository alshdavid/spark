use std::path::Path;
use std::process::ExitStatus;

use serde::de::DeserializeOwned;
use tokio::process::Command;

use super::PiEvents;
use super::PiOptions;
use super::types::Model;
use super::types::RpcCommand;
use super::types::RpcOutput;
use super::types::RpcRequest;
use super::types::ThinkingLevel;
use crate::platform::process::ContainerReceiver;
use crate::platform::process::ProcessError;
use crate::platform::process::ProcessInstance;

/// Failure to run or talk to a `pi` process.
#[derive(Debug, thiserror::Error)]
pub enum PiError {
  /// The `pi` process could not be started or written to.
  #[error("pi process failed")]
  Process(#[source] ProcessError),
  /// A command could not be encoded as JSON.
  #[error("unable to encode pi command")]
  Encode(#[source] serde_json::Error),
  /// A response's `data` did not have the expected shape.
  #[error("unable to decode pi response")]
  Decode(#[source] serde_json::Error),
  /// `pi` answered the command with `success: false`.
  #[error("pi rejected the command: {0}")]
  Rejected(String),
  /// `pi` closed its stdout before answering.
  #[error("pi closed its stdout before responding")]
  StdoutClosed,
}

/// A `pi` child process running in RPC mode, shut down as described on
/// [`ProcessInstance::write_stdin`] when dropped.
pub struct PiProcess {
  process: ProcessInstance,
}

impl PiProcess {
  /// Spawns `bin --mode rpc` configured by `options`.
  pub fn spawn(
    bin: &Path,
    options: &PiOptions<'_>,
  ) -> Result<Self, PiError> {
    let mut cmd = Command::new(bin);
    cmd.args(["--mode", "rpc"]);
    if let Some(cwd) = options.cwd {
      cmd.current_dir(cwd);
    }
    cmd.envs(options.env.iter().copied());
    if let Some(model) = options.model {
      cmd.arg("--model").arg(model);
    }
    if let Some(level) = options.thinking_level {
      cmd.args(["--thinking", level.as_arg()]);
    }
    if let Some(system_prompt) = options.system_prompt {
      cmd.arg("--system-prompt").arg(system_prompt);
    }
    if let Some(append_system_prompt) = options.append_system_prompt {
      cmd.arg("--append-system-prompt").arg(append_system_prompt);
    }
    for skill in options.skills {
      cmd.arg("--skill").arg(skill);
    }
    if options.approve {
      cmd.arg("--approve");
    }
    Ok(Self {
      process: ProcessInstance::spawn(cmd).map_err(PiError::Process)?,
    })
  }

  /// Lists the models `pi` can use.
  pub async fn get_available_models(&self) -> Result<Vec<Model>, PiError> {
    #[derive(serde::Deserialize)]
    struct Data {
      models: Vec<Model>,
    }
    let data: Data = self.request(RpcCommand::GetAvailableModels).await?;
    Ok(data.models)
  }

  /// Selects the model for this process. `pi`'s saved default model is left unchanged.
  pub async fn set_model(
    &self,
    provider: &str,
    model_id: &str,
  ) -> Result<Model, PiError> {
    self
      .request(RpcCommand::SetModel { provider, model_id })
      .await
  }

  /// The thinking levels the selected model supports.
  pub async fn get_available_thinking_levels(&self) -> Result<Vec<ThinkingLevel>, PiError> {
    #[derive(serde::Deserialize)]
    struct Data {
      levels: Vec<ThinkingLevel>,
    }
    let data: Data = self.request(RpcCommand::GetAvailableThinkingLevels).await?;
    Ok(data.levels)
  }

  /// Sends `message` as a prompt. The returned events start from before the prompt was sent and
  /// end once the agent settles.
  pub async fn prompt(
    &self,
    message: &str,
  ) -> Result<PiEvents, PiError> {
    let stdout = self.process.stdout();
    self
      .request::<serde::de::IgnoredAny>(RpcCommand::Prompt { message })
      .await?;
    Ok(PiEvents::new(stdout))
  }

  /// Asks `pi` to stop the running prompt. Its events then end with `run_end` `aborted`.
  pub async fn abort(&self) -> Result<(), PiError> {
    self
      .request::<serde::de::IgnoredAny>(RpcCommand::Abort)
      .await?;
    Ok(())
  }

  async fn request<T: DeserializeOwned>(
    &self,
    command: RpcCommand<'_>,
  ) -> Result<T, PiError> {
    let id = uuid::Uuid::new_v4().to_string();
    let mut line = serde_json::to_vec(&RpcRequest { id: &id, command }).map_err(PiError::Encode)?;
    line.push(b'\n');

    // Subscribe before writing so the response cannot be missed.
    let mut stdout = self.process.stdout();
    self.process.write_stdin(line).map_err(PiError::Process)?;

    while let Some(line) = stdout.recv().await {
      let (success, data, error) = match serde_json::from_slice(&line) {
        Ok(RpcOutput::Response {
          id: Some(response_id),
          success,
          data,
          error,
        }) if response_id == id => (success, data, error),
        Ok(_) => continue,
        Err(error) => {
          eprintln!("ignoring unreadable pi output: {error}");
          continue;
        }
      };
      if !success {
        return Err(PiError::Rejected(error.unwrap_or_default()));
      }
      return serde_json::from_value(data).map_err(PiError::Decode);
    }
    Err(PiError::StdoutClosed)
  }
}

#[expect(dead_code, reason = "not used by a cmd yet")]
impl PiProcess {
  /// See [`ProcessInstance::id`].
  pub fn id(&self) -> Option<u32> {
    self.process.id()
  }

  /// See [`ProcessInstance::write_stdin`].
  pub fn write_stdin(
    &self,
    bytes: Vec<u8>,
  ) -> Result<(), ProcessError> {
    self.process.write_stdin(bytes)
  }

  /// See [`ProcessInstance::stdout`].
  pub fn stdout(&self) -> ContainerReceiver {
    self.process.stdout()
  }

  /// See [`ProcessInstance::stderr`].
  pub fn stderr(&self) -> ContainerReceiver {
    self.process.stderr()
  }

  /// See [`ProcessInstance::wait`].
  pub async fn wait(&self) -> Result<ExitStatus, ProcessError> {
    self.process.wait().await
  }

  /// See [`ProcessInstance::try_wait`].
  pub fn try_wait(&self) -> Result<Option<ExitStatus>, ProcessError> {
    self.process.try_wait()
  }
}
