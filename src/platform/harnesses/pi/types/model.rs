/// A model `pi` can use, as listed by its `get_available_models` command.
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Model {
  pub id: String,
  pub name: String,
  pub api: String,
  pub provider: String,
  pub base_url: String,
  /// Whether the model supports thinking levels other than `off`.
  pub reasoning: bool,
  /// Input modalities, such as `text` and `image`.
  pub input: Vec<String>,
  pub context_window: u64,
  pub max_tokens: u64,
}
