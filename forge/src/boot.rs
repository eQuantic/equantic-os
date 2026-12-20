use crate::display::Screen;
use crate::image::{Assembled, DisplayStep, Scenario, TestSpec};
use crate::keys::Tls;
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
    /// systemd credentials for the guest: name and base64 value.
    credentials: Vec<(String, String)>,
    /// A screen, and who reaches it.
    display: Option<Display<'a>>,
}

/// A virtio-gpu screen with a virtio keyboard and tablet, and how it is reached.
enum Display<'a> {
    /// By a test, through this QMP socket: it reads the screen and drives the input.
    Qmp(&'a Path),
    /// By a person, through a VNC server on the toolbox's port 5900, which asks
    /// for the password held in this file.
    Vnc(&'a Path),
}

/// The VNC server's display: 0, on the toolbox's port 5900 (VNC counts its displays from 5900).
/// `./eqos` publishes that port on the host's loopback only, at `EQOS_VNC_PORT`.
const VNC_DISPLAY: u16 = 0;

fn qemu(image: &Assembled, boot: &Boot) -> Result<Command> {
    let mut cmd = Command::new("qemu-system-x86_64");
    cmd.args(["-machine", "q35", "-cpu", "max", "-m", "1024", "-smp", "2"])
        .arg("-nographic");
    if !boot.reboot {
        cmd.arg("-no-reboot");
    }
    if let Some(display) = &boot.display {
        // -nographic shows no window, but the device still has a screen
        // that QMP's screendump and the VNC server read. q35's default VGA
        // would be the first screen, and the one they read: virtio-gpu is the
        // only one.
        cmd.args(["-vga", "none", "-device", "virtio-gpu-pci"])
            // An absolute pointer, so a position the test or the viewer sends
            // is where the pointer lands; and a keyboard.
            .args(["-device", "virtio-tablet-pci", "-device", "virtio-keyboard-pci"]);
        match display {
            Display::Qmp(socket) => {
                cmd.arg("-qmp").arg(format!("unix:{},server=on,wait=off", socket.display()));
            }
            Display::Vnc(password) => {
                // Every address of the toolbox: the published port reaches it on the container's
                // own, and the host publishes it on its loopback only. The password comes from a
                // file, so it is on no command line.
                cmd.arg("-object")
                    .arg(format!("secret,id=vnc-password,format=raw,file={}", password.display()))
                    .arg("-vnc")
                    .arg(format!("0.0.0.0:{VNC_DISPLAY},password-secret=vnc-password"));
            }
        }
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
            // System credentials, read by PID 1 from SMBIOS type 11 strings.
            for (name, value) in &boot.credentials {
                cmd.arg("-smbios").arg(format!(
                    "type=11,value=io.systemd.credential.binary:{name}={value}"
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

/// Boots the image with the serial console on this terminal. With `display`, the image also gets a
/// screen, a keyboard and a tablet, shown over VNC with a password made for this boot.
pub fn run(image: &Assembled, display: bool) -> Result<()> {
    // In the toolbox's own /tmp, for the reason test() keeps its QMP socket there; readable by
    // nobody else.
    let password_file = std::env::temp_dir().join(format!("forge-vnc-{}.secret", std::process::id()));
    if display {
        let password = vnc_password()?;
        write_private(&password_file, password.as_bytes())?;
        // What the host reaches: `./eqos` publishes the port there and says where.
        let port = std::env::var("EQOS_VNC_PORT").unwrap_or_else(|_| (5900 + VNC_DISPLAY).to_string());
        println!("  screen  vnc://localhost:{port}  password {password}");
        println!("          macOS: open 'vnc://:{password}@localhost:{port}'");
        // The boot's log soon buries these lines; `./eqos screen` reads the password again.
        println!("          later, from another terminal: ./eqos screen");
    }
    println!("  boot    (Ctrl-A X quits QEMU)");
    let boot = Boot {
        extra: "",
        scratch: false,
        reboot: true,
        credentials: Vec::new(),
        display: display.then_some(Display::Vnc(password_file.as_path())),
    };
    let status = qemu(image, &boot)?.status().context("failed to start qemu");
    let _ = std::fs::remove_file(&password_file);
    let status = status?;
    if !status.success() {
        bail!("qemu exited with {status}");
    }
    Ok(())
}

/// Eight characters, as many as VNC's password authentication reads, from the kernel's random
/// source: lower-case letters and digits, without the ones that read alike (0 o 1 l).
fn vnc_password() -> Result<String> {
    const ALPHABET: &[u8] = b"abcdefghijkmnpqrstuvwxyz23456789";
    let mut bytes = [0u8; 8];
    std::io::Read::read_exact(&mut File::open("/dev/urandom")?, &mut bytes).context("no random bytes")?;
    // 32 symbols: each byte's low five bits pick one, evenly.
    Ok(bytes.iter().map(|b| ALPHABET[usize::from(b & 31)] as char).collect())
}

/// Writes a file only its owner can read.
fn write_private(path: &Path, contents: &[u8]) -> Result<()> {
    use std::os::unix::fs::OpenOptionsExt;
    let _ = std::fs::remove_file(path);
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
        .with_context(|| format!("cannot write {}", path.display()))?;
    file.write_all(contents)?;
    Ok(())
}

/// One boot, headless: passes only when the pass marker reaches the serial
/// console and the machine then powers off.
pub fn test(image: &Assembled, spec: &TestSpec) -> Result<()> {
    println!("  test    {}", spec.cmdline);
    // The QMP socket lives in the toolbox's own /tmp, not beside the image: out/ is the host's
    // folder, and a socket left there by a boot that was cut short (the container stopped with
    // it) cannot be removed through the mount, so QEMU would refuse to start ("Failed to unlink
    // socket ... Operation not supported"). Each container has its own /tmp, so two worktrees
    // testing the same image do not share one either.
    let socket = std::env::temp_dir().join(format!("forge-qmp-{}.sock", std::process::id()));
    let _ = std::fs::remove_file(&socket);
    let boot = Boot {
        extra: &spec.cmdline,
        scratch: true,
        reboot: false,
        credentials: Vec::new(),
        display: (!spec.display.is_empty()).then_some(Display::Qmp(socket.as_path())),
    };
    // Each screen step leaves its picture, marked with what it checked, and a page of them.
    let screens = image.dir().join("screens");
    let display = match spec.display.is_empty() {
        true => None,
        false => Some(DisplayCheck {
            steps: &spec.display,
            screen: Screen::new(&socket, &image.dir().join("screen.ppm"))
                .keeping_evidence(&screens, spec.display.len()),
        }),
    };
    let result = watch(
        qemu(image, &boot)?,
        &image.dir().join("boot.log"),
        std::slice::from_ref(&spec.pass),
        &spec.fail,
        spec.timeout_secs,
        display,
    );
    let _ = std::fs::remove_file(&socket);
    // As the person at the host finds it: from the repository, which the toolbox runs in. Only when a
    // step wrote it: a boot that failed before its first screen step has none.
    let index = screens.join("index.html");
    if index.exists() {
        let shown = std::env::current_dir().ok().and_then(|here| index.strip_prefix(here).ok().map(Path::to_path_buf));
        println!("  screens {}", shown.unwrap_or(index).display());
    }
    result
}

/// Several boots in one QEMU run (the guest reboots itself), on a scratch
/// copy of the disk, with an HTTPS update server serving `updates`. The guest
/// learns the server's URL and the test CA from system credentials.
pub fn scenario(image: &Assembled, scenario: &Scenario, updates: &Path, tls: &Tls) -> Result<()> {
    println!("  scenario {}", scenario.name);
    let mut server = Server::start(updates, tls)?;
    let boot = Boot {
        extra: "equanticos.test=1 equanticos.scenario=1",
        scratch: true,
        reboot: true,
        credentials: vec![
            ("equanticos.update-url".into(), base64(format!("https://10.0.2.2:{PORT}/").as_bytes())),
            ("equanticos.test-ca".into(), base64(&std::fs::read(&tls.ca)?)),
        ],
        display: None,
    };
    let result = watch(
        qemu(image, &boot)?,
        &image.dir().join(format!("scenario-{}.log", scenario.name)),
        &scenario.steps,
        &scenario.fail,
        scenario.timeout_secs,
        None,
    );
    server.stop();
    result
}

/// The port the test update server listens on, in the toolbox. QEMU's user
/// network shows the toolbox to the guest as 10.0.2.2.
const PORT: u16 = 8443;

/// A static HTTPS file server, the toolbox's python, for the length of a scenario.
struct Server(Child);

impl Server {
    fn start(dir: &Path, tls: &Tls) -> Result<Self> {
        // Paths go in as arguments, never into the script text.
        let child = Command::new("python3")
            .args([
                "-c",
                r#"
import functools, http.server, ssl, sys
directory, cert, key, port = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4])
class Handler(http.server.SimpleHTTPRequestHandler):
    def log_message(self, fmt, *args):
        sys.stderr.write("update-server: " + (fmt % args) + "\n")
handler = functools.partial(Handler, directory=directory)
server = http.server.ThreadingHTTPServer(("127.0.0.1", port), handler)
context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
context.load_cert_chain(cert, key)
server.socket = context.wrap_socket(server.socket, server_side=True)
server.serve_forever()
"#,
            ])
            .arg(dir)
            .arg(&tls.cert)
            .arg(&tls.key)
            .arg(PORT.to_string())
            .spawn()
            .context("failed to start the update server")?;
        // Give it a moment to bind before the guest asks.
        std::thread::sleep(Duration::from_millis(500));
        Ok(Server(child))
    }

    fn stop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(ALPHABET[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// What the screen must show, and what the test does to it, step by step.
struct DisplayCheck<'a> {
    steps: &'a [DisplayStep],
    screen: Screen,
}

/// Runs QEMU and passes when every step reached the serial console in order
/// and QEMU then exited cleanly. Every line is also written to `log_path`.
/// With a display check, the screen is read back when its marker appears, and
/// the run fails unless it matched.
fn watch(
    mut cmd: Command,
    log_path: &Path,
    steps: &[String],
    fail: &[String],
    timeout_secs: u64,
    mut display: Option<DisplayCheck>,
) -> Result<()> {
    let mut display_next = 0;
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
                if let Some(check) = display.as_mut() {
                    if let Some(step) = check.steps.get(display_next).filter(|s| line.contains(&s.wait)) {
                        match check.screen.step(step) {
                            Ok(summary) => {
                                println!("  screen {}/{}  {summary}", display_next + 1, check.steps.len());
                                display_next += 1;
                            }
                            Err(e) => {
                                kill(&mut child);
                                return Err(e.context(format!(
                                    "screen step {} ('{}') failed (log: {})",
                                    display_next + 1,
                                    step.wait,
                                    log_path.display()
                                )));
                            }
                        }
                    }
                }
                while next < steps.len() && line.contains(&steps[next]) {
                    println!("  step {}/{}  {line}", next + 1, steps.len());
                    next += 1;
                }
            }
            Ok(None) => open_streams -= 1,
            Err(_) => {
                kill(&mut child);
                // A screen step that never came is usually why the boot never finished (the test
                // clicks only once the screen is right), so name it first.
                let screen = display
                    .as_ref()
                    .and_then(|check| check.steps.get(display_next).map(|s| (display_next + 1, s)))
                    .map(|(n, s)| format!("screen step {n} ('{}'), then ", s.wait))
                    .unwrap_or_default();
                bail!(
                    "timed out after {timeout_secs}s waiting for {screen}'{}' (log: {})",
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
    if let Some(check) = &display {
        if let Some(step) = check.steps.get(display_next) {
            bail!("screen step {} never ran: '{}' did not reach the console", display_next + 1, step.wait);
        }
    }
    println!("  PASS");
    Ok(())
}

fn kill(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn kernel() -> Assembled {
        Assembled::Kernel {
            dir: PathBuf::from("/out/images/desktop"),
            kernel: PathBuf::from("/out/images/desktop/vmlinuz"),
            initramfs: PathBuf::from("/out/images/desktop/initramfs.cpio.gz"),
            cmdline: "console=ttyS0".into(),
        }
    }

    fn args(display: Option<Display>) -> Vec<String> {
        let boot = Boot { extra: "", scratch: false, reboot: true, credentials: Vec::new(), display };
        let cmd = qemu(&kernel(), &boot).unwrap();
        cmd.get_args().map(|a| a.to_string_lossy().into_owned()).collect()
    }

    /// The value after `flag`, for each time it appears.
    fn values<'a>(args: &'a [String], flag: &str) -> Vec<&'a str> {
        args.windows(2).filter(|w| w[0] == flag).map(|w| w[1].as_str()).collect()
    }

    #[test]
    fn a_run_without_a_display_has_only_the_console() {
        let args = args(None);
        assert!(args.contains(&"-nographic".to_string()));
        for flag in ["-vnc", "-qmp", "-device", "-object"] {
            assert!(values(&args, flag).is_empty(), "{flag} in {args:?}");
        }
    }

    #[test]
    fn a_run_with_a_display_serves_virtio_gpu_over_vnc_with_a_password() {
        let args = args(Some(Display::Vnc(Path::new("/tmp/forge-vnc-1.secret"))));
        // The console stays on the terminal, and Ctrl-A X still quits.
        assert!(args.contains(&"-nographic".to_string()));
        assert_eq!(values(&args, "-vga"), ["none"]);
        assert_eq!(values(&args, "-device"), ["virtio-gpu-pci", "virtio-tablet-pci", "virtio-keyboard-pci"]);
        assert_eq!(values(&args, "-object"), ["secret,id=vnc-password,format=raw,file=/tmp/forge-vnc-1.secret"]);
        assert_eq!(values(&args, "-vnc"), ["0.0.0.0:0,password-secret=vnc-password"]);
        assert!(values(&args, "-qmp").is_empty());
    }

    #[test]
    fn a_test_reads_the_same_screen_through_qmp_and_serves_no_vnc() {
        let args = args(Some(Display::Qmp(Path::new("/tmp/forge-qmp-1.sock"))));
        assert_eq!(values(&args, "-device"), ["virtio-gpu-pci", "virtio-tablet-pci", "virtio-keyboard-pci"]);
        assert_eq!(values(&args, "-qmp"), ["unix:/tmp/forge-qmp-1.sock,server=on,wait=off"]);
        assert!(values(&args, "-vnc").is_empty());
    }

    #[test]
    fn the_vnc_password_is_eight_unambiguous_characters_made_anew() {
        let first = vnc_password().unwrap();
        assert_eq!(first.len(), 8);
        assert!(first.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()), "{first}");
        assert!(!first.contains(['0', 'o', '1', 'l']), "{first}");
        // 40 bits apiece: two the same would mean the source is not random.
        assert_ne!(first, vnc_password().unwrap());
    }

    #[test]
    fn the_password_file_is_its_owners_alone() {
        use std::os::unix::fs::PermissionsExt;
        let path = std::env::temp_dir().join(format!("forge-vnc-test-{}.secret", std::process::id()));
        write_private(&path, b"abcdefgh").unwrap();
        let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(std::fs::read(&path).unwrap(), b"abcdefgh");
        std::fs::remove_file(&path).unwrap();
        assert_eq!(mode, 0o600);
    }
}
