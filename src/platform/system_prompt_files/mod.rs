//! Saved system prompts, one folder per system prompt under the Spark home directory.

#[cfg(test)]
mod test;

use std::io::ErrorKind;
use std::path::Path;
use std::path::PathBuf;

const META_FILE: &str = "meta.yaml";
const PROMPT_FILE: &str = "prompt.md";

/// A saved system prompt.
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub struct SystemPrompt {
  pub id: String,
  pub name: String,
  pub content: String,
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

/// A saved system prompt that could not be read, written or deleted, or a failed read, write or
/// delete.
#[derive(Debug, thiserror::Error)]
pub enum SystemPromptFilesError {
  /// The id is not usable as a system prompt directory name.
  #[error("invalid system prompt id {0:?}")]
  InvalidId(String),
  /// A system prompt with this id is already saved.
  #[error("system prompt {0} already exists")]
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
  /// A system prompt's files could not be deleted.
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
  #[error("unable to encode system prompt metadata")]
  Encode(#[source] serde_yaml_ng::Error),
}

/// Whether `id` can name a system prompt folder: 1 to 64 lowercase ASCII letters, digits or `-`,
/// not starting with `-`, and not `new`.
pub fn is_valid_id(id: &str) -> bool {
  (1..=64).contains(&id.len())
    && !id.starts_with('-')
    && id != "new"
    && id
      .bytes()
      .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

/// Every saved system prompt in `dir`, ordered by name and then id. Empty if `dir` does not exist.
pub async fn list(dir: &Path) -> Result<Vec<SystemPrompt>, SystemPromptFilesError> {
  let mut entries = match tokio::fs::read_dir(dir).await {
    Ok(entries) => entries,
    Err(source) if source.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
    Err(source) => {
      return Err(SystemPromptFilesError::Read {
        path: dir.to_owned(),
        source,
      });
    }
  };
  let mut system_prompts = Vec::new();
  loop {
    let entry = match entries.next_entry().await {
      Ok(Some(entry)) => entry,
      Ok(None) => break,
      Err(source) => {
        return Err(SystemPromptFilesError::Read {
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
        return Err(SystemPromptFilesError::Read {
          path: entry.path(),
          source,
        });
      }
    }
    if let Some(system_prompt) = read(dir, &id).await? {
      system_prompts.push(system_prompt);
    }
  }
  system_prompts.sort_by(|left, right| {
    left
      .name
      .cmp(&right.name)
      .then_with(|| left.id.cmp(&right.id))
  });
  Ok(system_prompts)
}

/// System prompt `id` from `dir`, or `None` if it is not saved or `id` is not a valid id.
pub async fn get(
  dir: &Path,
  id: &str,
) -> Result<Option<SystemPrompt>, SystemPromptFilesError> {
  if !is_valid_id(id) {
    return Ok(None);
  }
  read(dir, id).await
}

/// Saves a system prompt under `id`. Fails if one with `id` is already saved.
pub async fn create(
  dir: &Path,
  id: &str,
  name: &str,
  content: &str,
) -> Result<(), SystemPromptFilesError> {
  check_id(id)?;
  let prompt_dir = dir.join(id);
  match tokio::fs::try_exists(&prompt_dir).await {
    Ok(true) => return Err(SystemPromptFilesError::Exists(id.to_owned())),
    Ok(false) => {}
    Err(source) => {
      return Err(SystemPromptFilesError::Read {
        path: prompt_dir,
        source,
      });
    }
  }
  tokio::fs::create_dir_all(&prompt_dir)
    .await
    .map_err(|source| SystemPromptFilesError::Write {
      path: prompt_dir.clone(),
      source,
    })?;
  atomic_write(&prompt_dir.join(PROMPT_FILE), content.as_bytes()).await?;
  write_meta(&prompt_dir, name).await
}

/// Replaces the given fields of system prompt `id` and returns it, or `None` if it is not saved.
pub async fn update(
  dir: &Path,
  id: &str,
  name: Option<&str>,
  content: Option<&str>,
) -> Result<Option<SystemPrompt>, SystemPromptFilesError> {
  check_id(id)?;
  let prompt_dir = dir.join(id);
  if !exists(&prompt_dir.join(META_FILE)).await? {
    return Ok(None);
  }
  if let Some(content) = content {
    atomic_write(&prompt_dir.join(PROMPT_FILE), content.as_bytes()).await?;
  }
  if let Some(name) = name {
    write_meta(&prompt_dir, name).await?;
  }
  read(dir, id).await
}

/// Deletes system prompt `id`. Returns whether it was saved.
pub async fn delete(
  dir: &Path,
  id: &str,
) -> Result<bool, SystemPromptFilesError> {
  check_id(id)?;
  let prompt_dir = dir.join(id);
  if !exists(&prompt_dir.join(META_FILE)).await? {
    return Ok(false);
  }
  tokio::fs::remove_dir_all(&prompt_dir)
    .await
    .map_err(|source| SystemPromptFilesError::Delete {
      path: prompt_dir,
      source,
    })?;
  Ok(true)
}

fn check_id(id: &str) -> Result<(), SystemPromptFilesError> {
  if is_valid_id(id) {
    Ok(())
  } else {
    Err(SystemPromptFilesError::InvalidId(id.to_owned()))
  }
}

async fn read(
  dir: &Path,
  id: &str,
) -> Result<Option<SystemPrompt>, SystemPromptFilesError> {
  let prompt_dir = dir.join(id);
  let Some(meta) = read_meta(&prompt_dir.join(META_FILE)).await? else {
    return Ok(None);
  };
  let prompt_path = prompt_dir.join(PROMPT_FILE);
  let content = tokio::fs::read_to_string(&prompt_path)
    .await
    .map_err(|source| SystemPromptFilesError::Read {
      path: prompt_path,
      source,
    })?;
  Ok(Some(SystemPrompt {
    id: id.to_owned(),
    name: meta.name,
    content,
  }))
}

async fn read_meta(path: &Path) -> Result<Option<Meta>, SystemPromptFilesError> {
  let contents = match tokio::fs::read(path).await {
    Ok(contents) => contents,
    Err(source) if source.kind() == ErrorKind::NotFound => return Ok(None),
    Err(source) => {
      return Err(SystemPromptFilesError::Read {
        path: path.to_owned(),
        source,
      });
    }
  };
  serde_yaml_ng::from_slice(&contents)
    .map(Some)
    .map_err(|source| SystemPromptFilesError::Decode {
      path: path.to_owned(),
      source,
    })
}

async fn write_meta(
  prompt_dir: &Path,
  name: &str,
) -> Result<(), SystemPromptFilesError> {
  let encoded =
    serde_yaml_ng::to_string(&MetaRef { name }).map_err(SystemPromptFilesError::Encode)?;
  atomic_write(&prompt_dir.join(META_FILE), encoded.as_bytes()).await
}

async fn atomic_write(
  path: &Path,
  contents: &[u8],
) -> Result<(), SystemPromptFilesError> {
  let temp = path.with_extension(format!("{}.tmp", uuid::Uuid::new_v4()));
  tokio::fs::write(&temp, contents)
    .await
    .map_err(|source| SystemPromptFilesError::Write {
      path: temp.clone(),
      source,
    })?;
  tokio::fs::rename(&temp, path)
    .await
    .map_err(|source| SystemPromptFilesError::Write {
      path: path.to_owned(),
      source,
    })
}

async fn exists(path: &Path) -> Result<bool, SystemPromptFilesError> {
  tokio::fs::try_exists(path)
    .await
    .map_err(|source| SystemPromptFilesError::Read {
      path: path.to_owned(),
      source,
    })
}
