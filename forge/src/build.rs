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
        if !source.unpack {
            fs::copy(&tarball, src.join(tarball.file_name().unwrap()))?;
        } else {
            run(Command::new("tar")
                .arg("--extract")
                .arg("--no-same-owner")
                .arg("--strip-components=1")
                .arg("--file")
                .arg(&tarball)
                .arg("--directory")
                .arg(&src))?;
        }
    }

    if let Some(local) = &recipe.local_dir {
        run(Command::new("rsync")
            .args(["-a", "--exclude=target/", "--exclude=.DS_Store"])
            .arg(format!("{}/", local.display()))
            .arg(&src))?;
    }

    // The sysroot holds every dependency, so the build compiles and links
    // against what we built, not against the toolbox's own libraries.
    for dep in repo.closure(&recipe.file.depends)? {
        unpack(&layout.package(repo, dep.name()), &sysroot)?;
    }

    let toolchain = write_toolchain(&work, &sysroot)?;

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
        .env("TOOLCHAIN_ENV", &toolchain.env)
        .env("MESON_CROSS_FILE", &toolchain.meson)
        .env("CMAKE_CROSS_TOOLCHAIN", &toolchain.cmake)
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
            let path = destdir.join(reserved);
            let Ok(meta) = fs::symlink_metadata(&path) else { continue };
            // Build systems often create these empty; that is harmless.
            if meta.is_dir() && fs::read_dir(&path)?.next().is_none() {
                fs::remove_dir(&path)?;
                continue;
            }
            let contents: Vec<String> = fs::read_dir(&path)
                .map(|d| d.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).collect())
                .unwrap_or_default();
            bail!(
                "{name} installed /{reserved} ({}), which only the filesystem recipe may create",
                contents.join(", ")
            );
        }
    }

    let partial = package.with_extension("partial");
    pack(&destdir, &partial)?;
    fs::rename(&partial, &package)?;
    remove_path(&work)?;
    println!("          -> {}", package.display());
    Ok(())
}

/// Rust's name for TARGET.
const RUST_TARGET: &str = "x86_64-unknown-linux-gnu";

/// The files a recipe points a build system at to build for the target
/// against its sysroot.
struct Toolchain {
    /// A shell file to `source`: autotools, plain make, cargo.
    env: PathBuf,
    /// A Meson cross file.
    meson: PathBuf,
    /// A CMake toolchain file.
    cmake: PathBuf,
}

/// Writes the ways a recipe can point a build system at the target and its
/// sysroot. They are opt-in, so the kernel's host tools keep finding the
/// toolbox's own libraries: the CMake file is exported as
/// CMAKE_CROSS_TOOLCHAIN, never as CMAKE_TOOLCHAIN_FILE, which CMake would
/// read from the environment on its own.
fn write_toolchain(work: &Path, sysroot: &Path) -> Result<Toolchain> {
    let sysroot = sysroot.display();
    let pkg_libdir = format!("{sysroot}/usr/lib/pkgconfig:{sysroot}/usr/share/pkgconfig");
    let env_path = work.join("toolchain.env");
    fs::write(
        &env_path,
        format!(
            "export CC='{TARGET}-gcc --sysroot={sysroot}'\n\
             export CXX='{TARGET}-g++ --sysroot={sysroot}'\n\
             export AR={TARGET}-ar RANLIB={TARGET}-ranlib STRIP={TARGET}-strip\n\
             export NM={TARGET}-nm OBJCOPY={TARGET}-objcopy LD={TARGET}-ld\n\
             export PKG_CONFIG=pkg-config PKG_CONFIG_PATH=\n\
             export PKG_CONFIG_SYSROOT_DIR='{sysroot}'\n\
             export PKG_CONFIG_LIBDIR='{pkg_libdir}'\n\
             export HOST_ARGS='--host={TARGET} --prefix=/usr --libdir=/usr/lib --bindir=/usr/bin --sbindir=/usr/bin --libexecdir=/usr/lib --sysconfdir=/etc --localstatedir=/var'\n\
             export CARGO_BUILD_TARGET={RUST_TARGET}\n\
             export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER={TARGET}-gcc\n\
             export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS='-C link-arg=--sysroot={sysroot}'\n\
             export CARGO_TARGET_DIR='{cargo_target}'\n\
             export PKG_CONFIG_ALLOW_CROSS=1\n",
            cargo_target = work.join("cargo-target").display(),
        ),
    )?;
    let meson_path = work.join("meson-cross.ini");
    fs::write(
        &meson_path,
        format!(
            "[binaries]\n\
             c = ['{TARGET}-gcc', '--sysroot={sysroot}']\n\
             cpp = ['{TARGET}-g++', '--sysroot={sysroot}']\n\
             ar = '{TARGET}-ar'\n\
             strip = '{TARGET}-strip'\n\
             objcopy = '{TARGET}-objcopy'\n\
             pkg-config = 'pkg-config'\n\
             \n\
             [properties]\n\
             sys_root = '{sysroot}'\n\
             pkg_config_libdir = ['{sysroot}/usr/lib/pkgconfig', '{sysroot}/usr/share/pkgconfig']\n\
             \n\
             [host_machine]\n\
             system = 'linux'\n\
             cpu_family = 'x86_64'\n\
             cpu = 'x86_64'\n\
             endian = 'little'\n"
        ),
    )?;
    let cmake_path = work.join("toolchain.cmake");
    fs::write(
        &cmake_path,
        format!(
            "set(CMAKE_SYSTEM_NAME Linux)\n\
             set(CMAKE_SYSTEM_PROCESSOR x86_64)\n\
             set(CMAKE_SYSROOT \"{sysroot}\")\n\
             set(CMAKE_C_COMPILER {TARGET}-gcc)\n\
             set(CMAKE_CXX_COMPILER {TARGET}-g++)\n\
             set(CMAKE_AR {TARGET}-ar)\n\
             set(CMAKE_RANLIB {TARGET}-ranlib)\n\
             set(CMAKE_STRIP {TARGET}-strip)\n\
             set(CMAKE_FIND_ROOT_PATH \"{sysroot}\")\n\
             set(CMAKE_FIND_ROOT_PATH_MODE_PROGRAM NEVER)\n\
             set(CMAKE_FIND_ROOT_PATH_MODE_LIBRARY ONLY)\n\
             set(CMAKE_FIND_ROOT_PATH_MODE_INCLUDE ONLY)\n\
             set(CMAKE_FIND_ROOT_PATH_MODE_PACKAGE ONLY)\n\
             set(ENV{{PKG_CONFIG_SYSROOT_DIR}} \"{sysroot}\")\n\
             set(ENV{{PKG_CONFIG_LIBDIR}} \"{pkg_libdir}\")\n"
        ),
    )?;
    Ok(Toolchain { env: env_path, meson: meson_path, cmake: cmake_path })
}

/// Downloads a source tarball once and refuses it unless its sha256 matches.
fn fetch(layout: &Layout, source: &Source) -> Result<PathBuf> {
    let file_name = match &source.file {
        Some(name) => name.as_str(),
        None => source
            .url
            .rsplit('/')
            .next()
            .filter(|n| !n.is_empty())
            .with_context(|| format!("no file name in {}", source.url))?,
    };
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
