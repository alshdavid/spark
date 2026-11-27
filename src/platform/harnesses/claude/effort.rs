/// How much effort `claude` puts into a response (`--effort`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClaudeEffort {
  Low,
  Medium,
  High,
  Xhigh,
  Max,
}

impl ClaudeEffort {
  pub(crate) fn as_arg(self) -> &'static str {
    match self {
      Self::Low => "low",
      Self::Medium => "medium",
      Self::High => "high",
      Self::Xhigh => "xhigh",
      Self::Max => "max",
    }
  }
}
