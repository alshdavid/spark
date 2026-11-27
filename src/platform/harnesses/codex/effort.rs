/// How much reasoning `codex` puts into a response (`model_reasoning_effort`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodexEffort {
  Minimal,
  Low,
  Medium,
  High,
  Xhigh,
  Max,
}

impl CodexEffort {
  pub(crate) fn as_arg(self) -> &'static str {
    match self {
      Self::Minimal => "minimal",
      Self::Low => "low",
      Self::Medium => "medium",
      Self::High => "high",
      Self::Xhigh => "xhigh",
      Self::Max => "max",
    }
  }
}
