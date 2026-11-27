//! Saved skills, one folder per skill under the Spark home directory.

#[cfg(test)]
mod test;

use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::Path;
use std::path::PathBuf;

use crate::platform::skill;
use crate::platform::skill::Skill;
use crate::platform::skill::SkillError;

const META_FILE: &str = "meta.yaml";
const CONTENTS_DIR: &str = "contents";

/// A saved skill.
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub struct SavedSkill {
  pub id: String,
  pub name: String,
  /// File contents keyed by path relative to the skill directory.
  pub files: BTreeMap<String, String>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Meta {
  name: String,
}

#[derive(serde::Serialize)]
struct MetaRef<'a> {
  name: &'a str,
}

/// A saved skill that could not be read, written or deleted, or a failed read, write or delete.
#[derive(Debug, thiserror::Error)]
pub enum SkillFilesError {
  /// The id is not usable as a skill directory name.
  #[error("invalid skill id {0:?}")]
  InvalidId(String),
  /// A skill with this id is already saved.
  #[error("skill {0} already exists")]
  Exists(String),
  /// A file or directory could not be read.
  #[error("unable to read {}", .path.display())]
  Read {
    path: PathBuf,
    #[source]
    source: std::io::Error,
  },
  /// A file or directory could not be written.
  #[error("unable to write {}", .path.display())]
  Write {
    path: PathBuf,
    #[source]
    source: std::io::Error,
  },
  /// A skill's files could not be deleted.
  #[error("unable to delete {}", .path.display())]
  Delete {
    path: PathBuf,
    #[source]
    source: std::io::Error,
  },
  /// A `meta.yaml` is not valid.
  #[error("unable to decode {}", .path.display())]
  Decode {
    path: PathBuf,
    #[source]
    source: serde_yaml_ng::Error,
  },
  /// A `meta.yaml` could not be encoded.
  #[error("unable to encode skill metadata")]
  Encode(#[source] serde_yaml_ng::Error),
  /// The skill or its files are not a valid skill.
  #[error("unable to read or write skill")]
  Skill(#[source] SkillError),
}

/// Whether `id` can name a skill folder: 1 to 64 lowercase ASCII letters, digits or `-`, not
/// starting with `-`, and not `new`.
pub fn is_valid_id(id: &str) -> bool {
  (1..=64).contains(&id.len())
    && !id.starts_with('-')
    && id != "new"
    && id
      .bytes()
      .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

/// Every saved skill in `dir`, ordered by name and then id. Empty if `dir` does not exist.
pub async fn list(dir: &Path) -> Result<Vec<SavedSkill>, SkillFilesError> {
  let mut entries = match tokio::fs::read_dir(dir).await {
    Ok(entries) => entries,
    Err(source) if source.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
    Err(source) => {
      return Err(SkillFilesError::Read {
        path: dir.to_owned(),
        source,
      });
    }
  };
  let mut skills = Vec::new();
  loop {
    let entry = match entries.next_entry().await {
      Ok(Some(entry)) => entry,
      Ok(None) => break,
      Err(source) => {
        return Err(SkillFilesError::Read {
          path: dir.to_owned(),
          source,
        });
      }
    };
    let Ok(id) = entry.file_name().into_string() else {
      continue;
    };
    if !is_valid_id(&id) {
      continue;
    }
    match entry.file_type().await {
      Ok(file_kind) if file_kind.is_dir() => {}
      Ok(_) => continue,
      Err(source) => {
        return Err(SkillFilesError::Read {
          path: entry.path(),
          source,
        });
      }
    }
    if let Some(skill) = read(dir, &id).await? {
      skills.push(skill);
    }
  }
  skills.sort_by(|left, right| {
    left
      .name
      .cmp(&right.name)
      .then_with(|| left.id.cmp(&right.id))
  });
  Ok(skills)
}

/// Skill `id` from `dir`, or `None` if it is not saved or `id` is not a valid id.
pub async fn get(
  dir: &Path,
  id: &str,
) -> Result<Option<SavedSkill>, SkillFilesError> {
  if !is_valid_id(id) {
    return Ok(None);
  }
  read(dir, id).await
}

/// Saves a skill under `id`. Fails if one with `id` is already saved.
pub async fn create(
  dir: &Path,
  id: &str,
  skill: &Skill,
) -> Result<(), SkillFilesError> {
  check_id(id)?;
  skill::validate(std::slice::from_ref(skill)).map_err(SkillFilesError::Skill)?;
  let skill_dir = dir.join(id);
  match tokio::fs::try_exists(&skill_dir).await {
    Ok(true) => return Err(SkillFilesError::Exists(id.to_owned())),
    Ok(false) => {}
    Err(source) => {
      return Err(SkillFilesError::Read {
        path: skill_dir,
        source,
      });
    }
  }
  tokio::fs::create_dir_all(&skill_dir)
    .await
    .map_err(|source| SkillFilesError::Write {
      path: skill_dir.clone(),
      source,
    })?;
  write_contents(&skill_dir, skill).await?;
  write_meta(&skill_dir, &skill.name).await
}

/// Replaces the name and files of skill `id`. Returns whether it was saved.
pub async fn update(
  dir: &Path,
  id: &str,
  skill: &Skill,
) -> Result<bool, SkillFilesError> {
  check_id(id)?;
  skill::validate(std::slice::from_ref(skill)).map_err(SkillFilesError::Skill)?;
  let skill_dir = dir.join(id);
  if !exists(&skill_dir.join(META_FILE)).await? {
    return Ok(false);
  }
  write_contents(&skill_dir, skill).await?;
  write_meta(&skill_dir, &skill.name).await?;
  Ok(true)
}

/// Deletes skill `id`. Returns whether it was saved.
pub async fn delete(
  dir: &Path,
  id: &str,
) -> Result<bool, SkillFilesError> {
  check_id(id)?;
  let skill_dir = dir.join(id);
  if !exists(&skill_dir.join(META_FILE)).await? {
    return Ok(false);
  }
  tokio::fs::remove_dir_all(&skill_dir)
    .await
    .map_err(|source| SkillFilesError::Delete {
      path: skill_dir,
      source,
    })?;
  Ok(true)
}

fn check_id(id: &str) -> Result<(), SkillFilesError> {
  if is_valid_id(id) {
    Ok(())
  } else {
    Err(SkillFilesError::InvalidId(id.to_owned()))
  }
}

async fn read(
  dir: &Path,
  id: &str,
) -> Result<Option<SavedSkill>, SkillFilesError> {
  let skill_dir = dir.join(id);
  let meta_path = skill_dir.join(META_FILE);
  let Some(meta) = read_meta(&meta_path).await? else {
    return Ok(None);
  };
  let files = skill::read_files(&skill_dir.join(CONTENTS_DIR))
    .await
    .map_err(SkillFilesError::Skill)?;
  let skill = Skill {
    name: meta.name,
    files,
  };
  skill::validate(std::slice::from_ref(&skill)).map_err(SkillFilesError::Skill)?;
  Ok(Some(SavedSkill {
    id: id.to_owned(),
    name: skill.name,
    files: skill.files,
  }))
}

async fn read_meta(path: &Path) -> Result<Option<Meta>, SkillFilesError> {
  let contents = match tokio::fs::read(path).await {
    Ok(contents) => contents,
    Err(source) if source.kind() == ErrorKind::NotFound => return Ok(None),
    Err(source) => {
      return Err(SkillFilesError::Read {
        path: path.to_owned(),
        source,
      });
    }
  };
  serde_yaml_ng::from_slice(&contents)
    .map(Some)
    .map_err(|source| SkillFilesError::Decode {
      path: path.to_owned(),
      source,
    })
}

/// Writes the skill's files beside the existing ones, then replaces `<skill_dir>/contents`.
async fn write_contents(
  skill_dir: &Path,
  skill: &Skill,
) -> Result<(), SkillFilesError> {
  let stage = skill_dir.join(format!(".{}.tmp", uuid::Uuid::new_v4()));
  skill::write(&stage, std::slice::from_ref(skill))
    .await
    .map_err(SkillFilesError::Skill)?;
  let contents_dir = skill_dir.join(CONTENTS_DIR);
  let old_dir = skill_dir.join(format!(".{}.old", uuid::Uuid::new_v4()));
  if exists(&contents_dir).await? {
    tokio::fs::rename(&contents_dir, &old_dir)
      .await
      .map_err(|source| SkillFilesError::Write {
        path: contents_dir.clone(),
        source,
      })?;
  }
  let staged_skill = stage.join(&skill.name);
  tokio::fs::rename(&staged_skill, &contents_dir)
    .await
    .map_err(|source| SkillFilesError::Write {
      path: contents_dir,
      source,
    })?;
  tokio::fs::remove_dir(&stage)
    .await
    .map_err(|source| SkillFilesError::Delete {
      path: stage,
      source,
    })?;
  if exists(&old_dir).await? {
    tokio::fs::remove_dir_all(&old_dir)
      .await
      .map_err(|source| SkillFilesError::Delete {
        path: old_dir,
        source,
      })?;
  }
  Ok(())
}

async fn write_meta(
  skill_dir: &Path,
  name: &str,
) -> Result<(), SkillFilesError> {
  let encoded = serde_yaml_ng::to_string(&MetaRef { name }).map_err(SkillFilesError::Encode)?;
  atomic_write(&skill_dir.join(META_FILE), encoded.as_bytes()).await
}

async fn atomic_write(
  path: &Path,
  contents: &[u8],
) -> Result<(), SkillFilesError> {
  let temp = path.with_extension(format!("{}.tmp", uuid::Uuid::new_v4()));
  tokio::fs::write(&temp, contents)
    .await
    .map_err(|source| SkillFilesError::Write {
      path: temp.clone(),
      source,
    })?;
  tokio::fs::rename(&temp, path)
    .await
    .map_err(|source| SkillFilesError::Write {
      path: path.to_owned(),
      source,
    })
}

async fn exists(path: &Path) -> Result<bool, SkillFilesError> {
  tokio::fs::try_exists(path)
    .await
    .map_err(|source| SkillFilesError::Read {
      path: path.to_owned(),
      source,
    })
}
