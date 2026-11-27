use std::collections::HashMap;

use super::parse;

fn map(pairs: &[(&str, &str)]) -> HashMap<String, String> {
  pairs
    .iter()
    .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
    .collect()
}

#[test]
fn parses_command_anywhere_in_line() {
  let expected = map(&[("foo", "bar")]);
  assert_eq!(parse("Hello world @machine /foo bar", "machine"), expected);
  assert_eq!(parse("Hello @machine /foo bar world", "machine"), expected);
  assert_eq!(parse("@machine /foo bar Hello world ", "machine"), expected);
}

#[test]
fn parses_multiple_commands() {
  assert_eq!(
    parse("@mention /foo one /bar two", "mention"),
    map(&[("foo", "one"), ("bar", "two")])
  );
}

#[test]
fn parses_command_without_value() {
  assert_eq!(
    parse("@bot /review /foo bar", "bot"),
    map(&[("review", ""), ("foo", "bar")])
  );
  assert_eq!(parse("@bot /review", "bot"), map(&[("review", "")]));
}

#[test]
fn matches_mention_case_insensitively() {
  assert_eq!(parse("@Bot /foo bar", "bot"), map(&[("foo", "bar")]));
}

#[test]
fn merges_mentions_across_lines() {
  assert_eq!(
    parse("@bot /foo one\nthanks\n@bot /bar two /foo three", "bot"),
    map(&[("foo", "three"), ("bar", "two")])
  );
}

#[test]
fn ignores_non_mentions() {
  assert!(parse("@bot-two /foo bar", "bot").is_empty());
  assert!(parse("@bot/foo bar", "bot").is_empty());
  assert!(parse("@bot, /foo bar", "bot").is_empty());
  assert!(parse("mail me@bot /foo bar", "bot").is_empty());
  assert!(parse("/foo bar @bot", "bot").is_empty());
  assert!(parse("@bot\n/foo bar", "bot").is_empty());
  assert!(parse("@bot please /foo bar", "bot").is_empty());
  assert!(parse("@bot / foo", "bot").is_empty());
}
