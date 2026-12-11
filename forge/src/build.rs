use crate::recipe::{Recipe, Repo, Source};
use crate::util::{fresh_dir, pack, remove_path, run, sha256_file, tail, unpack};
use anyhow::{Context, Result, bail};
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const TARGET: &str = "x86_64-linux-gnu";

/// Where everything lives. `out/` is on the host; `work` is scratch space that
/// should be a fast, case-sensitive filesystem (a tmpfs in the toolbox).
pub struct Layout {
    pub out: PathBuf,
    pub sources: PathBuf,
    pub pkgs: PathBuf,
    pub logs: PathBuf,
    pub work: PathBuf,
}

impl Layout {
    pub fn new(root: PathBuf) -> Result<Self> {
        let out = root.join("out");
        let work = std::env::var_os("FORGE_WORK")
            .map(PathBuf::from)
            .unwrap_or_else(|| out.join("work"));
        let layout = Layout {
            sources: out.join("sources"),
            pkgs: out.join("pkgs"),
            logs: out.join("logs"),
            out,
            work,
        };
        for dir in [&layout.sources, &layout.pkgs, &layout.logs, &layout.work] {
            fs::create_dir_all(dir)?;
        }
        Ok(layout)
    }

    pub fn package(&self, repo: &Repo, name: &str) -> PathBuf {
        self.pkgs
            .join(format!("{name}-{}.tar.zst", &repo.key(name)[..16]))
    }
}

/// Builds the recipes and their dependencies, skipping the ones whose build
/// key already has a package.
pub fn build(repo: &Repo, layout: &Layout, names: &[String]) -> Result<()> {
    for recipe in repo.closure(names)? {
        build_one(repo, layout, recipe)?;
    }
    Ok(())
}

/// Paths only the `filesystem` recipe may create: with a merged /usr they are
/// symlinks, and a package shipping a real directory there would replace them.
const RESERVED: &[&str] = &["bin", "sbin", "lib", "lib64", "usr/sbin", "usr/lib64"];

fn build_one(repo: &Repo, layout: &Layout, recipe: &Recipe) -> Result<()> {
    let name = recipe.name();
    let version = &recipe.file.version;
    let package = layout.package(repo, name);
    if package.exists() {
        println!("  cached  {name} {version}");
        return Ok(());
    }
    println!("  build   {name} {version}");

    let work = layout.work.join(format!("{name}-{}", &repo.key(name)[..16]));
    fresh_dir(&work)?;
    let src = work.join("src");
    let sysroot = work.join("sysroot");
    let destdir = work.join("dest");
    for dir in [&src, &sysroot, &destdir] {
        fs::create_dir_all(dir)?;
    }

    if let Some(source) = &recipe.file.source {
        let tarball = fetch(layout, source)?;
        run(Command::new("tar")
            .arg("--extract")
            .arg("--no-same-owner")
            .arg("--strip-components=1")
            .arg("--file")
            .arg(&tarball)
            .arg("--directory")
            .arg(&src))?;
    }

    // The sysroot holds every dependency, so the build compiles and links
    // against what we built, not against the toolbox's own libraries.
    for dep in repo.closure(&recipe.file.depends)? {
        unpack(&layout.package(repo, dep.name()), &sysroot)?;
    }

    let log_path = layout.logs.join(format!("{name}.log"));
    let log = File::create(&log_path)?;
    let jobs = std::thread::available_parallelism().map_or(1, |n| n.get());
    let status = Command::new("bash")
        .args(["-e", "-u", "-o", "pipefail", "-c", &recipe.file.build])
        .current_dir(&src)
        .env("SRC", &src)
        .env("SYSROOT", &sysroot)
        .env("DESTDIR", &destdir)
        .env("FILES", &recipe.dir)
        .env("TARGET", TARGET)
        .env("CROSS_COMPILE", format!("{TARGET}-"))
        .env("JOBS", jobs.to_string())
        .env("PKG_NAME", name)
        .env("PKG_VERSION", version)
        .stdin(Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log)
        .status()
        .context("failed to start bash")?;
    if !status.success() {
        bail!(
            "{name} failed ({status}). Last lines of {}:\n{}",
            log_path.display(),
            tail(&log_path, 60)
        );
    }

    if name != "filesystem" {
        for reserved in RESERVED {
            if fs::symlink_metadata(destdir.join(reserved)).is_ok() {
                bail!("{name} installed /{reserved}, which only the filesystem recipe may create");
            }
        }
    }

    let partial = package.with_extension("partial");
    pack(&destdir, &partial)?;
    fs::rename(&partial, &package)?;
    remove_path(&work)?;
    println!("          -> {}", package.display());
    Ok(())
}

/// Downloads a source tarball once and refuses it unless its sha256 matches.
fn fetch(layout: &Layout, source: &Source) -> Result<PathBuf> {
    let file_name = source
        .url
        .rsplit('/')
        .next()
        .filter(|n| !n.is_empty())
        .with_context(|| format!("no file name in {}", source.url))?;
    let path = layout.sources.join(file_name);
    if path.exists() {
        verify(&path, &source.sha256)?;
        return Ok(path);
    }
    println!("  fetch   {}", source.url);
    let partial = path.with_extension("part");
    run(Command::new("curl")
        .args(["--fail", "--location", "--silent", "--show-error", "--retry", "3"])
        .arg("--output")
        .arg(&partial)
        .arg(&source.url))?;
    if let Err(e) = verify(&partial, &source.sha256) {
        remove_path(&partial)?;
        return Err(e);
    }
    fs::rename(&partial, &path)?;
    Ok(path)
}

fn verify(path: &Path, expected: &str) -> Result<()> {
    let actual = sha256_file(path)?;
    if actual != expected {
        bail!(
            "checksum mismatch for {}: expected {expected}, got {actual}",
            path.display()
        );
    }
    Ok(())
}
