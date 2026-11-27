use std::collections::BTreeMap;
use std::process::Stdio;

use rquickjs::Ctx;
use rquickjs::Exception;
use rquickjs::Function;
use rquickjs::Object;
use rquickjs::prelude::Async;
use tokio::io::AsyncRead;
use tokio::io::AsyncReadExt;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

use super::super::QuickjsBindings;
use super::chain;

/// Each of stdout and stderr is held as text while the script reads it, inside the script's heap.
const OUTPUT_LIMIT: u64 = 64 * 1024 * 1024;

#[derive(Debug, thiserror::Error)]
enum ShellError {
  #[error("unable to start {0:?}")]
  Spawn(String, #[source] std::io::Error),
  #[error("unable to write stdin")]
  Stdin(#[source] std::io::Error),
  #[error("unable to read the output")]
  Read(#[source] std::io::Error),
  #[error("output is larger than {OUTPUT_LIMIT} bytes")]
  OutputTooLarge,
  #[error("unable to wait for the command to exit")]
  Wait(#[source] std::io::Error),
}

struct Ran {
  exit_code: Option<i32>,
  stdout: Vec<u8>,
  stderr: Vec<u8>,
}

pub(crate) fn shell<'js>(
  js: &Ctx<'js>,
  bindings: &impl QuickjsBindings,
) -> rquickjs::Result<()> {
  js.globals().set(
    "__shell__",
    Function::new(js.clone(), {
      let bindings = bindings.clone();
      Async(
        move |js: Ctx<'js>,
              program: String,
              args: Vec<String>,
              cwd: Option<String>,
              env: BTreeMap<String, String>,
              input: Option<String>| {
          let mut command = bindings.shell_command(&program);
          command.args(args).envs(env);
          if let Some(cwd) = cwd {
            let cwd = match command.as_std().get_current_dir() {
              Some(default) => default.join(cwd),
              None => cwd.into(),
            };
            command.current_dir(cwd);
          }
          async move {
            let ran = run(command, &program, input)
              .await
              .map_err(|error| Exception::throw_type(&js, &chain(&error)))?;
            let output = Object::new(js.clone())?;
            output.set("exitCode", ran.exit_code)?;
            output.set("stdout", String::from_utf8_lossy(&ran.stdout).as_ref())?;
            output.set("stderr", String::from_utf8_lossy(&ran.stderr).as_ref())?;
            Ok::<_, rquickjs::Error>(output)
          }
        },
      )
    })?
    .with_name("__shell__")?,
  )?;
  js.eval(include_str!("shell.js"))
}

async fn run(
  mut command: Command,
  program: &str,
  input: Option<String>,
) -> Result<Ran, ShellError> {
  let stdin = if input.is_some() {
    Stdio::piped()
  } else {
    Stdio::null()
  };
  let mut child = command
    .stdin(stdin)
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .kill_on_drop(true)
    .spawn()
    .map_err(|error| ShellError::Spawn(program.to_owned(), error))?;

  let stdin = child.stdin.take();
  let write = async {
    let (Some(mut stdin), Some(input)) = (stdin, input) else {
      return Ok(());
    };
    match stdin.write_all(input.as_bytes()).await {
      // The program exited or closed stdin without reading all of it, which is its choice.
      Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => Ok(()),
      result => result.map_err(ShellError::Stdin),
    }
  };
  let ((), stdout, stderr) =
    tokio::try_join!(write, read(child.stdout.take()), read(child.stderr.take()))?;
  let status = child.wait().await.map_err(ShellError::Wait)?;

  Ok(Ran {
    exit_code: status.code(),
    stdout,
    stderr,
  })
}

async fn read(pipe: Option<impl AsyncRead + Unpin>) -> Result<Vec<u8>, ShellError> {
  let mut output = Vec::new();
  let Some(pipe) = pipe else {
    return Ok(output);
  };
  let read = pipe
    .take(OUTPUT_LIMIT.saturating_add(1))
    .read_to_end(&mut output)
    .await
    .map_err(ShellError::Read)?;
  if u64::try_from(read).map_or(true, |read| read > OUTPUT_LIMIT) {
    return Err(ShellError::OutputTooLarge);
  }
  Ok(output)
}
