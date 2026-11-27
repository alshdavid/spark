/// How much a model reasons before it answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThinkingLevel {
  Off,
  Minimal,
  Low,
  Medium,
  High,
  Xhigh,
  Max,
}

impl ThinkingLevel {
  pub(crate) fn as_arg(self) -> &'static str {
    match self {
      Self::Off => "off",
      Self::Minimal => "minimal",
      Self::Low => "low",
      Self::Medium => "medium",
      Self::High => "high",
      Self::Xhigh => "xhigh",
      Self::Max => "max",
    }
  }
}
