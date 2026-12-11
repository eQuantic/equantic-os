use crate::build::{self, Layout};
use crate::recipe::Repo;
use crate::util::{fresh_dir, run, unpack};
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImageFile {
    pub name: String,
    /// Recipe that installs the kernel at /boot/vmlinuz.
    pub kernel: String,
    /// Recipes unpacked into the root filesystem, in this order.
    pub packages: Vec<String>,
    pub cmdline: String,
    /// Drop headers, static libraries and documentation from the image.
    #[serde(default)]
    pub strip_dev: bool,
    pub test: Option<TestSpec>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TestSpec {
    /// The boot passes only when this text reaches the serial console.
    pub pass: String,
    /// The boot fails as soon as any of these reaches the serial console.
    #[serde(default)]
    pub fail: Vec<String>,
    pub timeout_secs: u64,
    /// Appended to the kernel command line for test boots.
    #[serde(default)]
    pub cmdline: String,
}

pub struct Image {
    pub file: ImageFile,
    pub dir: PathBuf,
}

pub struct Assembled {
    pub dir: PathBuf,
    pub kernel: PathBuf,
    pub initramfs: PathBuf,
}

impl Image {
    pub fn load(root: &Path, name: &str) -> Result<Self> {
        let dir = root.join("images").join(name);
        let manifest = dir.join("image.toml");
        let text = fs::read_to_string(&manifest)
            .with_context(|| format!("read {}", manifest.display()))?;
        let file: ImageFile =
            toml::from_str(&text).with_context(|| format!("parse {}", manifest.display()))?;
        if file.name != name {
            bail!("{}: name '{}' must be '{name}'", manifest.display(), file.name);
        }
        Ok(Image { file, dir })
    }

    /// Builds what the image needs and packs it as a kernel plus initramfs.
    pub fn assemble(&self, repo: &Repo, layout: &Layout) -> Result<Assembled> {
        let mut wanted = self.file.packages.clone();
        wanted.push(self.file.kernel.clone());
        build::build(repo, layout, &wanted)?;

        let name = &self.file.name;
        println!("  image   {name}");
        let rootfs = layout.work.join(format!("image-{name}"));
        fresh_dir(&rootfs)?;
        for package in &self.file.packages {
            unpack(&layout.package(repo, package), &rootfs)?;
        }
        if self.file.strip_dev {
            strip_dev(&rootfs)?;
        }
        let overlay = self.dir.join("overlay");
        if overlay.is_dir() {
            run(Command::new("cp").arg("-a").arg(overlay.join(".")).arg(&rootfs))?;
        }
        // The kernel opens /dev/console before it runs /init; without it
        // init starts with no stdout and the boot looks silent.
        let dev = rootfs.join("dev");
        fs::create_dir_all(&dev)?;
        for (node, major, minor) in [("console", "5", "1"), ("null", "1", "3")] {
            let path = dev.join(node);
            if !path.exists() {
                run(Command::new("mknod")
                    .args(["-m", "600"])
                    .arg(&path)
                    .args(["c", major, minor]))?;
            }
        }
        if !rootfs.join("init").is_file() {
            bail!("image {name} has no /init");
        }

        let dir = layout.out.join("images").join(name);
        fs::create_dir_all(&dir)?;
        let kernel_src = layout.work.join(format!("kernel-{name}"));
        fresh_dir(&kernel_src)?;
        unpack(&layout.package(repo, &self.file.kernel), &kernel_src)?;
        let vmlinuz = kernel_src.join("boot/vmlinuz");
        if !vmlinuz.is_file() {
            bail!("recipe {} did not install /boot/vmlinuz", self.file.kernel);
        }
        let kernel = dir.join("vmlinuz");
        fs::copy(&vmlinuz, &kernel)?;
        fs::remove_dir_all(&kernel_src)?;

        let initramfs = dir.join("initramfs.cpio.gz");
        // Paths go in as arguments, never into the script text.
        run(Command::new("bash")
            .args([
                "-e",
                "-o",
                "pipefail",
                "-c",
                r#"cd "$1" && find . -print0 | LC_ALL=C sort -z \
                   | cpio --null --create --format=newc --owner=0:0 --quiet \
                   | gzip -9n > "$2""#,
                "pack-initramfs",
            ])
            .arg(&rootfs)
            .arg(&initramfs))?;
        fs::write(dir.join("cmdline"), &self.file.cmdline)?;
        fs::remove_dir_all(&rootfs)?;

        let size = |p: &Path| fs::metadata(p).map(|m| m.len() / 1024).unwrap_or(0);
        println!("          kernel    {} KiB", size(&kernel));
        println!("          initramfs {} KiB", size(&initramfs));
        Ok(Assembled {
            dir,
            kernel,
            initramfs,
        })
    }
}

fn strip_dev(rootfs: &Path) -> Result<()> {
    for dir in ["usr/include", "usr/share/man", "usr/share/info", "usr/share/doc"] {
        crate::util::remove_path(&rootfs.join(dir))?;
    }
    fn walk(dir: &Path) -> Result<()> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            let kind = entry.file_type()?;
            if kind.is_dir() {
                walk(&path)?;
            } else if kind.is_file()
                && path
                    .extension()
                    .is_some_and(|e| e == "a" || e == "o")
            {
                fs::remove_file(&path)?;
            }
        }
        Ok(())
    }
    walk(rootfs)
}
