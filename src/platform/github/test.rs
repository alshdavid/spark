use super::mentions;
use super::verify_signature;

#[test]
fn matches_mention() {
  assert!(mentions("@bot please fix", "bot"));
  assert!(mentions("hey @Bot, thoughts?", "bot"));
  assert!(mentions("line one\n@bot", "bot"));
  assert!(mentions("@sentinal-one_psgit asd", "sentinal-one_psgit"));
  assert!(mentions("cc @other @bot", "bot"));
}

#[test]
fn ignores_non_mentions() {
  assert!(!mentions("no mention here", "bot"));
  assert!(!mentions("@bot-two please fix", "bot"));
  assert!(!mentions("mail me@bot", "bot"));
  assert!(!mentions("@bo", "bot"));
  assert!(!mentions("@", "bot"));
}

const SECRET: &[u8] = b"It's a Secret to Everybody";
const BODY: &[u8] = b"Hello, World!";
const SIGNATURE: &str = "sha256=757107ea0eb2509fc211221cce984b8a37570b6d7586c22c46f4379c8b043e17";

#[test]
fn accepts_valid_signature() {
  assert!(verify_signature(SECRET, SIGNATURE, BODY));
}

#[test]
fn rejects_invalid_signature() {
  assert!(!verify_signature(b"wrong secret", SIGNATURE, BODY));
  assert!(!verify_signature(SECRET, SIGNATURE, b"Hello, World?"));
  assert!(!verify_signature(
    SECRET,
    SIGNATURE.trim_start_matches("sha256="),
    BODY
  ));
  assert!(!verify_signature(SECRET, "sha256=not-hex", BODY));
  assert!(!verify_signature(SECRET, "", BODY));
}
