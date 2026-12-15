//! What the compositor tells the system: readiness to systemd, and, in test
//! boots only, one line per fact the boot test checks.

use std::fs::OpenOptions;
use std::io::Write;
use std::os::unix::net::UnixDatagram;
use std::path::Path;
use std::sync::OnceLock;

/// True when the kernel command line has `equanticos.test`.
fn testing() -> bool {
    static TESTING: OnceLock<bool> = OnceLock::new();
    *TESTING.get_or_init(|| {
        std::fs::read_to_string("/proc/cmdline")
            .map(|cmdline| cmdline.split_whitespace().any(|w| w == "equanticos.test=1"))
            .unwrap_or(false)
    })
}

/// A fact for the boot test, on stdout (the console), and in `marks` in the runtime directory, where
/// `boot-check` can read what the screen has shown: it cannot read the console. Silent outside
/// tests.
pub fn mark(line: &str) {
    if testing() {
        println!("{line}");
        if let Some(dir) = std::env::var_os("XDG_RUNTIME_DIR") {
            let file = OpenOptions::new().create(true).append(true).open(Path::new(&dir).join("marks"));
            if let Err(e) = file.and_then(|mut f| writeln!(f, "{line}")) {
                tracing::warn!("marks: {e}");
            }
        }
    }
}

/// Text a client supplies (a title, an app_id), made safe for a line of facts: no control character
/// can start a line of its own, and no quote can end a quoted field early.
pub fn clean(text: &str) -> String {
    text.chars().map(|c| if c.is_control() { ' ' } else if c == '"' { '\'' } else { c }).collect()
}

/// Tells systemd (Type=notify) that the compositor is up: the first frame is
/// on the screen and clients can connect.
pub fn notify_ready() {
    let Some(path) = std::env::var_os("NOTIFY_SOCKET") else {
        return;
    };
    let Ok(socket) = UnixDatagram::unbound() else {
        return;
    };
    let bytes = path.as_encoded_bytes();
    let sent = if let Some(name) = bytes.strip_prefix(b"@") {
        use std::os::linux::net::SocketAddrExt;
        std::os::unix::net::SocketAddr::from_abstract_name(name)
            .and_then(|addr| socket.send_to_addr(b"READY=1", &addr))
    } else {
        socket.send_to(b"READY=1", &path)
    };
    if let Err(e) = sent {
        tracing::warn!("could not notify systemd: {e}");
    }
}
