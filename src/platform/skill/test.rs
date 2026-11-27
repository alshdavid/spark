use std::collections::BTreeMap;
use std::path::PathBuf;

use super::Skill;
use super::SkillError;
use super::is_valid_name;
use super::read_files;
use super::validate;
use super::write;

fn skill(
  name: &str,
  paths: &[&str],
) -> Skill {
  Skill {
    name: name.to_owned(),
    files: paths
      .iter()
      .map(|path| ((*path).to_owned(), format!("content of {path}")))
      .collect::<BTreeMap<_, _>>(),
  }
}

fn temp_dir() -> PathBuf {
  std::env::temp_dir().join(uuid::Uuid::new_v4().to_string())
}

#[tokio::test]
async fn write_creates_every_file_under_each_skill_directory() {
  let dir = temp_dir();
  let skills = [
    skill(
      "report",
      &["SKILL.md", "scripts/build.py", "reference/a/b.md"],
    ),
    skill("lint-2", &["SKILL.md"]),
  ];

  let skill_dirs = write(&dir, &skills).await.unwrap();

  assert_eq!(skill_dirs, [dir.join("report"), dir.join("lint-2")]);
  for (path, expected) in [
    ("report/SKILL.md", "content of SKILL.md"),
    ("report/scripts/build.py", "content of scripts/build.py"),
    ("report/reference/a/b.md", "content of reference/a/b.md"),
    ("lint-2/SKILL.md", "content of SKILL.md"),
  ] {
    assert_eq!(std::fs::read_to_string(dir.join(path)).unwrap(), expected);
  }
  std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test]
async fn write_refuses_to_overwrite_an_existing_skill_directory() {
  let dir = temp_dir();
  let existing = dir.join("report");
  std::fs::create_dir_all(&existing).unwrap();
  std::fs::write(existing.join("SKILL.md"), "kept").unwrap();

  let error = write(
    &dir,
    &[skill("lint", &["SKILL.md"]), skill("report", &["SKILL.md"])],
  )
  .await
  .unwrap_err();

  assert!(matches!(error, SkillError::Exists(path) if path == existing));
  assert_eq!(
    std::fs::read_to_string(existing.join("SKILL.md")).unwrap(),
    "kept"
  );
  assert!(!dir.join("lint").exists());
  std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test]
async fn write_rejects_invalid_skills_before_writing_anything() {
  let dir = temp_dir();
  let skills = [
    skill("ok", &["SKILL.md"]),
    skill("bad", &["SKILL.md", "../escape"]),
  ];

  let error = write(&dir, &skills).await.unwrap_err();

  assert!(matches!(error, SkillError::InvalidPath { .. }));
  assert!(!dir.exists());
}

#[test]
fn validate_rejects_invalid_names() {
  for name in ["", "Upper", "a b", "a/b", "..", "a_b", &"a".repeat(65)] {
    let error = validate(&[skill(name, &["SKILL.md"])]).unwrap_err();
    assert!(matches!(error, SkillError::InvalidName(_)), "{name:?}");
  }
  validate(&[skill(&"a".repeat(64), &["SKILL.md"])]).unwrap();
}

#[test]
fn validate_rejects_duplicate_names() {
  let error = validate(&[skill("a", &["SKILL.md"]), skill("a", &["SKILL.md"])]).unwrap_err();
  assert!(matches!(error, SkillError::DuplicateName(name) if name == "a"));
}

#[test]
fn validate_rejects_missing_skill_md() {
  let error = validate(&[skill("a", &["skill.md", "scripts/SKILL.md"])]).unwrap_err();
  assert!(matches!(error, SkillError::MissingSkillMd(name) if name == "a"));
}

#[test]
fn validate_rejects_paths_outside_the_skill_directory() {
  for path in ["", "..", "../x", "a/../../x", "/etc/passwd", "./x"] {
    let error = validate(&[skill("a", &["SKILL.md", path])]).unwrap_err();
    assert!(matches!(error, SkillError::InvalidPath { .. }), "{path:?}");
  }
}

#[test]
fn is_valid_name_accepts_only_directory_safe_names() {
  for name in ["report", "lint-2", &"a".repeat(64)] {
    assert!(is_valid_name(name), "rejected {name:?}");
  }
  for name in ["", &"a".repeat(65), "Report", "a_b", "..", "a/b"] {
    assert!(!is_valid_name(name), "accepted {name:?}");
  }
}

#[tokio::test]
async fn read_files_keys_nested_files_by_their_relative_path() {
  let dir = temp_dir();
  for (path, contents) in [
    ("SKILL.md", "# report"),
    ("scripts/build.py", "print('build')"),
    ("a/b/c.md", "# c"),
  ] {
    let file = dir.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, contents).unwrap();
  }

  let files = read_files(&dir).await.unwrap();

  assert_eq!(
    files,
    BTreeMap::from([
      ("SKILL.md".to_owned(), "# report".to_owned()),
      ("scripts/build.py".to_owned(), "print('build')".to_owned()),
      ("a/b/c.md".to_owned(), "# c".to_owned()),
    ])
  );
  std::fs::remove_dir_all(&dir).unwrap();
}

#[cfg(unix)]
#[tokio::test]
async fn read_files_skips_symbolic_links() {
  let dir = temp_dir();
  let root = dir.join("skill");
  std::fs::create_dir_all(&root).unwrap();
  std::fs::write(root.join("SKILL.md"), "# report").unwrap();
  std::fs::write(dir.join("outside.md"), "# outside").unwrap();
  std::os::unix::fs::symlink(dir.join("outside.md"), root.join("link.md")).unwrap();

  let files = read_files(&root).await.unwrap();

  assert_eq!(files.keys().collect::<Vec<_>>(), ["SKILL.md"]);
  std::fs::remove_dir_all(&dir).unwrap();
}
