use std::path::Path;
use std::path::PathBuf;

use super::SystemPrompt;
use super::SystemPromptFilesError;
use super::create;
use super::delete;
use super::get;
use super::list;
use super::update;

fn temp_dir() -> PathBuf {
  std::env::temp_dir().join(uuid::Uuid::new_v4().to_string())
}

fn read(
  dir: &Path,
  id: &str,
) -> Option<String> {
  std::fs::read_to_string(dir.join(id)).ok()
}

#[tokio::test]
async fn create_then_get_round_trips_the_content_and_name() {
  let dir = temp_dir();
  let id = uuid::Uuid::new_v4().to_string();
  let content = "---\nBe concise.\n";

  create(&dir, &id, "Concise", content).await.unwrap();

  assert_eq!(
    get(&dir, &id).await.unwrap(),
    Some(SystemPrompt {
      id: id.clone(),
      name: "Concise".to_owned(),
      content: content.to_owned(),
    })
  );
  let prompt_dir = dir.join(&id);
  assert_eq!(read(&prompt_dir, "prompt.md").as_deref(), Some(content));
  assert_eq!(
    read(&prompt_dir, "meta.yaml").as_deref(),
    Some("name: Concise\n")
  );
  std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test]
async fn update_replaces_only_the_given_fields() {
  let dir = temp_dir();
  let id = uuid::Uuid::new_v4().to_string();
  create(&dir, &id, "Concise", "original\n").await.unwrap();
  let prompt_dir = dir.join(&id);

  let renamed = update(&dir, &id, Some("Brief"), None).await.unwrap();
  assert_eq!(renamed.map(|saved| saved.name), Some("Brief".to_owned()));
  assert_eq!(
    read(&prompt_dir, "prompt.md").as_deref(),
    Some("original\n")
  );
  assert_eq!(
    read(&prompt_dir, "meta.yaml").as_deref(),
    Some("name: Brief\n")
  );

  let rewritten = update(&dir, &id, None, Some("changed\n")).await.unwrap();
  assert_eq!(
    rewritten.map(|saved| saved.content),
    Some("changed\n".to_owned())
  );
  assert_eq!(read(&prompt_dir, "prompt.md").as_deref(), Some("changed\n"));
  assert_eq!(
    read(&prompt_dir, "meta.yaml").as_deref(),
    Some("name: Brief\n")
  );

  let unknown = uuid::Uuid::new_v4().to_string();
  assert_eq!(update(&dir, &unknown, Some("x"), None).await.unwrap(), None);
  assert!(!dir.join(&unknown).exists());
  std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test]
async fn delete_removes_the_system_prompt_once() {
  let dir = temp_dir();
  let id = uuid::Uuid::new_v4().to_string();
  create(&dir, &id, "Concise", "content").await.unwrap();

  assert!(delete(&dir, &id).await.unwrap());
  assert!(!dir.join(&id).exists());
  assert!(!delete(&dir, &id).await.unwrap());
  std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test]
async fn list_orders_by_name_then_id_and_skips_what_is_not_a_saved_system_prompt() {
  let dir = temp_dir();
  create(&dir, &"aa".repeat(16), "beta", "b").await.unwrap();
  create(&dir, &"zz".repeat(16), "alpha", "a").await.unwrap();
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
async fn get_returns_a_prompt_edited_by_hand() {
  let dir = temp_dir();
  let id = uuid::Uuid::new_v4().to_string();
  create(&dir, &id, "Concise", "content").await.unwrap();
  std::fs::write(dir.join(&id).join("prompt.md"), "hand edited").unwrap();

  assert_eq!(
    get(&dir, &id).await.unwrap().map(|saved| saved.content),
    Some("hand edited".to_owned())
  );
  std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test]
async fn invalid_ids_are_rejected_before_the_disk_is_touched() {
  let dir = temp_dir();
  for id in ["../x", "new", "-x", "A"] {
    let created = create(&dir, id, "Concise", "content").await;
    assert!(
      matches!(created, Err(SystemPromptFilesError::InvalidId(ref rejected)) if rejected == id),
      "create id {id:?}"
    );
    assert_eq!(get(&dir, id).await.unwrap(), None);
    assert!(matches!(
      update(&dir, id, Some("x"), None).await,
      Err(SystemPromptFilesError::InvalidId(_))
    ));
    assert!(matches!(
      delete(&dir, id).await,
      Err(SystemPromptFilesError::InvalidId(_))
    ));
  }
  assert!(!dir.exists());
}
