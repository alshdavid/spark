#[cfg(test)]
mod test;

/// Whether `body` mentions the GitHub user `login` (`@login`).
///
/// Logins are compared case-insensitively. A longer login sharing the prefix (`@bot-two` for `bot`)
/// is a different user, and an `@` inside a word is an email address rather than a mention.
#[must_use]
pub fn mentions(
  body: &str,
  login: &str,
) -> bool {
  for (at, _) in body.match_indices('@') {
    let Some(before) = body.get(..at) else {
      continue;
    };
    if before.chars().next_back().is_some_and(is_login_char) {
      continue;
    }
    let Some(after) = at.checked_add(1).and_then(|start| body.get(start..)) else {
      continue;
    };
    let end = after
      .find(|c: char| !is_login_char(c))
      .unwrap_or(after.len());
    if after
      .get(..end)
      .is_some_and(|name| name.eq_ignore_ascii_case(login))
    {
      return true;
    }
  }
  false
}

fn is_login_char(c: char) -> bool {
  c.is_ascii_alphanumeric() || c == '-' || c == '_'
}

/// Whether `signature`, the value of GitHub's `X-Hub-Signature-256` header (`sha256=<hex>`), is the
/// HMAC-SHA256 of `body` under the webhook `secret`. Compared in constant time.
#[must_use]
pub fn verify_signature(
  secret: &[u8],
  signature: &str,
  body: &[u8],
) -> bool {
  let key = ring::hmac::Key::new(ring::hmac::HMAC_SHA256, secret);
  signature.strip_prefix("sha256=").is_some_and(|hex| {
    hex::decode(hex).is_ok_and(|tag| ring::hmac::verify(&key, body, &tag).is_ok())
  })
}
