use std::collections::BTreeMap;
use std::path::Path;
use std::path::PathBuf;

use super::SavedSkill;
use super::SkillFilesError;
use super::create;
use super::delete;
use super::get;
use super::list;
use super::update;
use crate::platform::skill::Skill;
use crate::platform::skill::SkillError;

fn temp_dir() -> PathBuf {
  std::env::temp_dir().join(uuid::Uuid::new_v4().to_string())
}

fn skill(
  name: &str,
  files: &[(&str, &str)],
) -> Skill {
  let mut contents = BTreeMap::new();
  for (path, content) in files {
    contents.insert((*path).to_owned(), (*content).to_owned());
  }
  Skill {
    name: name.to_owned(),
    files: contents,
  }
}

fn files(files: &[(&str, &str)]) -> BTreeMap<String, String> {
  skill("ignored", files).files
}

fn read(
  dir: &Path,
  id: &str,
) -> Option<String> {
  std::fs::read_to_string(dir.join(id)).ok()
}

#[tokio::test]
async fn create_then_get_round_trips_the_skill_files_through_contents() {
  let dir = temp_dir();
  let id = uuid::Uuid::new_v4().to_string();
  let saved = skill(
    "release-notes",
    &[
      ("SKILL.md", "# Release notes\n"),
      ("reference.md", "reference\n"),
      ("docs/guide.md", "guide\n"),
    ],
  );

  create(&dir, &id, &saved).await.unwrap();

  let read_back = get(&dir, &id).await.unwrap();
  assert_eq!(
    read_back,
    Some(SavedSkill {
      id: id.clone(),
      name: "release-notes".to_owned(),
      files: files(&[
        ("SKILL.md", "# Release notes\n"),
        ("reference.md", "reference\n"),
        ("docs/guide.md", "guide\n"),
      ]),
    })
  );
  let skill_dir = dir.join(&id);
  assert_eq!(
    read(&skill_dir, "meta.yaml").as_deref(),
    Some("name: release-notes\n")
  );
  assert_eq!(
    read(&skill_dir, "contents/SKILL.md").as_deref(),
    Some("# Release notes\n")
  );
  assert_eq!(
    read(&skill_dir, "contents/reference.md").as_deref(),
    Some("reference\n")
  );
  assert_eq!(
    read(&skill_dir, "contents/docs/guide.md").as_deref(),
    Some("guide\n")
  );
  let keys: Vec<&String> = read_back.as_ref().unwrap().files.keys().collect();
  assert_eq!(keys, ["SKILL.md", "docs/guide.md", "reference.md"]);
  std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test]
async fn files_beside_meta_and_contents_are_neither_read_nor_deleted() {
  let dir = temp_dir();
  let id = uuid::Uuid::new_v4().to_string();
  create(&dir, &id, &skill("release-notes", &[("SKILL.md", "one")]))
    .await
    .unwrap();
  let skill_dir = dir.join(&id);
  std::fs::write(skill_dir.join("README.md"), "notes").unwrap();

  assert_eq!(
    get(&dir, &id).await.unwrap().map(|saved| saved.files),
    Some(files(&[("SKILL.md", "one")]))
  );

  assert!(
    update(&dir, &id, &skill("renamed", &[("SKILL.md", "two")]))
      .await
      .unwrap()
  );

  assert_eq!(read(&skill_dir, "README.md").as_deref(), Some("notes"));
  assert_eq!(
    get(&dir, &id).await.unwrap().map(|saved| saved.files),
    Some(files(&[("SKILL.md", "two")]))
  );
  std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test]
async fn list_orders_by_name_then_id_and_skips_what_is_not_a_saved_skill() {
  let dir = temp_dir();
  create(&dir, &"aa".repeat(16), &skill("beta", &[("SKILL.md", "b")]))
    .await
    .unwrap();
  create(
    &dir,
    &"zz".repeat(16),
    &skill("alpha", &[("SKILL.md", "a")]),
  )
  .await
  .unwrap();
  std::fs::create_dir_all(dir.join(uuid::Uuid::new_v4().to_string())).unwrap();
  std::fs::write(dir.join("stray.txt"), "x").unwrap();
  std::fs::create_dir_all(dir.join(".git")).unwrap();
  std::fs::write(dir.join(".git").join("meta.yaml"), "name: git\n").unwrap();

  let listed = list(&dir).await.unwrap();

  let names: Vec<&str> = listed.iter().map(|saved| saved.name.as_str()).collect();
  assert_eq!(names, ["alpha", "beta"]);
  assert_eq!(list(&temp_dir().join("missing")).await.unwrap(), Vec::new());
  std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test]
async fn update_replaces_the_name_and_files_and_leaves_no_staging_folders() {
  let dir = temp_dir();
  let id = uuid::Uuid::new_v4().to_string();
  create(
    &dir,
    &id,
    &skill(
      "release-notes",
      &[
        ("SKILL.md", "one"),
        ("gone.md", "gone"),
        ("docs/gone.md", "gone"),
      ],
    ),
  )
  .await
  .unwrap();
  let skill_dir = dir.join(&id);

  assert!(
    update(
      &dir,
      &id,
      &skill("summary", &[("SKILL.md", "two"), ("docs/kept.md", "kept")])
    )
    .await
    .unwrap()
  );

  let saved = get(&dir, &id).await.unwrap().unwrap();
  assert_eq!(saved.name, "summary");
  assert_eq!(
    saved.files,
    files(&[("SKILL.md", "two"), ("docs/kept.md", "kept")])
  );
  assert_eq!(read(&skill_dir, "contents/gone.md"), None);
  assert_eq!(read(&skill_dir, "contents/docs/gone.md"), None);
  let entries: Vec<String> = std::fs::read_dir(&skill_dir)
    .unwrap()
    .map(|entry| entry.unwrap().file_name().into_string().unwrap())
    .collect();
  assert_eq!(entries.len(), 2);
  assert!(entries.contains(&"meta.yaml".to_owned()));
  assert!(entries.contains(&"contents".to_owned()));

  let unknown = uuid::Uuid::new_v4().to_string();
  assert!(
    !update(&dir, &unknown, &skill("x", &[("SKILL.md", "x")]))
      .await
      .unwrap()
  );
  assert_eq!(get(&dir, &unknown).await.unwrap(), None);
  assert!(!dir.join(&unknown).exists());
  std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test]
async fn delete_removes_the_skill_once() {
  let dir = temp_dir();
  let id = uuid::Uuid::new_v4().to_string();
  create(&dir, &id, &skill("release-notes", &[("SKILL.md", "one")]))
    .await
    .unwrap();

  assert!(delete(&dir, &id).await.unwrap());
  assert!(!dir.join(&id).exists());
  assert!(!delete(&dir, &id).await.unwrap());
  std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test]
async fn get_returns_a_file_added_by_hand() {
  let dir = temp_dir();
  let id = uuid::Uuid::new_v4().to_string();
  create(&dir, &id, &skill("release-notes", &[("SKILL.md", "one")]))
    .await
    .unwrap();
  std::fs::write(dir.join(&id).join("contents").join("extra.md"), "extra").unwrap();

  let saved = get(&dir, &id).await.unwrap().unwrap();

  assert_eq!(
    saved.files,
    files(&[("SKILL.md", "one"), ("extra.md", "extra")])
  );
  std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test]
async fn create_rejects_invalid_ids_missing_skill_md_and_existing_ids() {
  let dir = temp_dir();
  for id in ["../x", "new", "-x", "A"] {
    let result = create(&dir, id, &skill("release-notes", &[("SKILL.md", "x")])).await;
    assert!(
      matches!(result, Err(SkillFilesError::InvalidId(ref rejected)) if rejected == id),
      "id {id:?}"
    );
    assert_eq!(get(&dir, id).await.unwrap(), None);
  }
  assert!(!dir.exists());

  let missing = create(&dir, "abc", &skill("release-notes", &[("other.md", "x")])).await;
  assert!(
    matches!(
      missing,
      Err(SkillFilesError::Skill(SkillError::MissingSkillMd(_)))
    ),
    "missing SKILL.md"
  );
  assert!(!dir.exists());

  create(&dir, "abc", &skill("release-notes", &[("SKILL.md", "one")]))
    .await
    .unwrap();
  let existing = create(&dir, "abc", &skill("other", &[("SKILL.md", "two")])).await;
  assert!(matches!(existing, Err(SkillFilesError::Exists(ref id)) if id == "abc"));
  assert_eq!(
    get(&dir, "abc").await.unwrap().map(|saved| saved.name),
    Some("release-notes".to_owned())
  );
  std::fs::remove_dir_all(&dir).unwrap();
}
