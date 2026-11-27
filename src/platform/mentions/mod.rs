#[cfg(test)]
mod test;

use std::collections::HashMap;

/// Parses `/key value` commands that follow `@{mention}` on the same line.
///
/// The mention matches case-insensitively and only as a whole word, so
/// `@bot-two`, `@bot,` and `me@bot.com` do not mention `bot`. Each value is a
/// single word; a key without one maps to an empty string. Parsing stops at the
/// first word that is not part of a command. Commands from every mention are
/// merged, later keys replacing earlier ones.
#[must_use]
pub fn parse(
  body: &str,
  mention: &str,
) -> HashMap<String, String> {
  let mut commands = HashMap::new();
  for line in body.lines() {
    let mut words = line.split_whitespace().peekable();
    while let Some(word) = words.next() {
      if !word
        .strip_prefix('@')
        .is_some_and(|name| name.eq_ignore_ascii_case(mention))
      {
        continue;
      }
      while let Some(key) = words
        .peek()
        .and_then(|word| word.strip_prefix('/'))
        .filter(|key| !key.is_empty())
      {
        words.next();
        let value = words.next_if(|word| !word.starts_with('/')).unwrap_or("");
        commands.insert(key.to_owned(), value.to_owned());
      }
    }
  }
  commands
}
