use std::collections::HashSet;
use std::collections::VecDeque;

use serde_json::Value;
use serde_json::json;

use super::types::ExecEvent;
use super::types::Item;
use crate::platform::harness_event::ContentBlock;
use crate::platform::harness_event::HarnessEvent;
use crate::platform::harness_event::RunStatus;
use crate::platform::process::ContainerReceiver;
use crate::platform::process::ProcessInstance;

/// A prompt run of `codex`, from [`CodexProcess::prompt`](super::CodexProcess::prompt), as
/// [`HarnessEvent`]s. Owns the process, which is killed when this is dropped.
///
/// `codex exec` reports whole items rather than deltas, so each item becomes its own message.
pub struct CodexEvents {
  process: Option<ProcessInstance>,
  stdout: ContainerReceiver,
  pending: VecDeque<HarnessEvent>,
  /// Tool items whose call has been sent, so completing them only adds the result.
  started: HashSet<String>,
  ended: bool,
}

impl CodexEvents {
  pub(super) fn new(
    process: ProcessInstance,
    stdout: ContainerReceiver,
  ) -> Self {
    Self {
      process: Some(process),
      stdout,
      pending: VecDeque::new(),
      started: HashSet::new(),
      ended: false,
    }
  }

  /// The next event. `None` after `run_end`, or once `codex` exits without one.
  pub async fn next(&mut self) -> Option<HarnessEvent> {
    loop {
      if let Some(event) = self.pending.pop_front() {
        return Some(event);
      }
      if self.ended || self.process.is_none() {
        return None;
      }
      let line = self.stdout.recv().await?;
      match serde_json::from_slice(&line) {
        Ok(event) => self.translate(event),
        Err(error) => eprintln!("ignoring unreadable codex output: {error}"),
      }
    }
  }

  /// Stops `codex`, which has no way to interrupt a run, by killing it. Its events end at once,
  /// without `run_end`, since a process `codex` started may keep its stdout open.
  pub fn cancel(&mut self) {
    self.process = None;
  }

  fn translate(
    &mut self,
    event: ExecEvent,
  ) {
    match event {
      ExecEvent::TurnStarted => self.pending.push_back(HarnessEvent::RunStart),
      ExecEvent::TurnCompleted => self.end(RunStatus::Completed),
      ExecEvent::TurnFailed { error } => {
        self.pending.push_back(HarnessEvent::Error {
          message: error.message,
        });
        self.end(RunStatus::Failed);
      }
      ExecEvent::Error { message } => self.pending.push_back(HarnessEvent::Error { message }),
      ExecEvent::ItemStarted { item } => self.call(&item),
      ExecEvent::ItemCompleted { item } => self.complete(item),
      ExecEvent::Other => {}
    }
  }

  fn end(
    &mut self,
    status: RunStatus,
  ) {
    self.ended = true;
    self.pending.push_back(HarnessEvent::RunEnd { status });
  }

  fn complete(
    &mut self,
    item: Item,
  ) {
    self.call(&item);
    match item {
      Item::AgentMessage { text } => self.message(ContentBlock::Text { text }),
      Item::Reasoning { text } => self.message(ContentBlock::Thinking { text }),
      Item::Error { message } => self.pending.push_back(HarnessEvent::Error { message }),
      Item::CommandExecution {
        id,
        aggregated_output,
        exit_code,
        status,
        ..
      } => {
        let failed = status.as_deref() == Some("failed") || exit_code.is_some_and(|code| code != 0);
        self.result(id, aggregated_output, failed);
      }
      Item::FileChange {
        id,
        changes,
        status,
      } => self.result(
        id,
        describe_changes(&changes),
        status.as_deref() == Some("failed"),
      ),
      Item::McpToolCall {
        id,
        result,
        error,
        status,
        ..
      } => {
        let failed = status.as_deref() == Some("failed") || error.is_some();
        let output = match (error, result) {
          (Some(error), _) => error.message,
          (None, Some(result)) => result.to_string(),
          (None, None) => String::new(),
        };
        self.result(id, output, failed);
      }
      Item::WebSearch { id, .. } => self.result(id, String::new(), false),
      Item::Other => {}
    }
  }

  /// Sends the tool call of a tool item, once.
  fn call(
    &mut self,
    item: &Item,
  ) {
    let (id, name, input) = match item {
      Item::CommandExecution { id, command, .. } => {
        (id, "command".to_owned(), json!({ "command": command }))
      }
      Item::FileChange { id, changes, .. } => {
        (id, "file_change".to_owned(), json!({ "changes": changes }))
      }
      Item::McpToolCall {
        id,
        server,
        tool,
        arguments,
        ..
      } => (id, format!("{server}.{tool}"), arguments.clone()),
      Item::WebSearch { id, query } => (id, "web_search".to_owned(), json!({ "query": query })),
      Item::AgentMessage { .. } | Item::Reasoning { .. } | Item::Error { .. } | Item::Other => {
        return;
      }
    };
    if self.started.insert(id.clone()) {
      self.message(ContentBlock::ToolCall {
        id: id.clone(),
        name,
        input,
      });
    }
  }

  fn result(
    &mut self,
    tool_call_id: String,
    output: String,
    is_error: bool,
  ) {
    self.started.remove(&tool_call_id);
    self.pending.push_back(HarnessEvent::ToolResult {
      tool_call_id,
      output,
      is_error,
    });
  }

  fn message(
    &mut self,
    block: ContentBlock,
  ) {
    self.pending.push_back(HarnessEvent::MessageStart);
    self.pending.push_back(HarnessEvent::MessageEnd {
      model: None,
      content: vec![block],
    });
  }
}

/// One `{kind} {path}` line per change.
fn describe_changes(changes: &Value) -> String {
  let mut output = String::new();
  for change in changes.as_array().into_iter().flatten() {
    let kind = change
      .get("kind")
      .and_then(Value::as_str)
      .unwrap_or("change");
    let path = change
      .get("path")
      .and_then(Value::as_str)
      .unwrap_or_default();
    if !output.is_empty() {
      output.push('\n');
    }
    output.push_str(kind);
    output.push(' ');
    output.push_str(path);
  }
  output
}
