//! The top bar: drawn by eqos-chrome, kept up to date with the active app and the clock.
//!
//! The clock's timer is a `timerfd` on the wall clock, armed for the next whole minute. With
//! `TFD_TIMER_CANCEL_ON_SET` it also wakes when the wall clock is set, and since it waits for an
//! absolute time on the wall clock, a suspend does not leave the bar behind.

use crate::{state::State, text};
use eqos_chrome::{Text, symbol::Symbol, topbar};
use smithay::{
    backend::renderer::element::memory::MemoryRenderBuffer,
    reexports::calloop::{Interest, LoopHandle, Mode, PostAction, generic::Generic},
};
use std::{
    collections::HashMap,
    error::Error,
    io,
    os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, OwnedFd},
};

pub use topbar::{HEIGHT, Look};

/// Where desktop entries are.
const APPLICATIONS: &str = "/usr/share/applications";

unsafe extern "C" {
    /// glibc's: reads the time zone again, so a new /etc/localtime is followed.
    fn tzset();
}

/// The bar's picture, redrawn when what it shows changes.
pub struct TopBar {
    look: Option<Look>,
    /// The clock's text, formatted when the timer fires rather than on every frame.
    pub clock: String,
    pub buffer: MemoryRenderBuffer,
    symbol: Symbol,
    /// The name each app_id's desktop entry gives, read once.
    names: HashMap<String, Option<String>>,
}

impl TopBar {
    pub fn new() -> Self {
        TopBar {
            look: None,
            clock: clock_now(),
            buffer: MemoryRenderBuffer::default(),
            symbol: Symbol::new(),
            names: HashMap::new(),
        }
    }

    /// Brings the picture up to `look`.
    pub fn update(&mut self, look: Look, fonts: &mut Text) {
        if self.look.as_ref() != Some(&look) {
            self.buffer = text::buffer(&topbar::draw(&look, fonts, &self.symbol));
            self.look = Some(look);
        }
    }

    /// What the bar shows now.
    pub fn look(&self) -> Option<&Look> {
        self.look.as_ref()
    }

    /// An app's name: its desktop entry's `Name`, or else the window's title.
    pub fn app_name(&mut self, app_id: &str, title: &str) -> String {
        let entry = self.names.entry(app_id.to_string()).or_insert_with(|| desktop_entry_name(app_id));
        entry.clone().unwrap_or_else(|| title.to_string())
    }
}

/// The `Name` of the `[Desktop Entry]` group of the app's desktop entry, when it has one.
fn desktop_entry_name(app_id: &str) -> Option<String> {
    if app_id.is_empty() || app_id.contains('/') {
        return None;
    }
    let text = std::fs::read_to_string(format!("{APPLICATIONS}/{app_id}.desktop")).ok()?;
    let mut in_entry = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            in_entry = line == "[Desktop Entry]";
        } else if in_entry {
            if let Some(name) = line.strip_prefix("Name=") {
                return Some(unescape(name.trim())).filter(|n| !n.is_empty());
            }
        }
    }
    None
}

/// A desktop entry's string, its escapes undone as the Desktop Entry Specification lists them:
/// `\s`, `\n`, `\t`, `\r` and `\\`. A line break or a tab becomes a space: the bar has one line.
fn unescape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('s' | 'n' | 't' | 'r') => out.push(' '),
            Some('\\') => out.push('\\'),
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    out
}

/// The clock's text for now, in the system's time zone.
pub fn clock_now() -> String {
    // Safety: plain libc calls on values owned here.
    unsafe {
        tzset();
        let now = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&now, &mut tm).is_null() {
            return String::new();
        }
        topbar::clock_text(tm.tm_wday as usize, tm.tm_mday as u32, tm.tm_mon as usize, tm.tm_hour as u32, tm.tm_min as u32)
    }
}

/// Wakes the compositor as each minute turns on the wall clock, and when the wall clock is set.
pub fn watch_clock(handle: &LoopHandle<'static, State>) -> Result<(), Box<dyn Error>> {
    // Safety: a new descriptor, owned at once.
    let fd = unsafe { libc::timerfd_create(libc::CLOCK_REALTIME, libc::TFD_CLOEXEC | libc::TFD_NONBLOCK) };
    if fd < 0 {
        return Err(format!("clock timer: {}", io::Error::last_os_error()).into());
    }
    let fd = unsafe { OwnedFd::from_raw_fd(fd) };
    arm(fd.as_fd())?;
    handle.insert_source(Generic::new(fd, Interest::READ, Mode::Level), |_, fd, state| {
        // The expirations, or ECANCELED when the clock was set: the read clears either.
        let mut expirations = [0u8; 8];
        // Safety: reads 8 bytes into a buffer of 8.
        let _ = unsafe { libc::read(fd.as_fd().as_raw_fd(), expirations.as_mut_ptr().cast(), 8) };
        if let Err(e) = arm(fd.as_fd()) {
            tracing::warn!("clock timer: {e}");
        }
        state.refresh_clock();
        Ok(PostAction::Continue)
    })?;
    Ok(())
}

/// Arms the timer for the next whole minute on the wall clock.
fn arm(fd: BorrowedFd<'_>) -> io::Result<()> {
    // Safety: plain libc calls on values owned here.
    unsafe {
        let mut now: libc::timespec = std::mem::zeroed();
        libc::clock_gettime(libc::CLOCK_REALTIME, &mut now);
        let mut spec: libc::itimerspec = std::mem::zeroed();
        spec.it_value.tv_sec = (now.tv_sec / 60 + 1) * 60;
        let flags = libc::TFD_TIMER_ABSTIME | libc::TFD_TIMER_CANCEL_ON_SET;
        if libc::timerfd_settime(fd.as_raw_fd(), flags, &spec, std::ptr::null_mut()) < 0 {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(())
}
