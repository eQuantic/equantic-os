use crate::build::{self, Layout};
use crate::recipe::Repo;
use crate::keys::Keys;
use crate::util::{fresh_dir, remove_path, run, sha256_file, unpack};
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use sha2::{Digest, Sha256};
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
    /// Kernel command line. In a disk image `@VERSION@` becomes its version.
    pub cmdline: String,
    /// Folders copied over the root filesystem, in this order, relative to
    /// images/. Defaults to the image's own overlay/.
    pub overlays: Option<Vec<String>>,
    /// Drop headers, static libraries and documentation from the image.
    #[serde(default)]
    pub strip_dev: bool,
    /// Present for a bootable GPT disk; absent for a kernel plus initramfs.
    pub disk: Option<DiskSpec>,
    pub test: Option<TestSpec>,
    /// Multi-boot tests of a disk image: updates, rollbacks...
    #[serde(default)]
    pub scenario: Vec<Scenario>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    pub name: String,
    /// Versions built as update releases and served over HTTPS to the
    /// machine, with a signed SHA256SUMS manifest.
    pub releases: Vec<ReleaseSpec>,
    /// Which key signs the manifest: "release" (trusted by the image) or any
    /// other name (a key the image has never seen).
    #[serde(default = "default_signing_key")]
    pub signing_key: String,
    /// Change a byte of each /usr image after signing, as an attacker on the
    /// way would.
    #[serde(default)]
    pub corrupt: bool,
    /// Texts that must reach the serial console, in this order, across every
    /// boot of the scenario. Several may match the same line.
    pub steps: Vec<String>,
    /// Any of these on the console fails the scenario at once.
    #[serde(default)]
    pub fail: Vec<String>,
    pub timeout_secs: u64,
}

fn default_signing_key() -> String {
    "release".to_string()
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReleaseSpec {
    pub version: String,
    /// Extra overlays for this release only, relative to images/.
    #[serde(default)]
    pub overlays: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiskSpec {
    /// The OS version this image ships. It names the /usr slot and the UKI.
    pub version: String,
    /// Recipes in the initrd, which finds and mounts / and /usr.
    pub initrd_packages: Vec<String>,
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
    /// Added to the kernel command line for test boots.
    #[serde(default)]
    pub cmdline: String,
    /// Boot with a display device and input devices, and check what the
    /// guest shows: these steps run in order, each when its text reaches the
    /// console.
    #[serde(default)]
    pub display: Vec<DisplayStep>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DisplayStep {
    /// The step runs when this text reaches the serial console.
    pub wait: String,
    /// Pixels the screen must show then, read back from the display device.
    #[serde(default)]
    pub pixels: Vec<PixelSpec>,
    /// How far each colour channel may be from the expected value.
    #[serde(default = "default_tolerance")]
    pub tolerance: u8,
    /// A region the screen must show exactly as a reference picture does, within the tolerance.
    pub golden: Option<Golden>,
    /// After the check: move the pointer here, as fractions of the screen.
    pub pointer: Option<[f64; 2]>,
    /// After the check and the move: press and release this button.
    pub click: Option<Button>,
    /// How many times to press and release `click`, one after the other: 2 is a double-click.
    #[serde(default = "default_clicks")]
    pub clicks: u8,
    /// After the move: press the left button, move the pointer to this point (fractions of the
    /// screen, like `pointer`) in steps, and release it.
    pub drag_to: Option<[f64; 2]>,
    /// With `drag_to`: keep the button down at the end of the drag, for a later step to check the
    /// screen while it is held and to release it.
    #[serde(default)]
    pub hold: bool,
    /// After the move: release the left button an earlier step's `hold` kept down. A `pointer` in
    /// the same step moves it first, with the button still down.
    #[serde(default)]
    pub release: bool,
    /// After the check, the move and a release: let go of keys an earlier step's `keys_down` put
    /// down, by QEMU's key names (`alt`, `shift`, `ctrl`).
    #[serde(default)]
    pub keys_up: Vec<String>,
    /// Then put these keys down, before the step's drag or click, and keep them down for a later
    /// step's `keys_up`: the step after can wait for the guest to show it has seen them.
    #[serde(default)]
    pub keys_down: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Golden {
    /// The region's top-left corner, in pixels.
    pub at: [u32; 2],
    /// The region's width and height, in pixels.
    pub size: [u32; 2],
    /// The reference picture, a binary PPM, relative to the repository's root. Written from the
    /// screen with FORGE_UPDATE_GOLDENS=1, looked at, and committed.
    pub file: String,
}

#[derive(Debug, Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum Button {
    Left,
    Right,
    Middle,
}

fn default_tolerance() -> u8 {
    8
}

fn default_clicks() -> u8 {
    1
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PixelSpec {
    /// Position as a fraction of the screen's width and height, so the check
    /// holds whatever mode the guest picked.
    pub at: [f64; 2],
    /// Pixels added to `at`, for something of a fixed size drawn there (the
    /// pointer's arrow).
    #[serde(default)]
    pub offset: [i32; 2],
    /// Expected colour, "#rrggbb".
    pub rgb: String,
}

pub struct Image {
    pub file: ImageFile,
    pub dir: PathBuf,
    images_dir: PathBuf,
}

pub enum Assembled {
    /// Booted by QEMU directly: `-kernel` and `-initrd`.
    Kernel {
        dir: PathBuf,
        kernel: PathBuf,
        initramfs: PathBuf,
        cmdline: String,
    },
    /// A GPT disk booted by UEFI firmware.
    Disk { dir: PathBuf, disk: PathBuf },
}

impl Assembled {
    pub fn dir(&self) -> &Path {
        match self {
            Assembled::Kernel { dir, .. } | Assembled::Disk { dir, .. } => dir,
        }
    }
}

impl Image {
    pub fn load(root: &Path, name: &str) -> Result<Self> {
        let images_dir = root.join("images");
        let dir = images_dir.join(name);
        let manifest = dir.join("image.toml");
        let text = fs::read_to_string(&manifest)
            .with_context(|| format!("read {}", manifest.display()))?;
        let file: ImageFile =
            toml::from_str(&text).with_context(|| format!("parse {}", manifest.display()))?;
        if file.name != name {
            bail!("{}: name '{}' must be '{name}'", manifest.display(), file.name);
        }
        Ok(Image {
            file,
            dir,
            images_dir,
        })
    }

    pub fn assemble(&self, repo: &Repo, layout: &Layout) -> Result<Assembled> {
        let mut wanted = self.file.packages.clone();
        wanted.push(self.file.kernel.clone());
        if let Some(disk) = &self.file.disk {
            wanted.extend(disk.initrd_packages.iter().cloned());
        }
        build::build(repo, layout, &wanted)?;

        let name = &self.file.name;
        println!("  image   {name}");
        let out = layout.out.join("images").join(name);
        fs::create_dir_all(&out)?;
        let kernel = self.kernel(repo, layout, &out)?;

        match &self.file.disk {
            None => {
                let rootfs = layout.work.join(format!("image-{name}"));
                self.populate(repo, layout, &rootfs, &self.file.packages, &self.overlays(&[]))?;
                add_console_nodes(&rootfs)?;
                if !rootfs.join("init").is_file() {
                    bail!("image {name} has no /init");
                }
                let initramfs = out.join("initramfs.cpio.gz");
                pack_cpio(&rootfs, &initramfs)?;
                fs::remove_dir_all(&rootfs)?;
                report(&[("kernel", &kernel), ("initramfs", &initramfs)]);
                Ok(Assembled::Kernel {
                    dir: out,
                    kernel,
                    initramfs,
                    cmdline: self.file.cmdline.clone(),
                })
            }
            Some(spec) => {
                let os = self.os_version(repo, layout, spec, &spec.version, &[], &kernel)?;
                self.disk(layout, &os, &out)
            }
        }
    }

    fn overlays(&self, extra: &[String]) -> Vec<PathBuf> {
        let mut list: Vec<PathBuf> = match &self.file.overlays {
            Some(list) => list.iter().map(|o| self.images_dir.join(o)).collect(),
            None => vec![self.dir.join("overlay")],
        };
        list.extend(extra.iter().map(|o| self.images_dir.join(o)));
        list
    }

    fn kernel(&self, repo: &Repo, layout: &Layout, out: &Path) -> Result<PathBuf> {
        let unpacked = layout.work.join(format!("kernel-{}", self.file.name));
        fresh_dir(&unpacked)?;
        unpack(&layout.package(repo, &self.file.kernel), &unpacked)?;
        let vmlinuz = unpacked.join("boot/vmlinuz");
        if !vmlinuz.is_file() {
            bail!("recipe {} did not install /boot/vmlinuz", self.file.kernel);
        }
        let kernel = out.join("vmlinuz");
        fs::copy(&vmlinuz, &kernel)?;
        fs::remove_dir_all(&unpacked)?;
        Ok(kernel)
    }

    /// Unpacks packages into a fresh tree and copies the overlays over it.
    fn populate(
        &self,
        repo: &Repo,
        layout: &Layout,
        tree: &Path,
        packages: &[String],
        overlays: &[PathBuf],
    ) -> Result<()> {
        fresh_dir(tree)?;
        for package in packages {
            unpack(&layout.package(repo, package), tree)?;
        }
        if self.file.strip_dev {
            strip_dev(tree)?;
        }
        for overlay in overlays {
            if !overlay.is_dir() {
                bail!("overlay {} does not exist", overlay.display());
            }
            check_shell_scripts(overlay)?;
            run(Command::new("cp").arg("-a").arg(overlay.join(".")).arg(tree))?;
        }
        check_machine(tree)
    }

    /// Builds one version of the OS in a staging folder: usr/ (what goes in a
    /// /usr slot), rootfs/ (the rest of the root filesystem) and esp/
    /// (systemd-boot and this version's UKI).
    fn os_version(
        &self,
        repo: &Repo,
        layout: &Layout,
        spec: &DiskSpec,
        version: &str,
        extra_overlays: &[String],
        kernel: &Path,
    ) -> Result<OsVersion> {
        let name = &self.file.name;
        println!("          version {version}");
        let staging = layout.work.join(format!("os-{name}-{version}"));
        fresh_dir(&staging)?;
        let rootfs = staging.join("rootfs");
        self.populate(repo, layout, &rootfs, &self.file.packages, &self.overlays(extra_overlays))?;

        // Which version this /usr is: systemd-boot sorts UKIs by it and
        // systemd-sysupdate compares it with what it finds to install.
        let os_release = rootfs.join("usr/lib/os-release");
        let mut text = fs::read_to_string(&os_release)?;
        text.push_str(&format!("IMAGE_ID=equanticos\nIMAGE_VERSION={version}\n"));
        fs::write(&os_release, text)?;

        // The keys systemd-pull accepts update manifests from: ours, not the
        // ones systemd ships.
        let pubring = rootfs.join("usr/lib/systemd/import-pubring.pgp");
        if !pubring.exists() {
            bail!("systemd no longer installs {}; find where it reads keys now", pubring.display());
        }
        fs::copy(Keys::new(layout)?.public_keyring("release")?, &pubring)?;

        // /usr gets its own partition; root keeps an empty mount point.
        let usr = staging.join("usr");
        fs::rename(rootfs.join("usr"), &usr)?;
        fs::create_dir(rootfs.join("usr"))?;
        fs::create_dir_all(rootfs.join("efi"))?;

        // The initrd: systemd finds root and /usr, mounts them, switches root.
        let initrd_tree = staging.join("initrd-tree");
        self.populate(
            repo,
            layout,
            &initrd_tree,
            &spec.initrd_packages,
            &[self.dir.join("initrd-overlay")],
        )?;
        add_console_nodes(&initrd_tree)?;
        // Nothing creates users in the initrd, yet its units name groups
        // (systemd-journal...). The toolbox's sysusers only reads the tree's
        // sysusers.d and writes /etc/passwd and /etc/group: no target code runs.
        run(Command::new("systemd-sysusers").arg(format!("--root={}", initrd_tree.display())))?;
        if !initrd_tree.join("init").is_file() || !initrd_tree.join("etc/initrd-release").is_file() {
            bail!("the initrd of {name} needs /init and /etc/initrd-release");
        }
        let initrd = staging.join("initrd.cpio.gz");
        pack_cpio(&initrd_tree, &initrd)?;
        fs::remove_dir_all(&initrd_tree)?;

        // ESP: the image's esp/ files, systemd-boot, and the UKI.
        let esp = staging.join("esp");
        fs::create_dir_all(esp.join("EFI/BOOT"))?;
        fs::create_dir_all(esp.join("EFI/systemd"))?;
        fs::create_dir_all(esp.join("EFI/Linux"))?;
        let esp_files = self.dir.join("esp");
        if esp_files.is_dir() {
            run(Command::new("cp").arg("-a").arg(esp_files.join(".")).arg(&esp))?;
        }
        let efi_dir = usr.join("lib/systemd/boot/efi");
        let boot_loader = efi_dir.join("systemd-bootx64.efi");
        fs::copy(&boot_loader, esp.join("EFI/BOOT/BOOTX64.EFI"))
            .with_context(|| format!("copy {}", boot_loader.display()))?;
        fs::copy(&boot_loader, esp.join("EFI/systemd/systemd-bootx64.efi"))?;

        let cmdline = self.file.cmdline.replace("@VERSION@", version);
        let uki = esp.join(format!("EFI/Linux/equanticos_{version}.efi"));
        // ukify comes from our own systemd build, run by the toolbox's python.
        run(Command::new("python3")
            .arg(usr.join("bin/ukify"))
            .arg("build")
            .arg("--linux")
            .arg(kernel)
            .arg("--initrd")
            .arg(&initrd)
            .arg("--cmdline")
            .arg(&cmdline)
            .arg(format!("--os-release=@{}", usr.join("lib/os-release").display()))
            .arg("--stub")
            .arg(efi_dir.join("linuxx64.efi.stub"))
            .arg("--output")
            .arg(&uki))?;

        Ok(OsVersion {
            staging,
            usr,
            initrd,
            uki,
            version: version.to_string(),
        })
    }

    /// GPT disk: ESP (systemd-boot + UKI), /usr slots A and B (erofs) and a
    /// writable root (ext4). The UKI's command line names its /usr slot, so
    /// switching versions is booting a different UKI.
    fn disk(&self, layout: &Layout, os: &OsVersion, out: &Path) -> Result<Assembled> {
        let name = &self.file.name;
        let version = &os.version;
        fs::copy(&os.initrd, out.join("initrd.cpio.gz"))?;
        fs::copy(&os.uki, uki_out(out, version))?;

        // Partition definitions, with the version filled in.
        let definitions = os.staging.join("repart.d");
        fs::create_dir(&definitions)?;
        let source = self.dir.join("repart.d");
        for entry in fs::read_dir(&source).with_context(|| format!("read {}", source.display()))? {
            let path = entry?.path();
            if path.extension().is_some_and(|e| e == "conf") {
                let text = fs::read_to_string(&path)?.replace("@VERSION@", version);
                // Bare root/usr types mean "the architecture repart runs on",
                // which is the build machine, not the target.
                for line in text.lines() {
                    let value = line.trim().strip_prefix("Type=").unwrap_or("");
                    if ["root", "usr", "root-verity", "usr-verity"].contains(&value) {
                        bail!(
                            "{}: Type={value} depends on the build machine; name the architecture (e.g. {value}-x86-64)",
                            path.display()
                        );
                    }
                }
                fs::write(definitions.join(path.file_name().unwrap()), text)?;
            }
        }

        let disk = out.join("disk.raw");
        remove_path(&disk)?;
        // TMPDIR: repart stages each filesystem in a temp file, which belongs
        // in the work tmpfs, not in the container's layer on the host disk.
        run(Command::new("systemd-repart")
            .env("TMPDIR", &layout.work)
            .args(["--empty=create", "--size=auto", "--offline=yes", "--dry-run=no"])
            .args(["--no-pager", "--json=off"])
            .arg(format!("--seed={}", seed(name, version)))
            .arg(format!("--definitions={}", definitions.display()))
            .arg(format!("--copy-source={}", os.staging.display()))
            .arg(&disk))?;
        fs::remove_dir_all(&os.staging)?;

        report(&[
            ("initrd", &out.join("initrd.cpio.gz")),
            ("uki", &uki_out(out, version)),
            ("disk", &disk),
        ]);
        Ok(Assembled::Disk {
            dir: out.to_path_buf(),
            disk,
        })
    }

    /// Builds a scenario's releases into the folder the test update server
    /// serves: the /usr images and UKIs, named the way sysupdate.d matches
    /// them, and a SHA256SUMS manifest with its detached signature.
    pub fn updates(&self, repo: &Repo, layout: &Layout, scenario: &Scenario) -> Result<PathBuf> {
        let spec = self
            .file
            .disk
            .as_ref()
            .with_context(|| format!("image {} is not a disk; it has no scenarios", self.file.name))?;
        println!("  updates {}", scenario.name);
        let out = layout.out.join("images").join(&self.file.name);
        let kernel = self.kernel(repo, layout, &out)?;
        let dir = out.join(format!("updates-{}", scenario.name));
        fresh_dir(&dir)?;
        let mut usr_images = Vec::new();
        for release in &scenario.releases {
            let os = self.os_version(repo, layout, spec, &release.version, &release.overlays, &kernel)?;
            let usr_image = dir.join(format!("equanticos_{}.usr-x86-64.raw", os.version));
            run(Command::new("mkfs.erofs")
                .arg("--quiet")
                .arg("--all-root")
                .args(["-T", "0"])
                .arg(format!("-U{}", seed(&self.file.name, &format!("{}/usr", os.version))))
                .arg(&usr_image)
                .arg(&os.usr))?;
            fs::copy(&os.uki, dir.join(format!("equanticos_{}.efi", os.version)))?;
            fs::remove_dir_all(&os.staging)?;
            usr_images.push(usr_image);
        }

        let mut manifest = String::new();
        let mut names: Vec<String> = fs::read_dir(&dir)?
            .map(|e| e.map(|e| e.file_name().to_string_lossy().into_owned()))
            .collect::<std::io::Result<_>>()?;
        names.sort();
        for name in names {
            manifest.push_str(&format!("{}  {name}\n", sha256_file(&dir.join(&name))?));
        }
        let sums = dir.join("SHA256SUMS");
        fs::write(&sums, manifest)?;
        Keys::new(layout)?.sign(&scenario.signing_key, &sums)?;

        if scenario.corrupt {
            for usr_image in &usr_images {
                let mut bytes = fs::read(usr_image)?;
                let at = bytes.len() / 2;
                bytes[at] ^= 0xff;
                fs::write(usr_image, bytes)?;
            }
        }
        Ok(dir)
    }
}

struct OsVersion {
    staging: PathBuf,
    usr: PathBuf,
    initrd: PathBuf,
    uki: PathBuf,
    version: String,
}

fn uki_out(out: &Path, version: &str) -> PathBuf {
    out.join(format!("equanticos_{version}.efi"))
}

/// Partition and filesystem UUIDs derive from this, so the same inputs give
/// the same disk layout.
fn seed(name: &str, version: &str) -> String {
    let hash = Sha256::digest(format!("equanticos/{name}/{version}"));
    let h = crate::util::hex(&hash[..16]);
    format!("{}-{}-{}-{}-{}", &h[0..8], &h[8..12], &h[12..16], &h[16..20], &h[20..32])
}

/// The kernel opens /dev/console before it runs /init; without it init starts
/// with no stdout and the boot looks silent.
fn add_console_nodes(tree: &Path) -> Result<()> {
    let dev = tree.join("dev");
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
    Ok(())
}

fn pack_cpio(tree: &Path, output: &Path) -> Result<()> {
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
            "pack-cpio",
        ])
        .arg(tree)
        .arg(output))
}

fn report(files: &[(&str, &Path)]) {
    for (what, path) in files {
        // Apparent size; the disk image is sparse and takes less.
        let size = fs::metadata(path).map(|m| m.len() / 1024).unwrap_or(0);
        println!("          {what:<9} {size} KiB  {}", path.display());
    }
}

/// Fails on a shell script in an overlay that does not parse. Such a script
/// would otherwise fail only at boot, and a test would wait out its timeout.
fn check_shell_scripts(dir: &Path) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let kind = entry.file_type()?;
        if kind.is_dir() {
            check_shell_scripts(&path)?;
        } else if kind.is_file() {
            let mut head = [0u8; 9];
            let n = fs::File::open(&path).and_then(|mut f| std::io::Read::read(&mut f, &mut head))?;
            if head[..n].starts_with(b"#!/bin/sh") {
                let status = Command::new("sh").arg("-n").arg(&path).status()?;
                if !status.success() {
                    bail!("{} does not parse (sh -n)", path.display());
                }
            }
        }
    }
    Ok(())
}

/// x86-64's `e_machine`, the only machine an image runs on.
const EM_X86_64: u16 = 62;

/// Where device firmware lives, which may be ELF for any processor.
const FIRMWARE: &str = "usr/lib/firmware";

/// The machine an ELF file is built for, from its header; None when the bytes are not an ELF
/// header.
fn elf_machine(header: &[u8]) -> Option<u16> {
    if header.len() < 20 || &header[..4] != b"\x7fELF" {
        return None;
    }
    let bytes = [header[18], header[19]];
    // EI_DATA: 1 is little-endian, 2 big-endian.
    match header[5] {
        1 => Some(u16::from_le_bytes(bytes)),
        2 => Some(u16::from_be_bytes(bytes)),
        _ => None,
    }
}

/// Fails when an ELF file in the tree is built for a machine other than x86-64. A tool built for the
/// build machine (llvm-native) or a library of the toolbox would otherwise reach the image and fail
/// only when something runs it. Firmware is left out: it is code for the devices' own processors.
fn check_machine(tree: &Path) -> Result<()> {
    fn walk(root: &Path, dir: &Path, foreign: &mut Vec<String>) -> Result<()> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            let kind = entry.file_type()?;
            if kind.is_dir() {
                if path.strip_prefix(root).is_ok_and(|p| p == Path::new(FIRMWARE)) {
                    continue;
                }
                walk(root, &path, foreign)?;
            } else if kind.is_file() {
                let mut header = [0u8; 20];
                let read = {
                    use std::io::Read;
                    let mut file = fs::File::open(&path)?;
                    let mut n = 0;
                    while n < header.len() {
                        match file.read(&mut header[n..])? {
                            0 => break,
                            k => n += k,
                        }
                    }
                    n
                };
                if let Some(machine) = elf_machine(&header[..read]) {
                    if machine != EM_X86_64 {
                        let name = path.strip_prefix(root).unwrap_or(&path).display().to_string();
                        foreign.push(format!("{name} (e_machine {machine})"));
                    }
                }
            }
        }
        Ok(())
    }
    let mut foreign = Vec::new();
    walk(tree, tree, &mut foreign)?;
    if !foreign.is_empty() {
        foreign.sort();
        bail!(
            "{} file(s) in the image are built for a machine other than x86-64: {}",
            foreign.len(),
            foreign.join(", ")
        );
    }
    Ok(())
}

fn strip_dev(rootfs: &Path) -> Result<()> {
    for dir in ["usr/include", "usr/share/man", "usr/share/info", "usr/share/doc"] {
        remove_path(&rootfs.join(dir))?;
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

#[cfg(test)]
mod tests {
    use super::*;

    /// The first 20 bytes of an ELF header: class, data and e_machine set, the rest zero.
    fn header(data: u8, machine: [u8; 2]) -> Vec<u8> {
        let mut h = vec![0u8; 20];
        h[..4].copy_from_slice(b"\x7fELF");
        h[4] = 2;
        h[5] = data;
        h[18..20].copy_from_slice(&machine);
        h
    }

    #[test]
    fn elf_machine_reads_the_header() {
        assert_eq!(elf_machine(&header(1, 62u16.to_le_bytes())), Some(EM_X86_64));
        assert_eq!(elf_machine(&header(1, 183u16.to_le_bytes())), Some(183));
        assert_eq!(elf_machine(&header(2, 62u16.to_be_bytes())), Some(EM_X86_64));
    }

    #[test]
    fn elf_machine_ignores_what_is_not_an_elf_header() {
        assert_eq!(elf_machine(b"#!/bin/sh\necho hello world\n"), None);
        assert_eq!(elf_machine(&header(1, [62, 0])[..10]), None);
        assert_eq!(elf_machine(&[]), None);
    }

    #[test]
    fn check_machine_names_a_foreign_file() {
        let tree = std::env::temp_dir().join(format!("forge-check-machine-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tree);
        fs::create_dir_all(tree.join("usr/lib/llvm-native/bin")).unwrap();
        fs::create_dir_all(tree.join("usr/bin")).unwrap();
        fs::write(tree.join("usr/bin/ok"), header(1, 62u16.to_le_bytes())).unwrap();
        fs::write(tree.join("usr/bin/script"), "#!/bin/sh\n").unwrap();
        // Firmware for a device's own processor is not the CPU's code.
        fs::create_dir_all(tree.join("usr/lib/firmware/vendor")).unwrap();
        fs::write(tree.join("usr/lib/firmware/vendor/dsp.elf"), header(1, 40u16.to_le_bytes())).unwrap();
        assert!(check_machine(&tree).is_ok());

        fs::write(tree.join("usr/lib/llvm-native/bin/llvm-config"), header(1, 183u16.to_le_bytes())).unwrap();
        let error = check_machine(&tree).err().map(|e| e.to_string()).unwrap_or_default();
        fs::remove_dir_all(&tree).unwrap();
        assert!(error.contains("usr/lib/llvm-native/bin/llvm-config (e_machine 183)"), "{error}");
    }

    #[test]
    fn a_display_step_reads_a_drag_and_a_double_click() {
        let step: DisplayStep = toml::from_str(
            "wait = \"READY\"\npointer = [0.5, 0.25]\ndrag_to = [0.75, 0.5]\nclick = \"left\"\nclicks = 2\n",
        )
        .unwrap();
        assert_eq!(step.drag_to, Some([0.75, 0.5]));
        assert_eq!(step.clicks, 2);
        let plain: DisplayStep = toml::from_str("wait = \"READY\"\nclick = \"left\"\n").unwrap();
        assert_eq!((plain.drag_to, plain.clicks), (None, 1));
        assert!(!plain.hold && !plain.release);
    }

    #[test]
    fn a_display_step_reads_a_held_drag_and_its_release() {
        let held: DisplayStep =
            toml::from_str("wait = \"READY\"\npointer = [0.5, 0.2]\ndrag_to = [0.0, 0.4]\nhold = true\n").unwrap();
        assert!(held.hold && !held.release);
        let release: DisplayStep = toml::from_str("wait = \"ARMED\"\nrelease = true\n").unwrap();
        assert!(release.release);
        assert!(release.keys_down.is_empty() && release.keys_up.is_empty());
        let down: DisplayStep = toml::from_str("wait = \"READY\"\nkeys_down = [\"alt\"]\n").unwrap();
        assert_eq!(down.keys_down, ["alt"]);
        let up: DisplayStep = toml::from_str("wait = \"MOVED\"\nkeys_up = [\"alt\"]\n").unwrap();
        assert_eq!(up.keys_up, ["alt"]);
    }
}
