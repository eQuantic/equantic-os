use crate::image::{Assembled, TestSpec};
use anyhow::{Context, Result, bail};
use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

const OVMF_CODE: &str = "/usr/share/OVMF/OVMF_CODE_4M.fd";
const OVMF_VARS: &str = "/usr/share/OVMF/OVMF_VARS_4M.fd";

/// `extra` is added to the kernel command line. A disk image carries its
/// command line inside the UKI, so there it goes through SMBIOS, which
/// systemd-stub appends when Secure Boot is off.
/// `scratch` boots a disk without writing to it (test boots).
fn qemu(image: &Assembled, extra: &str, scratch: bool) -> Result<Command> {
    let mut cmd = Command::new("qemu-system-x86_64");
    cmd.args(["-machine", "q35", "-cpu", "max", "-m", "1024", "-smp", "2"])
        .args(["-nographic", "-no-reboot"]);
    match image {
        Assembled::Kernel {
            kernel,
            initramfs,
            cmdline,
            ..
        } => {
            let cmdline = format!("{cmdline} {extra}");
            cmd.arg("-kernel")
                .arg(kernel)
                .arg("-initrd")
                .arg(initramfs)
                .args(["-append", cmdline.trim()]);
        }
        Assembled::Disk { dir, disk } => {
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
            if !extra.is_empty() {
                cmd.arg("-smbios").arg(format!(
                    "type=11,value=io.systemd.stub.kernel-cmdline-extra={extra}"
                ));
            }
            if scratch {
                cmd.arg("-snapshot");
            }
        }
    }
    Ok(cmd)
}

/// Boots the image with the serial console on this terminal.
pub fn run(image: &Assembled) -> Result<()> {
    println!("  boot    (Ctrl-A X quits QEMU)");
    let status = qemu(image, "", false)?.status().context("failed to start qemu")?;
    if !status.success() {
        bail!("qemu exited with {status}");
    }
    Ok(())
}

/// Boots the image headless and passes only when the pass marker reaches the
/// serial console. Every line is also written to boot.log.
pub fn test(image: &Assembled, spec: &TestSpec) -> Result<()> {
    let log_path = image.dir().join("boot.log");
    let mut log = File::create(&log_path)?;
    println!("  test    {}", spec.cmdline);

    let mut child = qemu(image, &spec.cmdline, true)?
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

    let deadline = Instant::now() + Duration::from_secs(spec.timeout_secs);
    let mut open_streams = 2;
    let mut passed = None;
    while open_streams > 0 {
        let remaining = deadline.saturating_duration_since(Instant::now());
        match rx.recv_timeout(remaining) {
            Ok(Some(line)) => {
                writeln!(log, "{line}")?;
                println!("          | {line}");
                if let Some(bad) = spec.fail.iter().find(|f| line.contains(f.as_str())) {
                    kill(&mut child);
                    bail!("boot failed: saw '{bad}' (log: {})", log_path.display());
                }
                if passed.is_none() && line.contains(&spec.pass) {
                    passed = Some(line);
                }
            }
            Ok(None) => open_streams -= 1,
            Err(_) => {
                kill(&mut child);
                bail!(
                    "boot timed out after {}s without '{}' (log: {})",
                    spec.timeout_secs,
                    spec.pass,
                    log_path.display()
                );
            }
        }
    }
    // Both streams closed: QEMU has exited, which the test image does by
    // powering off once it has printed the marker.
    let status = child.wait()?;
    match passed {
        Some(line) if status.success() => {
            println!("  PASS    {line}");
            Ok(())
        }
        Some(_) => bail!("saw the marker but qemu exited with {status}"),
        None => bail!(
            "qemu exited ({status}) without '{}' (log: {})",
            spec.pass,
            log_path.display()
        ),
    }
}

fn kill(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}
