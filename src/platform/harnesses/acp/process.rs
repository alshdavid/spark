use std::path::Path;
use std::path::PathBuf;

use serde::de::DeserializeOwned;
use serde_json::Value;
use serde_json::json;
use tokio::process::Command;

use super::AcpEvents;
use super::AcpOptions;
use super::protocol;
use super::protocol::Incoming;
use super::protocol::NewSessionResponse;
use crate::platform::process::ProcessError;
use crate::platform::process::ProcessInstance;

/// Failure to start or talk to an ACP agent.
#[derive(Debug, thiserror::Error)]
pub enum AcpError {
  /// The agent process could not be started or written to.
  #[error("acp agent process failed")]
  Process(#[source] ProcessError),
  /// The working directory could not be made absolute, as sessions require.
  #[error("unable to resolve the working directory")]
  Cwd(#[source] std::io::Error),
  /// The working directory is not valid UTF-8, so it cannot be sent to the agent.
  #[error("working directory {0:?} is not valid UTF-8")]
  NonUtf8Cwd(PathBuf),
  /// A response's `result` did not have the expected shape.
  #[error("unable to decode the acp agent's {method} response")]
  Decode {
    method: &'static str,
    #[source]
    source: serde_json::Error,
  },
  /// The agent answered a request with an error.
  #[error("acp agent rejected {method}: {message}")]
  Rejected {
    method: &'static str,
    message: String,
  },
  /// The agent closed its stdout before answering.
  #[error("acp agent closed its stdout before responding")]
  StdoutClosed,
}

/// An agent speaking the Agent Client Protocol over its stdio, killed when dropped.
pub struct AcpProcess {
  process: ProcessInstance,
  cwd: String,
}

impl AcpProcess {
  /// Spawns `bin` with `options.args` in `options.cwd`.
  pub fn spawn(
    bin: &Path,
    options: &AcpOptions<'_>,
  ) -> Result<Self, AcpError> {
    let cwd = std::path::absolute(options.cwd).map_err(AcpError::Cwd)?;
    let mut cmd = Command::new(bin);
    cmd.args(options.args).current_dir(&cwd);
    cmd.envs(options.env.iter().copied());
    let process = ProcessInstance::spawn(cmd).map_err(AcpError::Process)?;
    let cwd = cwd
      .into_os_string()
      .into_string()
      .map_err(|cwd| AcpError::NonUtf8Cwd(cwd.into()))?;
    Ok(Self { process, cwd })
  }

  /// Opens a session in the working directory and sends `text` as its prompt. The returned events
  /// start from before the prompt was sent and end once the agent answers it.
  pub async fn prompt(
    self,
    text: &str,
  ) -> Result<AcpEvents, AcpError> {
    self
      .request::<serde::de::IgnoredAny>(
        "initialize",
        &json!({
          "protocolVersion": protocol::PROTOCOL_VERSION,
          "clientCapabilities": { "fs": { "readTextFile": false, "writeTextFile": false }, "terminal": false },
        }),
      )
      .await?;
    let session: NewSessionResponse = self
      .request("session/new", &json!({ "cwd": self.cwd, "mcpServers": [] }))
      .await?;

    let prompt_id = uuid::Uuid::new_v4().to_string();
    let params = json!({
      "sessionId": session.session_id,
      "prompt": [{ "type": "text", "text": text }],
    });
    // Subscribe before writing so no update is missed.
    let stdout = self.process.stdout();
    self
      .process
      .write_stdin(protocol::request(&prompt_id, "session/prompt", &params))
      .map_err(AcpError::Process)?;
    Ok(AcpEvents::new(
      self.process,
      stdout,
      session.session_id,
      prompt_id,
    ))
  }

  async fn request<T: DeserializeOwned>(
    &self,
    method: &'static str,
    params: &Value,
  ) -> Result<T, AcpError> {
    let id = uuid::Uuid::new_v4().to_string();
    // Subscribe before writing so the response cannot be missed.
    let mut stdout = self.process.stdout();
    self
      .process
      .write_stdin(protocol::request(&id, method, params))
      .map_err(AcpError::Process)?;

    while let Some(line) = stdout.recv().await {
      let message: Incoming = match serde_json::from_slice(&line) {
        Ok(message) => message,
        Err(error) => {
          eprintln!("ignoring unreadable acp output: {error}");
          continue;
        }
      };
      if !message.is_response_to(&id) {
        if let Some(reply) = protocol::answer(message) {
          self.process.write_stdin(reply).map_err(AcpError::Process)?;
        }
        continue;
      }
      if let Some(error) = message.error {
        return Err(AcpError::Rejected {
          method,
          message: error.into_message(),
        });
      }
      return serde_json::from_value(message.result)
        .map_err(|source| AcpError::Decode { method, source });
    }
    Err(AcpError::StdoutClosed)
  }
}
