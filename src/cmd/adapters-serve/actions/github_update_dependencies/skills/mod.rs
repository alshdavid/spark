use std::collections::BTreeMap;

use anyhow::Context;
use include_dir::Dir;
use include_dir::include_dir;

use crate::platform::skill::Skill;

static SKILLS_DIR: Dir<'static> = include_dir!(
  "$CARGO_MANIFEST_DIR/src/cmd/adapters-serve/actions/github_update_dependencies/skills"
);

/// The embedded skills, one per subdirectory of this directory.
pub fn all() -> anyhow::Result<Vec<Skill>> {
  let mut skills = Vec::new();
  for skill_dir in SKILLS_DIR.dirs() {
    let root = skill_dir.path();
    let name = root
      .to_str()
      .with_context(|| format!("skill name {} is not UTF-8", root.display()))?;
    let mut files = BTreeMap::new();
    let mut pending = vec![skill_dir];
    while let Some(dir) = pending.pop() {
      pending.extend(dir.dirs());
      for file in dir.files() {
        let path = file.path();
        let relative = path
          .strip_prefix(root)
          .with_context(|| format!("skill file {} is outside its skill", path.display()))?
          .to_str()
          .with_context(|| format!("skill file path {} is not UTF-8", path.display()))?;
        let contents = file
          .contents_utf8()
          .with_context(|| format!("skill file {} is not UTF-8", path.display()))?;
        files.insert(relative.to_owned(), contents.to_owned());
      }
    }
    skills.push(Skill {
      name: name.to_owned(),
      files,
    });
  }
  Ok(skills)
}
