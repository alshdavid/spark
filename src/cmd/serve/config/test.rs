use std::env::VarError;

use super::Config;
use super::interpolate_env;
use crate::platform::model_api::ModelApiKind;

fn lookup(name: &str) -> Result<String, VarError> {
  match name {
    "A" => Ok("a".into()),
    "B" => Ok("b".into()),
    _ => Err(VarError::NotPresent),
  }
}

#[test]
fn keeps_text_without_reference() {
  assert_eq!(
    interpolate_env("hello", &lookup).unwrap(),
    "hello".to_string()
  );
}

#[test]
fn replaces_one_reference() {
  assert_eq!(interpolate_env("${env.A}", &lookup).unwrap(), "a");
}

#[test]
fn replaces_several_references_around_text() {
  assert_eq!(
    interpolate_env("x ${env.A} y ${env.B} z", &lookup).unwrap(),
    "x a y b z"
  );
}

#[test]
fn unset_variable_names_itself() {
  let error = interpolate_env("${env.MISSING}", &lookup).unwrap_err();
  assert!(error.to_string().contains("MISSING"));
}

#[test]
fn unterminated_reference_is_left_as_written() {
  assert_eq!(
    interpolate_env("abc ${env.A", &lookup).unwrap(),
    "abc ${env.A"
  );
}

#[test]
fn parses_model_apis() {
  let config = Config::from_yaml(
    r#"
harnesses: []
model_apis:
  - name: "deepseek"
    api: "chat-completions"
    base_url: "https://api.deepseek.com/v1"
    api_key: "sk-12345"
"#,
  )
  .unwrap();
  let api = config.model_apis.first().unwrap();
  assert_eq!(api.name, "deepseek");
  assert_eq!(api.base_url, "https://api.deepseek.com/v1");
  assert_eq!(api.api_key.as_deref(), Some("sk-12345"));
  assert!(matches!(api.api, ModelApiKind::ChatCompletions));
}

#[test]
fn missing_model_apis_is_empty() {
  let config = Config::from_yaml("harnesses: []").unwrap();
  assert!(config.model_apis.is_empty());
}

#[test]
fn auto_detect_harnesses_defaults_to_true() {
  let config = Config::from_yaml("{}").unwrap();
  assert!(config.auto_detect_harnesses);
  assert!(config.harnesses.is_empty());
}

#[test]
fn disabled_auto_detect_adds_no_harnesses() {
  let config = Config::from_yaml("auto_detect_harnesses: false")
    .unwrap()
    .with_detected_harnesses();
  assert!(config.harnesses.is_empty());
}

#[test]
fn auto_detect_keeps_configured_harness_of_the_same_name() {
  let config = Config::from_yaml(
    r#"
harnesses:
  - name: "pi"
    kind: "pi"
    bin: "/custom/pi"
  - name: "claude"
    kind: "claude"
    bin: "/custom/claude"
"#,
  )
  .unwrap()
  .with_detected_harnesses();
  let bins: Vec<_> = config
    .harnesses
    .iter()
    .map(|harness| harness.bin.to_str().unwrap())
    .collect();
  assert_eq!(bins, ["/custom/pi", "/custom/claude"]);
}
