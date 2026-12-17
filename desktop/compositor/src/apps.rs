//! Apps, as the shell names them: a window's app is its app_id, and the app's name is the `Name` of
//! its desktop entry, or else the window's title. The top bar and the dock both name apps so.

use std::collections::HashMap;

/// Where desktop entries are.
const APPLICATIONS: &str = "/usr/share/applications";

/// The names desktop entries give, read once per app_id.
#[derive(Default)]
pub struct Apps {
    names: HashMap<String, Option<String>>,
}

impl Apps {
    /// An app's name: its desktop entry's `Name`, or else the window's title.
    pub fn name(&mut self, app_id: &str, title: &str) -> String {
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
/// `\s`, `\n`, `\t`, `\r` and `\\`. A line break or a tab becomes a space: names are drawn on one
/// line.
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
