use std::ffi::OsStr;
use std::path::Path;
use std::path::PathBuf;
use std::time::Duration;

use super::CodexEffort;
use super::CodexEvents;
use super::CodexOptions;
use super::CodexProcess;
use crate::platform::harness_event::ContentBlock;
use crate::platform::harness_event::HarnessEvent;
use crate::platform::harness_event::RunStatus;

fn prompt(
  options: &CodexOptions<'_>,
  text: &str,
) -> CodexEvents {
  let bin = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .join("src/platform/harnesses/codex/testdata/fake-codex");
  CodexProcess::spawn(&bin, options)
    .unwrap()
    .prompt(text)
    .unwrap()
}

async fn collect(mut events: CodexEvents) -> Vec<HarnessEvent> {
  let mut received = Vec::new();
  while let Some(event) = events.next().await {
    received.push(event);
  }
  received
}

fn message(block: ContentBlock) -> [HarnessEvent; 2] {
  [
    HarnessEvent::MessageStart,
    HarnessEvent::MessageEnd {
      model: None,
      content: vec![block],
    },
  ]
}

fn tool_call(
  id: &str,
  name: &str,
  input: serde_json::Value,
) -> [HarnessEvent; 2] {
  message(ContentBlock::ToolCall {
    id: id.to_owned(),
    name: name.to_owned(),
    input,
  })
}

fn tool_result(
  id: &str,
  output: &str,
  is_error: bool,
) -> HarnessEvent {
  HarnessEvent::ToolResult {
    tool_call_id: id.to_owned(),
    output: output.to_owned(),
    is_error,
  }
}

#[tokio::test]
async fn prompt_translates_codex_items_into_harness_events() {
  let events = prompt(
    &CodexOptions {
      cwd: Some(Path::new("/")),
      env: &[("TMPDIR", OsStr::new("/tmp/spark"))],
      model: Some("gpt-5"),
      effort: Some(CodexEffort::Xhigh),
      developer_instructions: Some("say \"hi\"\n\u{7f}"),
      skip_permissions: true,
    },
    "hi",
  );

  let mut expected = vec![HarnessEvent::RunStart];
  expected.extend(message(ContentBlock::Text {
    text:
      "exec --json --skip-git-repo-check --model gpt-5 --config model_reasoning_effort=\"xhigh\" \
           --config developer_instructions=\"say \\\"hi\\\"\\n\\u007F\" \
           --dangerously-bypass-approvals-and-sandbox -|/|/tmp/spark"
        .to_owned(),
  }));
  expected.extend(message(ContentBlock::Thinking {
    text: "hmm".to_owned(),
  }));
  expected.extend(tool_call(
    "c1",
    "command",
    serde_json::json!({ "command": "ls" }),
  ));
  expected.push(tool_result("c1", "a.txt\n", false));
  expected.extend(tool_call(
    "c2",
    "command",
    serde_json::json!({ "command": "false" }),
  ));
  expected.push(tool_result("c2", "", true));
  expected.extend(tool_call(
    "f1",
    "file_change",
    serde_json::json!({ "changes": [{ "path": "b.txt", "kind": "add" }, { "path": "c.txt", "kind": "update" }] }),
  ));
  expected.push(tool_result("f1", "add b.txt\nupdate c.txt", false));
  expected.extend(tool_call(
    "m1",
    "docs.search",
    serde_json::json!({ "q": "x" }),
  ));
  expected.push(tool_result("m1", r#"{"content":[]}"#, false));
  expected.extend(tool_call(
    "w1",
    "web_search",
    serde_json::json!({ "query": "rust" }),
  ));
  expected.push(tool_result("w1", "", false));
  expected.push(HarnessEvent::Error {
    message: "Reconnecting... 1/5".to_owned(),
  });
  expected.extend(message(ContentBlock::Text {
    text: "done".to_owned(),
  }));
  expected.push(HarnessEvent::RunEnd {
    status: RunStatus::Completed,
  });

  assert_eq!(collect(events).await, expected);
}

#[tokio::test]
async fn a_failed_turn_fails_the_run() {
  assert_eq!(
    collect(prompt(&CodexOptions::default(), "fail")).await,
    [
      HarnessEvent::RunStart,
      HarnessEvent::Error {
        message: "boom".to_owned()
      },
      HarnessEvent::RunEnd {
        status: RunStatus::Failed
      },
    ]
  );
}

#[tokio::test]
async fn cancel_stops_the_process() {
  let mut events = prompt(&CodexOptions::default(), "wait");
  assert_eq!(events.next().await, Some(HarnessEvent::RunStart));

  events.cancel();

  let ended = tokio::time::timeout(Duration::from_secs(10), events.next()).await;
  assert_eq!(ended.unwrap(), None);
}
