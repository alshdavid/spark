use std::collections::BTreeMap;

use tokio::io::AsyncReadExt;
use tokio::io::AsyncWriteExt;
use tokio::net::TcpListener;
use tokio::sync::oneshot;

use super::ModelApi;
use super::ModelApiError;
use super::ModelApiKind;
use super::Request;
use super::ThinkingLevel;
use super::send;

/// One request a fake server read.
#[derive(Debug)]
struct Captured {
  path: String,
  headers: BTreeMap<String, String>,
  body: serde_json::Value,
}

/// A server on `127.0.0.1` that answers one request with `response` and `status`.
struct Fake {
  base_url: String,
  request: oneshot::Receiver<Captured>,
  task: tokio::task::JoinHandle<()>,
}

impl Fake {
  /// The request the server read, and the body it answered with.
  async fn answer(self) -> Captured {
    let request = self.request.await.unwrap();
    self.task.await.unwrap();
    request
  }
}

async fn serve(
  status: &str,
  response: serde_json::Value,
) -> Fake {
  let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
  let base_url = format!("http://{}", listener.local_addr().unwrap());
  let (sender, request) = oneshot::channel();
  let response = response.to_string();
  let status = status.to_owned();
  let task = tokio::spawn(async move {
    let (mut stream, _) = listener.accept().await.unwrap();
    let mut buffer = Vec::new();
    let mut chunk = [0; 1024];
    let head_end = loop {
      let read = stream.read(&mut chunk).await.unwrap();
      buffer.extend_from_slice(&chunk[..read]);
      if let Some(at) = buffer.windows(4).position(|window| window == b"\r\n\r\n") {
        break at;
      }
    };
    let head = String::from_utf8_lossy(&buffer[..head_end]).into_owned();
    let mut lines = head.split("\r\n");
    let path = lines
      .next()
      .and_then(|line| line.split(' ').nth(1))
      .unwrap()
      .to_owned();
    let mut headers = BTreeMap::new();
    for line in lines {
      if let Some((name, value)) = line.split_once(':') {
        headers.insert(name.trim().to_lowercase(), value.trim().to_owned());
      }
    }
    let length: usize = headers
      .get("content-length")
      .map_or(0, |value| value.parse().unwrap());
    while buffer.len() < head_end + 4 + length {
      let read = stream.read(&mut chunk).await.unwrap();
      buffer.extend_from_slice(&chunk[..read]);
    }
    let body = serde_json::from_slice(&buffer[head_end + 4..head_end + 4 + length]).unwrap();
    sender
      .send(Captured {
        path,
        headers,
        body,
      })
      .unwrap();
    let reply = format!(
      "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{response}",
      response.len()
    );
    stream.write_all(reply.as_bytes()).await.unwrap();
    stream.flush().await.unwrap();
  });
  Fake {
    base_url,
    request,
    task,
  }
}

fn request<'a>(
  model: &'a str,
  prompt: &'a str,
) -> Request<'a> {
  Request {
    model,
    prompt,
    system_prompt: Some("Be brief"),
    max_output_tokens: 64,
    temperature: None,
    thinking_level: ThinkingLevel::Off,
  }
}

fn api<'a>(
  kind: ModelApiKind,
  base_url: &'a str,
  api_key: Option<&'a str>,
) -> ModelApi<'a> {
  ModelApi {
    api: kind,
    base_url,
    api_key,
  }
}

fn reply(
  kind: ModelApiKind,
  text: &str,
) -> serde_json::Value {
  match kind {
    ModelApiKind::ChatCompletions => chat_completions(text),
    ModelApiKind::Responses => responses(text),
    ModelApiKind::Messages => messages(text),
  }
}

fn chat_completions(text: &str) -> serde_json::Value {
  serde_json::json!({
    "id": "chatcmpl-1",
    "object": "chat.completion",
    "created": 0,
    "model": "test-model",
    "choices": [{
      "index": 0,
      "message": { "role": "assistant", "content": text },
      "finish_reason": "stop",
    }],
    "usage": { "prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2 },
  })
}

fn responses(text: &str) -> serde_json::Value {
  serde_json::json!({
    "id": "resp_1",
    "object": "response",
    "created_at": 0,
    "status": "completed",
    "model": "test-model",
    "output": [{
      "type": "message",
      "id": "msg_1",
      "status": "completed",
      "role": "assistant",
      "content": [{ "type": "output_text", "annotations": [], "text": text }],
    }],
  })
}

fn messages(text: &str) -> serde_json::Value {
  serde_json::json!({
    "type": "message",
    "id": "msg_1",
    "model": "test-model",
    "role": "assistant",
    "stop_reason": "end_turn",
    "stop_sequence": null,
    "usage": { "input_tokens": 1, "output_tokens": 1 },
    "content": [{ "type": "text", "text": text }],
  })
}

#[tokio::test]
async fn chat_completions_returns_the_text_of_the_reply() {
  let fake = serve("200 OK", chat_completions("Hello")).await;
  let api = api(ModelApiKind::ChatCompletions, &fake.base_url, None);
  let mut request = request("test-model", "Hi");
  request.temperature = Some(0.5);

  assert_eq!(send(&api, &request).await.unwrap(), "Hello");
  let captured = fake.answer().await;
  assert_eq!(captured.path, "/chat/completions");
  assert_eq!(captured.body["model"], "test-model");
  assert_eq!(captured.body["messages"][1]["content"], "Hi");
  assert_eq!(captured.body["messages"][0]["role"], "system");
  assert_eq!(captured.body["temperature"], 0.5);
  assert_eq!(captured.body["max_tokens"], 64);
}

#[tokio::test]
async fn responses_returns_the_text_of_the_reply() {
  let fake = serve("200 OK", responses("Hello")).await;
  let api = api(ModelApiKind::Responses, &fake.base_url, None);

  assert_eq!(
    send(&api, &request("test-model", "Hi")).await.unwrap(),
    "Hello"
  );
  let captured = fake.answer().await;
  assert_eq!(captured.path, "/responses");
  assert_eq!(captured.body["model"], "test-model");
  assert_eq!(captured.body["input"][0]["content"][0]["text"], "Hi");
  assert_eq!(captured.body["instructions"], "Be brief");
  assert_eq!(captured.body["max_output_tokens"], 64);
  assert!(captured.body.get("temperature").is_none());
}

#[tokio::test]
async fn messages_returns_the_text_of_the_reply() {
  let fake = serve("200 OK", messages("Hello")).await;
  let api = api(ModelApiKind::Messages, &fake.base_url, None);

  assert_eq!(
    send(&api, &request("test-model", "Hi")).await.unwrap(),
    "Hello"
  );
  let captured = fake.answer().await;
  assert_eq!(captured.path, "/v1/messages");
  assert_eq!(captured.body["model"], "test-model");
  assert_eq!(captured.body["messages"][0]["content"][0]["text"], "Hi");
  assert_eq!(captured.body["system"][0]["text"], "Be brief");
  assert_eq!(captured.body["max_tokens"], 64);
}

#[tokio::test]
async fn openai_kinds_send_the_key_as_a_bearer_token() {
  for kind in [ModelApiKind::ChatCompletions, ModelApiKind::Responses] {
    let fake = serve("200 OK", reply(kind, "Hello")).await;
    let api = api(kind, &fake.base_url, Some("sk-test"));

    assert_eq!(
      send(&api, &request("test-model", "Hi")).await.unwrap(),
      "Hello"
    );
    let captured = fake.answer().await;
    assert_eq!(
      captured.headers.get("authorization").map(String::as_str),
      Some("Bearer sk-test")
    );
    assert!(!captured.headers.contains_key("x-api-key"));
  }
}

#[tokio::test]
async fn messages_sends_the_key_as_an_api_key_header() {
  let fake = serve("200 OK", messages("Hello")).await;
  let api = api(ModelApiKind::Messages, &fake.base_url, Some("sk-test"));

  assert_eq!(
    send(&api, &request("test-model", "Hi")).await.unwrap(),
    "Hello"
  );
  let captured = fake.answer().await;
  assert_eq!(
    captured.headers.get("x-api-key").map(String::as_str),
    Some("sk-test")
  );
  assert!(!captured.headers.contains_key("authorization"));
}

#[tokio::test]
async fn no_key_sends_no_credential_header() {
  for kind in [
    ModelApiKind::ChatCompletions,
    ModelApiKind::Responses,
    ModelApiKind::Messages,
  ] {
    let fake = serve("200 OK", reply(kind, "Hello")).await;
    let api = api(kind, &fake.base_url, None);

    assert_eq!(
      send(&api, &request("test-model", "Hi")).await.unwrap(),
      "Hello"
    );
    let captured = fake.answer().await;
    assert!(!captured.headers.contains_key("authorization"));
    assert!(!captured.headers.contains_key("x-api-key"));
  }
}

#[tokio::test]
async fn chat_completions_sends_the_reasoning_effort() {
  let fake = serve("200 OK", chat_completions("Hello")).await;
  let api = api(ModelApiKind::ChatCompletions, &fake.base_url, None);
  let mut request = request("test-model", "Hi");
  request.thinking_level = ThinkingLevel::High;

  assert_eq!(send(&api, &request).await.unwrap(), "Hello");
  let captured = fake.answer().await;
  assert_eq!(captured.body["reasoning_effort"], "high");
  assert_eq!(captured.body["max_tokens"], 64);
}

#[tokio::test]
async fn responses_sends_the_reasoning_effort() {
  let fake = serve("200 OK", responses("Hello")).await;
  let api = api(ModelApiKind::Responses, &fake.base_url, None);
  let mut request = request("test-model", "Hi");
  request.thinking_level = ThinkingLevel::Low;

  assert_eq!(send(&api, &request).await.unwrap(), "Hello");
  let captured = fake.answer().await;
  assert_eq!(captured.body["reasoning"]["effort"], "low");
  assert_eq!(captured.body["max_output_tokens"], 64);
}

#[tokio::test]
async fn messages_sends_the_thinking_budget_above_the_max_tokens() {
  let fake = serve("200 OK", messages("Hello")).await;
  let api = api(ModelApiKind::Messages, &fake.base_url, None);
  let mut request = request("test-model", "Hi");
  request.thinking_level = ThinkingLevel::Medium;

  assert_eq!(send(&api, &request).await.unwrap(), "Hello");
  let captured = fake.answer().await;
  assert_eq!(captured.body["thinking"]["type"], "enabled");
  assert_eq!(captured.body["thinking"]["budget_tokens"], 4096);
  assert_eq!(captured.body["max_tokens"], 64 + 4096);
}

#[tokio::test]
async fn thinking_off_sends_no_thinking_field() {
  for kind in [
    ModelApiKind::ChatCompletions,
    ModelApiKind::Responses,
    ModelApiKind::Messages,
  ] {
    let fake = serve("200 OK", reply(kind, "Hello")).await;
    let api = api(kind, &fake.base_url, None);

    assert_eq!(
      send(&api, &request("test-model", "Hi")).await.unwrap(),
      "Hello"
    );
    let captured = fake.answer().await;
    assert!(captured.body.get("reasoning").is_none());
    assert!(captured.body.get("reasoning_effort").is_none());
    assert!(captured.body.get("thinking").is_none());
  }
}

#[tokio::test]
async fn a_failed_reply_returns_an_error() {
  let fake = serve(
    "500 Internal Server Error",
    serde_json::json!({ "error": { "message": "boom" } }),
  )
  .await;
  let api = api(ModelApiKind::ChatCompletions, &fake.base_url, None);

  let error = send(&api, &request("test-model", "Hi")).await.unwrap_err();
  assert!(matches!(error, ModelApiError::Request(_)), "{error:?}");
  fake.answer().await;
}

#[tokio::test]
async fn a_reply_without_text_returns_the_no_text_error() {
  let fake = serve("200 OK", messages_empty()).await;
  let api = api(ModelApiKind::Messages, &fake.base_url, None);

  let error = send(&api, &request("test-model", "Hi")).await.unwrap_err();
  assert!(matches!(error, ModelApiError::NoText), "{error:?}");
  fake.answer().await;
}

fn messages_empty() -> serde_json::Value {
  messages("")
}
