use crate::util::hex;
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

/// Bump to rebuild every package, e.g. when the build environment changes in
/// a way the recipes cannot see.
const FORGE_ABI: &str = "1";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecipeFile {
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub depends: Vec<String>,
    pub source: Option<Source>,
    /// Source kept in this repository instead of downloaded: a folder
    /// relative to the repository root. Its files are part of the build key.
    pub local: Option<String>,
    pub build: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub url: String,
    pub sha256: String,
    /// Name to store the download under, when the URL's last segment is not
    /// a good one (GitHub tag archives are all called v<version>.tar.gz).
    pub file: Option<String>,
    /// false for a source that is a single file, not an archive: it is
    /// copied into the source folder as it is.
    #[serde(default = "default_unpack")]
    pub unpack: bool,
}

fn default_unpack() -> bool {
    true
}

#[derive(Debug)]
pub struct Recipe {
    pub file: RecipeFile,
    /// The recipe's directory: recipe.toml plus any files the build uses.
    pub dir: PathBuf,
    /// The `local` source folder, resolved.
    pub local_dir: Option<PathBuf>,
    /// Hash of every file in the recipe's directory and its local source.
    content_hash: String,
}

impl Recipe {
    pub fn name(&self) -> &str {
        &self.file.name
    }
}

pub struct Repo {
    recipes: BTreeMap<String, Recipe>,
    keys: HashMap<String, String>,
}

impl Repo {
    pub fn load(root: &Path) -> Result<Self> {
        let recipes_dir = root.join("recipes");
        let mut recipes = BTreeMap::new();
        for entry in fs::read_dir(&recipes_dir)
            .with_context(|| format!("read {}", recipes_dir.display()))?
        {
            let dir = entry?.path();
            let manifest = dir.join("recipe.toml");
            if !manifest.is_file() {
                continue;
            }
            let text = fs::read_to_string(&manifest)?;
            let file: RecipeFile =
                toml::from_str(&text).with_context(|| format!("parse {}", manifest.display()))?;
            let dir_name = dir.file_name().unwrap().to_string_lossy().to_string();
            if file.name != dir_name {
                bail!(
                    "{}: name '{}' must match its directory '{}'",
                    manifest.display(),
                    file.name,
                    dir_name
                );
            }
            let mut content_hash = hash_dir(&dir)?;
            let local_dir = match (&file.local, &file.source) {
                (Some(_), Some(_)) => bail!("{}: has both a source and a local source", manifest.display()),
                (Some(local), None) => {
                    let local_dir = root.join(local);
                    if !local_dir.is_dir() {
                        bail!("{}: local source {} does not exist", manifest.display(), local_dir.display());
                    }
                    content_hash.push_str(&hash_dir(&local_dir)?);
                    Some(local_dir)
                }
                (None, _) => None,
            };
            recipes.insert(
                file.name.clone(),
                Recipe {
                    file,
                    dir,
                    local_dir,
                    content_hash,
                },
            );
        }
        let mut repo = Repo {
            recipes,
            keys: HashMap::new(),
        };
        for recipe in repo.recipes.values() {
            for dep in &recipe.file.depends {
                if !repo.recipes.contains_key(dep) {
                    bail!("recipe '{}' depends on unknown recipe '{dep}'", recipe.name());
                }
            }
        }
        let all: Vec<String> = repo.recipes.keys().cloned().collect();
        for name in repo.closure(&all)?.iter().map(|r| r.name().to_string()).collect::<Vec<_>>() {
            let recipe = &repo.recipes[&name];
            let mut hasher = Sha256::new();
            hasher.update(FORGE_ABI);
            hasher.update(&recipe.content_hash);
            let mut deps = recipe.file.depends.clone();
            deps.sort();
            for dep in deps {
                hasher.update(&dep);
                hasher.update(&repo.keys[&dep]);
            }
            let key = hex(&hasher.finalize());
            repo.keys.insert(name, key);
        }
        Ok(repo)
    }

    pub fn get(&self, name: &str) -> Result<&Recipe> {
        self.recipes
            .get(name)
            .with_context(|| format!("no recipe named '{name}'"))
    }

    pub fn all(&self) -> impl Iterator<Item = &Recipe> {
        self.recipes.values()
    }

    /// Build key: changes when the recipe, its files or any dependency change.
    pub fn key(&self, name: &str) -> &str {
        &self.keys[name]
    }

    /// The recipes and everything they depend on, dependencies first.
    pub fn closure(&self, names: &[String]) -> Result<Vec<&Recipe>> {
        #[derive(PartialEq)]
        enum Mark {
            Visiting,
            Done,
        }
        fn visit<'a>(
            repo: &'a Repo,
            name: &str,
            marks: &mut HashMap<String, Mark>,
            order: &mut Vec<&'a Recipe>,
            path: &mut Vec<String>,
        ) -> Result<()> {
            match marks.get(name) {
                Some(Mark::Done) => return Ok(()),
                Some(Mark::Visiting) => {
                    bail!("dependency cycle: {} -> {name}", path.join(" -> "))
                }
                None => {}
            }
            let recipe = repo.get(name)?;
            marks.insert(name.to_string(), Mark::Visiting);
            path.push(name.to_string());
            for dep in &recipe.file.depends {
                visit(repo, dep, marks, order, path)?;
            }
            path.pop();
            marks.insert(name.to_string(), Mark::Done);
            order.push(recipe);
            Ok(())
        }
        let mut marks = HashMap::new();
        let mut order = Vec::new();
        for name in names {
            visit(self, name, &mut marks, &mut order, &mut Vec::new())?;
        }
        Ok(order)
    }
}

fn hash_dir(dir: &Path) -> Result<String> {
    fn collect(dir: &Path, base: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
        for entry in fs::read_dir(dir)? {
            let path = entry?.path();
            // Finder drops .DS_Store into any folder it opens; target/ is
            // cargo's output when someone builds a local source by hand.
            if path.file_name().is_some_and(|n| n == ".DS_Store" || n == "target") {
                continue;
            }
            if path.is_dir() {
                collect(&path, base, out)?;
            } else {
                out.push(path.strip_prefix(base)?.to_path_buf());
            }
        }
        Ok(())
    }
    let mut files = Vec::new();
    collect(dir, dir, &mut files)?;
    files.sort();
    let mut hasher = Sha256::new();
    for rel in files {
        let bytes = fs::read(dir.join(&rel))?;
        hasher.update(rel.to_string_lossy().as_bytes());
        hasher.update([0]);
        hasher.update((bytes.len() as u64).to_le_bytes());
        hasher.update(&bytes);
    }
    Ok(hex(&hasher.finalize()))
}
