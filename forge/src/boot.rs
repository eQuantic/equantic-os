use crate::image::{Assembled, Scenario, TestSpec};
use anyhow::{Context, Result, bail};
use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

const OVMF_CODE: &str = "/usr/share/OVMF/OVMF_CODE_4M.fd";
const OVMF_VARS: &str = "/usr/share/OVMF/OVMF_VARS_4M.fd";

struct Boot<'a> {
    /// Added to the kernel command line. A disk image carries its command
    /// line inside the UKI, so there it goes through SMBIOS, which
    /// systemd-stub appends when Secure Boot is off.
    extra: &'a str,
    /// Boot a disk without writing to it. Writes still persist across
    /// reboots inside the same QEMU run.
    scratch: bool,
    /// Let the guest reboot; otherwise a reboot ends QEMU.
    reboot: bool,
}

fn qemu(image: &Assembled, boot: &Boot) -> Result<Command> {
    let mut cmd = Command::new("qemu-system-x86_64");
    cmd.args(["-machine", "q35", "-cpu", "max", "-m", "1024", "-smp", "2"])
        .arg("-nographic");
    if !boot.reboot {
        cmd.arg("-no-reboot");
    }
    match image {
        Assembled::Kernel {
            kernel,
            initramfs,
            cmdline,
            ..
        } => {
            let cmdline = format!("{cmdline} {}", boot.extra);
            cmd.arg("-kernel")
                .arg(kernel)
                .arg("-initrd")
                .arg(initramfs)
                .args(["-append", cmdline.trim()]);
        }
        Assembled::Disk { dir, disk, media } => {
            // The firmware's variable store lives next to the disk, so boot
            // entries persist across `run`s like on a real machine.
            let vars = dir.join("efivars.fd");
            if !vars.exists() {
                std::fs::copy(OVMF_VARS, &vars)?;
            }
            cmd.arg("-drive")
                .arg(format!("if=pflash,format=raw,readonly=on,file={OVMF_CODE}"))
                .arg("-drive")
                .arg(format!("if=pflash,format=raw,file={}", vars.display()))
                .arg("-drive")
                .arg(format!("if=virtio,format=raw,file={}", disk.display()));
            if let Some(media) = media {
                cmd.arg("-drive").arg(format!(
                    "if=virtio,format=raw,readonly=on,file={}",
                    media.display()
                ));
            }
            if !boot.extra.is_empty() {
                cmd.arg("-smbios").arg(format!(
                    "type=11,value=io.systemd.stub.kernel-cmdline-extra={}",
                    boot.extra
                ));
            }
            if boot.scratch {
                cmd.arg("-snapshot");
            }
        }
    }
    Ok(cmd)
}

/// Boots the image with the serial console on this terminal.
pub fn run(image: &Assembled) -> Result<()> {
    println!("  boot    (Ctrl-A X quits QEMU)");
    let boot = Boot {
        extra: "",
        scratch: false,
        reboot: true,
    };
    let status = qemu(image, &boot)?.status().context("failed to start qemu")?;
    if !status.success() {
        bail!("qemu exited with {status}");
    }
    Ok(())
}

/// One boot, headless: passes only when the pass marker reaches the serial
/// console and the machine then powers off.
pub fn test(image: &Assembled, spec: &TestSpec) -> Result<()> {
    println!("  test    {}", spec.cmdline);
    let boot = Boot {
        extra: &spec.cmdline,
        scratch: true,
        reboot: false,
    };
    watch(
        qemu(image, &boot)?,
        &image.dir().join("boot.log"),
        std::slice::from_ref(&spec.pass),
        &spec.fail,
        spec.timeout_secs,
    )
}

/// Several boots in one QEMU run (the guest reboots itself), on a scratch
/// copy of the disk with the scenario's update media attached.
pub fn scenario(image: &Assembled, scenario: &Scenario) -> Result<()> {
    println!("  scenario {}", scenario.name);
    let boot = Boot {
        extra: "equanticos.test=1 equanticos.scenario=1",
        scratch: true,
        reboot: true,
    };
    watch(
        qemu(image, &boot)?,
        &image.dir().join(format!("scenario-{}.log", scenario.name)),
        &scenario.steps,
        &scenario.fail,
        scenario.timeout_secs,
    )
}

/// Runs QEMU and passes when every step reached the serial console in order
/// and QEMU then exited cleanly. Every line is also written to `log_path`.
fn watch(
    mut cmd: Command,
    log_path: &Path,
    steps: &[String],
    fail: &[String],
    timeout_secs: u64,
) -> Result<()> {
    let mut log = File::create(log_path)?;
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("failed to start qemu")?;

    let (tx, rx) = mpsc::channel::<Option<String>>();
    for stream in [
        Box::new(child.stdout.take().unwrap()) as Box<dyn std::io::Read + Send>,
        Box::new(child.stderr.take().unwrap()),
    ] {
        let tx = tx.clone();
        std::thread::spawn(move || {
            let mut reader = BufReader::new(stream);
            let mut buf = Vec::new();
            while reader.read_until(b'\n', &mut buf).unwrap_or(0) > 0 {
                let line = String::from_utf8_lossy(&buf).trim_end().to_string();
                let _ = tx.send(Some(line));
                buf.clear();
            }
            let _ = tx.send(None);
        });
    }
    drop(tx);

    let deadline = Instant::now() + Duration::from_secs(timeout_secs);
    let mut open_streams = 2;
    let mut next = 0;
    while open_streams > 0 {
        let remaining = deadline.saturating_duration_since(Instant::now());
        match rx.recv_timeout(remaining) {
            Ok(Some(line)) => {
                writeln!(log, "{line}")?;
                println!("          | {line}");
                if let Some(bad) = fail.iter().find(|f| line.contains(f.as_str())) {
                    kill(&mut child);
                    bail!("boot failed: saw '{bad}' (log: {})", log_path.display());
                }
                while next < steps.len() && line.contains(&steps[next]) {
                    println!("  step {}/{}  {line}", next + 1, steps.len());
                    next += 1;
                }
            }
            Ok(None) => open_streams -= 1,
            Err(_) => {
                kill(&mut child);
                bail!(
                    "timed out after {timeout_secs}s waiting for '{}' (log: {})",
                    steps.get(next).map_or("exit", String::as_str),
                    log_path.display()
                );
            }
        }
    }
    // Both streams closed: QEMU has exited, which the guest does by powering
    // off once it has nothing left to do.
    let status = child.wait()?;
    if next < steps.len() {
        bail!(
            "qemu exited ({status}) before '{}' (log: {})",
            steps[next],
            log_path.display()
        );
    }
    if !status.success() {
        bail!("every step passed but qemu exited with {status}");
    }
    println!("  PASS");
    Ok(())
}

fn kill(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}
