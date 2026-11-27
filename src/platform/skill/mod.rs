#[cfg(test)]
mod test;

use std::collections::BTreeMap;
use std::collections::HashSet;
use std::path::Component;
use std::path::Path;
use std::path::PathBuf;

const SKILL_MD: &str = "SKILL.md";
/// Longest skill name, in bytes.
const MAX_NAME_LEN: usize = 64;

/// A skill: a directory holding `SKILL.md` and its supporting files.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Skill {
  /// Directory name: 1 to 64 lowercase ASCII letters, digits or `-`.
  pub name: String,
  /// File contents keyed by path relative to the skill directory. Must include `SKILL.md`.
  pub files: BTreeMap<String, String>,
}

/// A skill that cannot be written, or a failed write.
#[derive(Debug, thiserror::Error)]
pub enum SkillError {
  /// The name is not usable as a skill directory name.
  #[error("invalid skill name {0:?}: use 1 to 64 lowercase letters, digits or '-'")]
  InvalidName(String),
  /// Two skills share a name.
  #[error("duplicate skill name {0}")]
  DuplicateName(String),
  /// The skill's files do not include `SKILL.md`.
  #[error("skill {0} has no SKILL.md")]
  MissingSkillMd(String),
  /// A file path is empty, absolute, or steps outside the skill directory.
  #[error("skill {name} has invalid file path {path:?}: use a relative path without '.' or '..'")]
  InvalidPath { name: String, path: String },
  /// A directory the skill would be written to already exists.
  #[error("skill directory {} already exists", .0.display())]
  Exists(PathBuf),
  /// A directory or file could not be written.
  #[error("unable to write {}", .path.display())]
  Write {
    path: PathBuf,
    #[source]
    source: std::io::Error,
  },
  /// A directory or file could not be read.
  #[error("unable to read {}", .path.display())]
  Read {
    path: PathBuf,
    #[source]
    source: std::io::Error,
  },
}

/// Whether `name` can name a skill directory: 1 to 64 lowercase ASCII letters, digits or `-`.
pub fn is_valid_name(name: &str) -> bool {
  (1..=MAX_NAME_LEN).contains(&name.len())
    && name
      .bytes()
      .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

/// Checks that every skill can be written by [`write`] without leaving its own directory.
pub fn validate(skills: &[Skill]) -> Result<(), SkillError> {
  let mut names = HashSet::new();
  for skill in skills {
    let name = skill.name.as_str();
    if !is_valid_name(name) {
      return Err(SkillError::InvalidName(skill.name.clone()));
    }
    if !names.insert(name) {
      return Err(SkillError::DuplicateName(skill.name.clone()));
    }
    if !skill.files.contains_key(SKILL_MD) {
      return Err(SkillError::MissingSkillMd(skill.name.clone()));
    }
    for path in skill.files.keys() {
      let relative = !path.is_empty()
        && Path::new(path)
          .components()
          .all(|component| matches!(component, Component::Normal(_)));
      if !relative {
        return Err(SkillError::InvalidPath {
          name: skill.name.clone(),
          path: path.clone(),
        });
      }
    }
  }
  Ok(())
}

/// Validates `skills`, then writes each to `dir/{name}/`. Returns the skill directories in order.
pub async fn write(
  dir: &Path,
  skills: &[Skill],
) -> Result<Vec<PathBuf>, SkillError> {
  validate(skills)?;
  for skill in skills {
    let skill_dir = dir.join(&skill.name);
    match tokio::fs::try_exists(&skill_dir).await {
      Ok(true) => return Err(SkillError::Exists(skill_dir)),
      Ok(false) => {}
      Err(source) => {
        return Err(SkillError::Write {
          path: skill_dir,
          source,
        });
      }
    }
  }
  let mut skill_dirs = Vec::with_capacity(skills.len());
  for skill in skills {
    let skill_dir = dir.join(&skill.name);
    for (path, content) in &skill.files {
      let file = skill_dir.join(path);
      if let Some(parent) = file.parent() {
        tokio::fs::create_dir_all(parent)
          .await
          .map_err(|source| SkillError::Write {
            path: parent.to_owned(),
            source,
          })?;
      }
      tokio::fs::write(&file, content)
        .await
        .map_err(|source| SkillError::Write { path: file, source })?;
    }
    skill_dirs.push(skill_dir);
  }
  Ok(skill_dirs)
}

/// Every regular file under `root`, keyed by its path below `root` with components joined by `/`.
/// Symbolic links are skipped.
pub async fn read_files(root: &Path) -> Result<BTreeMap<String, String>, SkillError> {
  let mut files = BTreeMap::new();
  let mut directories = vec![root.to_owned()];
  while let Some(directory) = directories.pop() {
    let mut entries = tokio::fs::read_dir(&directory)
      .await
      .map_err(|source| SkillError::Read {
        path: directory.clone(),
        source,
      })?;
    loop {
      let entry = match entries.next_entry().await {
        Ok(Some(entry)) => entry,
        Ok(None) => break,
        Err(source) => {
          return Err(SkillError::Read {
            path: directory.clone(),
            source,
          });
        }
      };
      let path = entry.path();
      let file_kind = entry.file_type().await.map_err(|source| SkillError::Read {
        path: path.clone(),
        source,
      })?;
      if file_kind.is_dir() {
        directories.push(path);
        continue;
      }
      if !file_kind.is_file() {
        continue;
      }
      let contents = tokio::fs::read_to_string(&path)
        .await
        .map_err(|source| SkillError::Read {
          path: path.clone(),
          source,
        })?;
      let key = file_key(root, &path)?;
      files.insert(key, contents);
    }
  }
  Ok(files)
}

fn file_key(
  root: &Path,
  path: &Path,
) -> Result<String, SkillError> {
  let invalid = || SkillError::Read {
    path: path.to_owned(),
    source: std::io::Error::new(std::io::ErrorKind::InvalidData, "file name is not UTF-8"),
  };
  let relative = path.strip_prefix(root).map_err(|_| invalid())?;
  let mut key = String::new();
  for (index, component) in relative.components().enumerate() {
    let name = component.as_os_str().to_str().ok_or_else(invalid)?;
    if index > 0 {
      key.push('/');
    }
    key.push_str(name);
  }
  Ok(key)
}
