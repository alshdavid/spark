use std::process::ExitStatus;
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use parking_lot::Mutex;
use tokio::io::AsyncBufReadExt;
use tokio::io::AsyncRead;
use tokio::io::AsyncWriteExt;
use tokio::io::BufReader;
use tokio::process::Command;
use tokio::sync::mpsc::UnboundedSender;
use tokio::sync::mpsc::unbounded_channel;
use tokio::sync::oneshot;
use tokio::sync::watch;

use super::process_channel::ContainerReceiver;
use super::process_channel::ProcessListeners;

/// Failure to start or wait for an [`ExecProcess`](super::ExecProcess).
#[derive(Debug, thiserror::Error)]
pub enum ProcessError {
  /// The process could not be started.
  #[error("unable to run process: {0}")]
  Spawn(std::io::Error),
  /// A piped stdio stream of the process was not available.
  #[error("unable to capture process {0}")]
  MissingPipe(&'static str),
  /// Waiting for the process to exit failed.
  #[error("unable to wait for process: {0}")]
  Wait(Arc<std::io::Error>),
  /// The task watching the process stopped before it exited.
  #[error("process is no longer monitored")]
  MonitorStopped,
  /// The process's stdin no longer accepts writes.
  #[error("process stdin is closed")]
  StdinClosed,
}

/// How long a dropped process may take to exit after its stdin closes before it is killed.
const SHUTDOWN_GRACE: Duration = Duration::from_secs(5);

type ExitState = Option<Result<ExitStatus, Arc<std::io::Error>>>;

/// A `podman` client process with piped stdio, killed when dropped.
pub struct ProcessInstance {
  exit: watch::Receiver<ExitState>,
  id: Option<u32>,
  /// `None` once stdin is closed.
  tx_stdin: Mutex<Option<UnboundedSender<Vec<u8>>>>,
  _kill: oneshot::Sender<()>,
  tx_stdout: ProcessListeners,
  tx_stderr: ProcessListeners,
  /// Subscribed before the output is forwarded, so the first reader misses nothing.
  first_stdout: Mutex<Option<ContainerReceiver>>,
  first_stderr: Mutex<Option<ContainerReceiver>>,
}

impl ProcessInstance {
  /// Spawns `cmd`, which need not be `podman`, with piped stdio.
  pub fn spawn(mut cmd: Command) -> Result<Self, ProcessError> {
    cmd.stdin(Stdio::piped());
    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());
    cmd.kill_on_drop(true);
    // Keeps a terminal's Ctrl-C, meant for the parent, from also interrupting the child.
    #[cfg(unix)]
    cmd.process_group(0);

    let mut child = cmd.spawn().map_err(ProcessError::Spawn)?;
    let id = child.id();

    let (tx_stdin, mut rx_stdin) = unbounded_channel::<Vec<u8>>();
    let tx_stdout = ProcessListeners::new();
    let tx_stderr = ProcessListeners::new();

    let Some(mut stdin) = child.stdin.take() else {
      return Err(ProcessError::MissingPipe("stdin"));
    };

    tokio::spawn(async move {
      while let Some(bytes) = rx_stdin.recv().await {
        if stdin.write_all(&bytes).await.is_err() {
          break;
        }
      }
    });

    let Some(stdout) = child.stdout.take() else {
      return Err(ProcessError::MissingPipe("stdout"));
    };

    let Some(stderr) = child.stderr.take() else {
      return Err(ProcessError::MissingPipe("stderr"));
    };

    let first_stdout = Mutex::new(Some(tx_stdout.subscribe()));
    let first_stderr = Mutex::new(Some(tx_stderr.subscribe()));
    forward_lines(stdout, tx_stdout.clone());
    forward_lines(stderr, tx_stderr.clone());

    let (kill, kill_rx) = oneshot::channel();
    let (exit_tx, exit) = watch::channel(None);
    tokio::spawn(async move {
      tokio::select! {
          status = child.wait() => {
              exit_tx.send_replace(Some(status.map_err(Arc::new)));
          }
          // Fires when the container is dropped; dropping `child` kills it (`kill_on_drop`).
          _ = kill_rx => {
            match tokio::time::timeout(SHUTDOWN_GRACE, child.wait()).await {
              Ok(Ok(_)) => {}
              Ok(Err(error)) => eprintln!("unable to wait for process: {error}"),
              Err(_) => eprintln!("process did not exit within {SHUTDOWN_GRACE:?} of its stdin closing, killing it"),
            }
          }
      }
    });

    Ok(Self {
      exit,
      id,
      tx_stdin: Mutex::new(Some(tx_stdin)),
      _kill: kill,
      tx_stdout,
      tx_stderr,
      first_stdout,
      first_stderr,
    })
  }

  /// The OS process id, taken when the process was spawned.
  pub fn id(&self) -> Option<u32> {
    self.id
  }

  /// Queues `bytes` for the process's stdin. Dropping the instance closes stdin and gives the
  /// process [`SHUTDOWN_GRACE`] to exit before killing it.
  pub fn write_stdin(
    &self,
    bytes: Vec<u8>,
  ) -> Result<(), ProcessError> {
    match &*self.tx_stdin.lock() {
      Some(tx_stdin) => tx_stdin.send(bytes).map_err(|_| ProcessError::StdinClosed),
      None => Err(ProcessError::StdinClosed),
    }
  }

  /// Closes stdin once the bytes already queued are written, so the process reads its end.
  pub fn close_stdin(&self) {
    self.tx_stdin.lock().take();
  }

  /// The process's stdout, line by line. The first receiver gets every line the process
  /// wrote; a later one only the lines written after it subscribed.
  pub fn stdout(&self) -> ContainerReceiver {
    self
      .first_stdout
      .lock()
      .take()
      .unwrap_or_else(|| self.tx_stdout.subscribe())
  }

  /// The process's stderr, like [`stdout`](Self::stdout).
  pub fn stderr(&self) -> ContainerReceiver {
    self
      .first_stderr
      .lock()
      .take()
      .unwrap_or_else(|| self.tx_stderr.subscribe())
  }

  /// Resolves when the container process exits. Any number of callers may wait at once.
  pub async fn wait(&self) -> Result<ExitStatus, ProcessError> {
    let mut exit = self.exit.clone();
    let state = exit
      .wait_for(Option::is_some)
      .await
      .map_err(|_| ProcessError::MonitorStopped)?;
    exit_status(&state)?.ok_or(ProcessError::MonitorStopped)
  }

  /// The exit status if the container process has already exited, without blocking.
  pub fn try_wait(&self) -> Result<Option<ExitStatus>, ProcessError> {
    exit_status(&self.exit.borrow())
  }
}

fn exit_status(state: &ExitState) -> Result<Option<ExitStatus>, ProcessError> {
  match state {
    Some(Ok(status)) => Ok(Some(*status)),
    Some(Err(error)) => Err(ProcessError::Wait(Arc::clone(error))),
    None => Ok(None),
  }
}

fn forward_lines(
  pipe: impl AsyncRead + Unpin + Send + 'static,
  listeners: ProcessListeners,
) {
  tokio::spawn(async move {
    let mut reader = BufReader::new(pipe);
    let mut buffer = Vec::new();

    loop {
      buffer.clear();
      match reader.read_until(b'\n', &mut buffer).await {
        Ok(0) => break,
        Ok(_) => {
          listeners.broadcast(&buffer);
        }
        Err(error) => {
          eprintln!("unable to read process output: {error}");
          break;
        }
      }
    }
    listeners.close();
  });
}

#[cfg(test)]
mod tests {
  use std::time::Duration;

  use tokio::process::Command;

  use super::ProcessInstance;

  #[tokio::test]
  async fn write_stdin_reaches_process() {
    let process = ProcessInstance::spawn(Command::new("cat")).unwrap();
    let mut stdout = process.stdout();
    process.write_stdin(b"hi\n".to_vec()).unwrap();
    assert_eq!(stdout.recv().await.unwrap(), b"hi\n");
  }

  #[tokio::test]
  async fn dropping_lets_process_exit_after_stdin_closes() {
    let marker = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    let mut command = Command::new("sh");
    command
      .args(["-c", "cat >/dev/null; touch \"$0\""])
      .arg(&marker);
    drop(ProcessInstance::spawn(command).unwrap());

    let created = tokio::time::timeout(Duration::from_secs(5), async {
      while !tokio::fs::try_exists(&marker).await.unwrap() {
        tokio::time::sleep(Duration::from_millis(10)).await;
      }
    })
    .await;
    assert!(created.is_ok(), "process was killed before it could exit");
    tokio::fs::remove_file(&marker).await.unwrap();
  }

  #[cfg(unix)]
  #[tokio::test]
  async fn process_runs_in_its_own_process_group() {
    let mut command = Command::new("sh");
    command.args(["-c", r#"test "$(ps -o pgid= -p $$ | tr -d ' ')" = "$$""#]);
    let process = ProcessInstance::spawn(command).unwrap();
    assert!(process.wait().await.unwrap().success());
  }

  #[tokio::test]
  async fn closing_stdin_ends_input_after_queued_bytes() {
    let process = ProcessInstance::spawn(Command::new("cat")).unwrap();
    let mut stdout = process.stdout();
    process.write_stdin(b"hi\n".to_vec()).unwrap();
    process.close_stdin();

    assert!(process.write_stdin(b"late\n".to_vec()).is_err());
    assert!(process.wait().await.unwrap().success());
    assert_eq!(stdout.recv().await.unwrap(), b"hi\n");
  }

  #[tokio::test]
  async fn first_reader_gets_output_written_before_it_subscribed() {
    let mut command = Command::new("echo");
    command.arg("hi");
    let process = ProcessInstance::spawn(command).unwrap();
    assert!(process.wait().await.unwrap().success());
    let mut stdout = process.stdout();
    assert_eq!(stdout.recv().await.unwrap(), b"hi\n");
  }
}
