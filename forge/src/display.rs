//! Reads the guest's screen back from QEMU's display device and checks it,
//! and drives the guest's pointer, through QMP.

use crate::image::{Button, DisplayStep};
use anyhow::{Context, Result, bail};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub struct Screen {
    socket: PathBuf,
    dump: PathBuf,
}

/// A screenshot: width, height and RGB bytes, row by row.
struct Picture {
    width: usize,
    height: usize,
    rgb: Vec<u8>,
}

impl Screen {
    pub fn new(socket: &Path, dump: &Path) -> Self {
        Screen {
            socket: socket.to_path_buf(),
            dump: dump.to_path_buf(),
        }
    }

    /// Runs one step: checks its pixels, then moves the pointer and clicks.
    /// Returns what was done, for the test's output.
    pub fn step(&mut self, step: &DisplayStep) -> Result<String> {
        let mut done = Vec::new();
        if !step.pixels.is_empty() {
            done.push(self.expect(step)?);
        }
        if let Some([fx, fy]) = step.pointer {
            if !(0.0..1.0).contains(&fx) || !(0.0..1.0).contains(&fy) {
                bail!("pointer position {:?} must be fractions in [0, 1)", [fx, fy]);
            }
            // QEMU's absolute axes run from 0 to 0x7fff across the screen.
            let axis = |f: f64| (f * f64::from(0x7fff)).round() as u32;
            self.command(
                "input-send-event",
                &format!(
                    r#"{{"events":[{{"type":"abs","data":{{"axis":"x","value":{}}}}},{{"type":"abs","data":{{"axis":"y","value":{}}}}}]}}"#,
                    axis(fx),
                    axis(fy)
                ),
            )?;
            done.push(format!("pointer to {fx},{fy}"));
        }
        if let Some(button) = step.click {
            let name = match button {
                Button::Left => "left",
                Button::Right => "right",
                Button::Middle => "middle",
            };
            for down in [true, false] {
                self.command(
                    "input-send-event",
                    &format!(r#"{{"events":[{{"type":"btn","data":{{"down":{down},"button":"{name}"}}}}]}}"#),
                )?;
            }
            done.push(format!("{name} click"));
        }
        if done.is_empty() {
            done.push("seen".into());
        }
        Ok(done.join(", "))
    }

    /// Passes when every pixel in `step` matches. The guest has just said it
    /// drew; the host side may lag a frame behind, so a mismatch is retried
    /// for a few seconds before it fails.
    fn expect(&mut self, spec: &DisplayStep) -> Result<String> {
        let mut last = String::new();
        for _ in 0..10 {
            let picture = self.capture()?;
            let wrong = mismatches(&picture, spec)?;
            if wrong.is_empty() {
                return Ok(format!(
                    "{}x{}, {} pixels as expected ({})",
                    picture.width,
                    picture.height,
                    spec.pixels.len(),
                    self.dump.display()
                ));
            }
            last = wrong.join("; ");
            std::thread::sleep(Duration::from_millis(500));
        }
        bail!("the screen does not show what it should: {last} (screenshot: {})", self.dump.display())
    }

    fn capture(&mut self) -> Result<Picture> {
        let _ = std::fs::remove_file(&self.dump);
        let path = self.dump.to_str().context("screenshot path is not UTF-8")?;
        if path.contains(['"', '\\']) {
            bail!("screenshot path {path} cannot go into a QMP command");
        }
        self.command("screendump", &format!(r#"{{"filename":"{path}"}}"#))?;
        parse_ppm(&std::fs::read(&self.dump).with_context(|| format!("read {path}"))?)
    }

    /// One QMP command on a fresh connection. `arguments` is JSON that forge
    /// wrote itself; nothing from the guest goes into it.
    fn command(&self, name: &str, arguments: &str) -> Result<()> {
        let stream = UnixStream::connect(&self.socket)
            .with_context(|| format!("connect to QMP at {}", self.socket.display()))?;
        stream.set_read_timeout(Some(Duration::from_secs(20)))?;
        let mut writer = stream.try_clone()?;
        let mut reader = BufReader::new(stream);
        read_reply(&mut reader, "greeting", "\"QMP\"")?;
        writeln!(writer, r#"{{"execute":"qmp_capabilities"}}"#)?;
        read_reply(&mut reader, "qmp_capabilities", "\"return\"")?;
        writeln!(writer, r#"{{"execute":"{name}","arguments":{arguments}}}"#)?;
        read_reply(&mut reader, name, "\"return\"")
    }
}

/// Reads lines until one contains `want`, skipping asynchronous events.
fn read_reply(reader: &mut impl BufRead, what: &str, want: &str) -> Result<()> {
    let mut line = String::new();
    loop {
        line.clear();
        if reader.read_line(&mut line).with_context(|| format!("QMP {what}"))? == 0 {
            bail!("QMP closed during {what}");
        }
        if line.contains("\"error\"") {
            bail!("QMP {what} failed: {}", line.trim());
        }
        if line.contains(want) {
            return Ok(());
        }
    }
}

fn mismatches(picture: &Picture, spec: &DisplayStep) -> Result<Vec<String>> {
    let mut wrong = Vec::new();
    for pixel in &spec.pixels {
        let want = parse_rgb(&pixel.rgb)?;
        let [fx, fy] = pixel.at;
        if !(0.0..1.0).contains(&fx) || !(0.0..1.0).contains(&fy) {
            bail!("pixel position {:?} must be fractions in [0, 1)", pixel.at);
        }
        let x = (fx * picture.width as f64) as i64 + i64::from(pixel.offset[0]);
        let y = (fy * picture.height as f64) as i64 + i64::from(pixel.offset[1]);
        if x < 0 || y < 0 || x >= picture.width as i64 || y >= picture.height as i64 {
            bail!("pixel {:?} + {:?} is off the {}x{} screen", pixel.at, pixel.offset, picture.width, picture.height);
        }
        let (x, y) = (x as usize, y as usize);
        let i = (y * picture.width + x) * 3;
        let got = [picture.rgb[i], picture.rgb[i + 1], picture.rgb[i + 2]];
        if got.iter().zip(want).any(|(g, w)| g.abs_diff(w) > spec.tolerance) {
            wrong.push(format!(
                "({x},{y}) is #{:02x}{:02x}{:02x}, expected {}",
                got[0], got[1], got[2], pixel.rgb
            ));
        }
    }
    Ok(wrong)
}

fn parse_rgb(text: &str) -> Result<[u8; 3]> {
    let hex = text.strip_prefix('#').filter(|h| h.len() == 6);
    let hex = hex.with_context(|| format!("colour '{text}' must be #rrggbb"))?;
    let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16);
    Ok([byte(0)?, byte(2)?, byte(4)?])
}

/// Binary PPM (P6) with 8-bit channels, which is what screendump writes.
fn parse_ppm(data: &[u8]) -> Result<Picture> {
    let mut fields = Vec::new();
    let mut pos = 0;
    while fields.len() < 4 {
        while pos < data.len() && data[pos].is_ascii_whitespace() {
            pos += 1;
        }
        if data.get(pos) == Some(&b'#') {
            while pos < data.len() && data[pos] != b'\n' {
                pos += 1;
            }
            continue;
        }
        let start = pos;
        while pos < data.len() && !data[pos].is_ascii_whitespace() {
            pos += 1;
        }
        if start == pos {
            bail!("screenshot is not a PPM file");
        }
        fields.push(std::str::from_utf8(&data[start..pos])?.to_string());
    }
    pos += 1; // the single whitespace byte before the pixels
    if fields[0] != "P6" || fields[3] != "255" {
        bail!("screenshot is {} with max {}, expected P6 with 255", fields[0], fields[3]);
    }
    let width: usize = fields[1].parse()?;
    let height: usize = fields[2].parse()?;
    let rgb = data.get(pos..pos + width * height * 3).context("screenshot is truncated")?;
    Ok(Picture {
        width,
        height,
        rgb: rgb.to_vec(),
    })
}
