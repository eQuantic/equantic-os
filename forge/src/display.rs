//! Reads the guest's screen back from QEMU's display device and checks it,
//! and drives the guest's pointer, through QMP.

use crate::evidence::{Check, Evidence, Mark};
use crate::image::{Button, DisplayStep, Golden, PixelSpec};
use anyhow::{Context, Result, bail};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// How many moves a drag is sent as.
const DRAG_STEPS: u32 = 10;
/// A click is held and spaced as a hand would: libinput takes a press and a release closer than
/// 25 ms for a bouncing switch and drops them, so a double-click sent at once arrives as one click.
const CLICK_HOLD: Duration = Duration::from_millis(50);
const CLICK_GAP: Duration = Duration::from_millis(150);
/// Keys held through a drag or a click go down this long before it and come up this long after it.
/// The keyboard and the pointer are two devices: a compositor that reads input late takes each
/// device's queued events in turn, so a key sent just before a drag can reach it after the drag.
const KEY_LEAD: Duration = Duration::from_millis(600);
/// A check is tried on this many screenshots, this far apart, before it fails: the guest has just
/// said it drew, and the host side may lag a frame behind.
const TRIES: usize = 10;
const PAUSE: Duration = Duration::from_millis(500);

pub struct Screen {
    socket: PathBuf,
    dump: PathBuf,
    /// Where each step's picture and the page go, when they are kept.
    evidence: Option<Evidence>,
    /// The first and the last screenshot the current step took: the first shows a failure before a
    /// guest that went on to power off went black, the last what a passing check passed on.
    first: Option<Picture>,
    last: Option<Picture>,
    /// How many steps have run: the number of the next step's picture.
    steps: usize,
    /// The left button is down: an earlier step's drag held it for a later one to release.
    held: bool,
}

/// A screenshot: width, height and RGB bytes, row by row.
#[derive(Clone)]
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
            evidence: None,
            first: None,
            last: None,
            steps: 0,
            held: false,
        }
    }

    /// Keeps a picture of each of the test's `total` steps in `dir`, marked, and a page of them.
    /// A folder that cannot be made is said, and the test runs without them: its verdict is the
    /// boot's.
    pub fn keeping_evidence(mut self, dir: &Path, total: usize) -> Self {
        match Evidence::new(dir, total) {
            Ok(evidence) => self.evidence = Some(evidence),
            Err(e) => {
                println!("  warning: the screen steps' pictures will not be kept: {e:#}");
                // An earlier run's page must not pass for this one's.
                let _ = std::fs::remove_file(dir.join("index.html"));
            }
        }
        self
    }

    /// Runs one step: checks its pixels, then moves the pointer, releases a held button, drags and
    /// clicks.
    /// Returns what was done, for the test's output.
    pub fn step(&mut self, step: &DisplayStep) -> Result<String> {
        self.steps += 1;
        let mut done = Vec::new();
        let checked = self.check(step, &mut done);
        // The picture is kept whether the step passed or not: a failure is when it is wanted most.
        // One that cannot be written is said, and the test goes on: its verdict is the boot's.
        if self.evidence.is_some() {
            let failure = checked.as_ref().err().map(|e| format!("{e:#}"));
            if let Err(e) = self.keep(step, &done, failure.as_deref()) {
                println!("  warning: this step's picture was not kept: {e:#}");
            }
        }
        checked?;
        if let Some(at) = step.pointer {
            self.move_pointer(at)?;
            done.push(format!("pointer to {},{}", at[0], at[1]));
        }
        if step.release {
            if !self.held {
                bail!("release needs a button an earlier step's hold kept down");
            }
            self.button("left", false)?;
            self.held = false;
            done.push("release".to_string());
        }
        if step.hold && step.drag_to.is_none() {
            bail!("hold needs drag_to: it keeps the drag's button down");
        }
        if self.held && (step.drag_to.is_some() || step.click.is_some()) {
            bail!("the left button is held by an earlier step's hold: release it first");
        }
        if !step.keys.is_empty() {
            if step.drag_to.is_none() && step.click.is_none() {
                bail!("keys are held through a drag or a click: the step has neither");
            }
            if step.hold {
                bail!("keys cannot be held past their step: a held drag takes none");
            }
            for key in &step.keys {
                self.key(key, true)?;
            }
            std::thread::sleep(KEY_LEAD);
            done.push(format!("{} held", step.keys.join("+")));
        }
        // The keys come up whatever the drag or the click did: a key left down would change every
        // step after it.
        let acted = self.drag(step, &mut done).and_then(|()| self.click(step, &mut done));
        if !step.keys.is_empty() {
            std::thread::sleep(KEY_LEAD);
        }
        for key in step.keys.iter().rev() {
            self.key(key, false)?;
        }
        acted?;
        if done.is_empty() {
            done.push("seen".into());
        }
        Ok(done.join(", "))
    }

    /// The step's drag, if it has one.
    fn drag(&mut self, step: &DisplayStep, done: &mut Vec<String>) -> Result<()> {
        if let Some(to) = step.drag_to {
            let Some(from) = step.pointer else {
                bail!("drag_to needs pointer: the drag starts where the pointer is moved to");
            };
            self.button("left", true)?;
            // In steps, so the guest sees motion with the button down, as a hand would make it.
            for i in 1..=DRAG_STEPS {
                let t = f64::from(i) / f64::from(DRAG_STEPS);
                self.move_pointer([from[0] + (to[0] - from[0]) * t, from[1] + (to[1] - from[1]) * t])?;
                std::thread::sleep(Duration::from_millis(20));
            }
            if step.hold {
                self.held = true;
                done.push(format!("drag to {},{}, held", to[0], to[1]));
            } else {
                self.button("left", false)?;
                done.push(format!("drag to {},{}", to[0], to[1]));
            }
        }
        Ok(())
    }

    /// The step's click, if it has one.
    fn click(&mut self, step: &DisplayStep, done: &mut Vec<String>) -> Result<()> {
        if let Some(button) = step.click {
            let name = match button {
                Button::Left => "left",
                Button::Right => "right",
                Button::Middle => "middle",
            };
            if step.clicks == 0 {
                bail!("clicks must be 1 or more");
            }
            for i in 0..step.clicks {
                if i > 0 {
                    std::thread::sleep(CLICK_GAP);
                }
                self.button(name, true)?;
                std::thread::sleep(CLICK_HOLD);
                self.button(name, false)?;
            }
            done.push(match step.clicks {
                1 => format!("{name} click"),
                2 => format!("{name} double-click"),
                n => format!("{n} {name} clicks"),
            });
        }
        Ok(())
    }

    /// A step's checks: its pixels, then its reference picture. Each starts its own first and last
    /// screenshot, so a failing check's picture is its own first, not one the check before it took.
    fn check(&mut self, step: &DisplayStep, done: &mut Vec<String>) -> Result<()> {
        self.first = None;
        self.last = None;
        if !step.pixels.is_empty() {
            done.push(self.expect(step)?);
        }
        if let Some(golden) = &step.golden {
            self.first = None;
            done.push(self.compare(golden, step.tolerance)?);
        }
        Ok(())
    }

    /// Records the step's picture, marked with its checks: the screenshot a failing check first
    /// failed on, or the one a passing check passed on, or for a step that checks nothing, one taken
    /// now, before its pointer moves.
    fn keep(&mut self, step: &DisplayStep, done: &[String], failure: Option<&str>) -> Result<()> {
        let chosen = if failure.is_some() { self.first.clone().or(self.last.clone()) } else { self.last.clone() };
        let picture = match chosen {
            Some(picture) => picture,
            None => match self.capture() {
                Ok(picture) => picture,
                // No screen to keep (QEMU already gone): the page still says how the step ended.
                Err(e) => {
                    let outcome = failure.map_or_else(|| format!("no screenshot: {e:#}"), str::to_string);
                    if let Some(evidence) = &mut self.evidence {
                        evidence.record(self.steps, &step.wait, None, &[], Vec::new(), &outcome, false)?;
                    }
                    return Ok(());
                }
            },
        };
        let mut marks = Vec::new();
        let mut checks = Vec::new();
        for pixel in &step.pixels {
            let (x, y) = match place(&picture, pixel) {
                Ok(at) => at,
                Err(e) => {
                    checks.push(Check {
                        what: format!("pixel {:?} + {:?}", pixel.at, pixel.offset),
                        expected: pixel.rgb.clone(),
                        found: format!("{e:#}"),
                        held: false,
                    });
                    continue;
                }
            };
            let want = parse_rgb(&pixel.rgb)?;
            let got = picture.at(x, y);
            let held = got.iter().zip(want).all(|(g, w)| g.abs_diff(w) <= step.tolerance);
            marks.push(Mark::Pixel { x, y, held });
            checks.push(Check {
                what: format!("pixel ({x},{y})"),
                expected: pixel.rgb.clone(),
                found: format!("#{:02x}{:02x}{:02x}", got[0], got[1], got[2]),
                held,
            });
        }
        // The reference picture is checked after the pixels, so it ran unless the pixels failed.
        let golden_ran = failure.is_none() || step.pixels.is_empty() || !done.is_empty();
        if let Some(golden) = step.golden.as_ref().filter(|_| golden_ran) {
            let [x, y] = golden.at.map(|v| v as usize);
            let [w, h] = golden.size.map(|v| v as usize);
            let differing = differing_from(&picture, golden, step.tolerance).unwrap_or(usize::MAX);
            let held = differing == 0;
            marks.push(Mark::Region { x, y, w, h, held });
            checks.push(Check {
                what: format!("{w}x{h} at {x},{y}"),
                expected: golden.file.clone(),
                found: match differing {
                    0 => "the same".into(),
                    usize::MAX => "unreadable".into(),
                    n => format!("{n} pixels differ"),
                },
                held,
            });
        }
        let outcome = match failure {
            Some(why) => why.to_string(),
            None if done.is_empty() => "seen".into(),
            None => done.join(", "),
        };
        if let Some(evidence) = &mut self.evidence {
            let screen = Some((picture.width, picture.height, picture.rgb.as_slice()));
            evidence.record(self.steps, &step.wait, screen, &marks, checks, &outcome, failure.is_none())?;
        }
        Ok(())
    }

    /// Moves the pointer to `at`, fractions of the screen.
    fn move_pointer(&self, [fx, fy]: [f64; 2]) -> Result<()> {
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
        )
    }

    /// Presses or releases a key, by QEMU's name for it.
    fn key(&self, name: &str, down: bool) -> Result<()> {
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_') {
            bail!("key {name:?} is not one of QEMU's key names (lower case, digits and _)");
        }
        self.command(
            "input-send-event",
            &format!(r#"{{"events":[{{"type":"key","data":{{"down":{down},"key":{{"type":"qcode","data":"{name}"}}}}}}]}}"#),
        )
    }

    /// Presses or releases a pointer button.
    fn button(&self, name: &str, down: bool) -> Result<()> {
        self.command(
            "input-send-event",
            &format!(r#"{{"events":[{{"type":"btn","data":{{"down":{down},"button":"{name}"}}}}]}}"#),
        )
    }

    /// Passes when every pixel in `step` matches, retried as `retry` says.
    fn expect(&mut self, spec: &DisplayStep) -> Result<String> {
        let dump = self.dump.display().to_string();
        let outcome = retry(TRIES, PAUSE, || self.capture(), |picture| {
            let wrong = mismatches(picture, spec)?;
            Ok(if wrong.is_empty() {
                Ok(format!("{}x{}, {} pixels as expected ({dump})", picture.width, picture.height, spec.pixels.len()))
            } else {
                Err(wrong.join("; "))
            })
        })?;
        outcome.or_else(|last| bail!("the screen does not show what it should: {last} (screenshot: {dump})"))
    }

    /// Passes when the region matches its reference picture, every pixel within the tolerance in
    /// every channel, retried for a few seconds as `expect` is. With FORGE_UPDATE_GOLDENS=1 the
    /// region is written to the file instead, to be looked at and committed.
    fn compare(&mut self, golden: &Golden, tolerance: u8) -> Result<String> {
        let path = Path::new(&golden.file);
        let [x, y] = golden.at.map(|v| v as usize);
        let [w, h] = golden.size.map(|v| v as usize);
        if std::env::var_os("FORGE_UPDATE_GOLDENS").is_some_and(|v| v == "1") {
            let picture = self.capture()?;
            let region = crop(&picture, x, y, w, h)?;
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir)?;
            }
            std::fs::write(path, write_ppm(&region))?;
            return Ok(format!("golden {} written ({w}x{h} at {x},{y})", golden.file));
        }
        let expected = parse_ppm(&std::fs::read(path).with_context(|| {
            format!("no reference picture {}: write it with FORGE_UPDATE_GOLDENS=1, look at it, commit it", golden.file)
        })?)?;
        if (expected.width, expected.height) != (w, h) {
            bail!("{} is {}x{}, the region is {w}x{h}", golden.file, expected.width, expected.height);
        }
        let dump = self.dump.display().to_string();
        let outcome = retry(TRIES, PAUSE, || self.capture(), |picture| {
            let region = crop(picture, x, y, w, h)?;
            let differing: Vec<usize> = (0..w * h)
                .filter(|i| {
                    (0..3).any(|c| region.rgb[i * 3 + c].abs_diff(expected.rgb[i * 3 + c]) > tolerance)
                })
                .collect();
            let Some(&first) = differing.first() else {
                return Ok(Ok(format!("{w}x{h} at {x},{y} as {}", golden.file)));
            };
            let px = |p: &Picture| format!("#{:02x}{:02x}{:02x}", p.rgb[first * 3], p.rgb[first * 3 + 1], p.rgb[first * 3 + 2]);
            Ok(Err(format!(
                "{} of {} pixels differ from {} (the first at {},{}: {} where the reference has {})",
                differing.len(),
                w * h,
                golden.file,
                x + first % w,
                y + first / w,
                px(&region),
                px(&expected)
            )))
        })?;
        outcome.or_else(|last| bail!("{last} (screenshot: {dump})"))
    }

    fn capture(&mut self) -> Result<Picture> {
        let _ = std::fs::remove_file(&self.dump);
        let path = self.dump.to_str().context("screenshot path is not UTF-8")?;
        if path.contains(['"', '\\']) {
            bail!("screenshot path {path} cannot go into a QMP command");
        }
        self.command("screendump", &format!(r#"{{"filename":"{path}"}}"#))?;
        let picture = parse_ppm(&std::fs::read(&self.dump).with_context(|| format!("read {path}"))?)?;
        if self.evidence.is_some() {
            if self.first.is_none() {
                self.first = Some(picture.clone());
            }
            self.last = Some(picture.clone());
        }
        Ok(picture)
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

/// Runs `check` on screenshots from `capture`, up to `tries` of them `pause` apart, until it passes
/// (`Ok(Ok(done))`); after the last, its failure (`Ok(Err(why))`). The failure is the last
/// screenshot's, and the first one's too when that said something else: while a step waits for the
/// screen to come right, the guest may finish its boot and power off, and the screen go black, so
/// the first is often the one that shows what went wrong. A screenshot that cannot be taken once
/// the check has failed (QEMU's socket gone with the guest) ends the tries with that failure, and
/// the screenshot's error after it.
fn retry<T>(
    tries: usize,
    pause: Duration,
    mut capture: impl FnMut() -> Result<Picture>,
    mut check: impl FnMut(&Picture) -> Result<std::result::Result<T, String>>,
) -> Result<std::result::Result<T, String>> {
    let mut first: Option<String> = None;
    let mut last: Option<String> = None;
    let why = |first: Option<String>, last: Option<String>| match (first, last) {
        (Some(first), Some(last)) if first != last => format!("{first}; on the last screenshot: {last}"),
        (first, last) => last.or(first).unwrap_or_default(),
    };
    for _ in 0..tries {
        let picture = match capture() {
            Ok(picture) => picture,
            Err(e) if first.is_some() => {
                return Ok(Err(format!("{}; then no screenshot could be taken: {e:#}", why(first, last))));
            }
            Err(e) => return Err(e),
        };
        match check(&picture)? {
            Ok(done) => return Ok(Ok(done)),
            Err(wrong) => {
                first.get_or_insert_with(|| wrong.clone());
                last = Some(wrong);
            }
        }
        std::thread::sleep(pause);
    }
    Ok(Err(why(first, last)))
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

impl Picture {
    fn at(&self, x: usize, y: usize) -> [u8; 3] {
        let i = (y * self.width + x) * 3;
        [self.rgb[i], self.rgb[i + 1], self.rgb[i + 2]]
    }
}

/// Where a checked pixel is on the screen: its fractions of the width and height, plus its offset.
fn place(picture: &Picture, pixel: &PixelSpec) -> Result<(usize, usize)> {
    let [fx, fy] = pixel.at;
    if !(0.0..1.0).contains(&fx) || !(0.0..1.0).contains(&fy) {
        bail!("pixel position {:?} must be fractions in [0, 1)", pixel.at);
    }
    let x = (fx * picture.width as f64) as i64 + i64::from(pixel.offset[0]);
    let y = (fy * picture.height as f64) as i64 + i64::from(pixel.offset[1]);
    if x < 0 || y < 0 || x >= picture.width as i64 || y >= picture.height as i64 {
        bail!("pixel {:?} + {:?} is off the {}x{} screen", pixel.at, pixel.offset, picture.width, picture.height);
    }
    Ok((x as usize, y as usize))
}

/// How many pixels of `golden`'s region on `picture` differ from its reference picture by more
/// than `tolerance` in a channel.
fn differing_from(picture: &Picture, golden: &Golden, tolerance: u8) -> Result<usize> {
    let [x, y] = golden.at.map(|v| v as usize);
    let [w, h] = golden.size.map(|v| v as usize);
    let expected = parse_ppm(&std::fs::read(&golden.file)?)?;
    let region = crop(picture, x, y, w, h)?;
    if (expected.width, expected.height) != (w, h) {
        bail!("{} is not {w}x{h}", golden.file);
    }
    Ok((0..w * h)
        .filter(|i| (0..3).any(|c| region.rgb[i * 3 + c].abs_diff(expected.rgb[i * 3 + c]) > tolerance))
        .count())
}

fn mismatches(picture: &Picture, spec: &DisplayStep) -> Result<Vec<String>> {
    let mut wrong = Vec::new();
    for pixel in &spec.pixels {
        let want = parse_rgb(&pixel.rgb)?;
        let (x, y) = place(picture, pixel)?;
        let got = picture.at(x, y);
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

/// The region of a picture at (x, y), w by h pixels.
fn crop(picture: &Picture, x: usize, y: usize, w: usize, h: usize) -> Result<Picture> {
    // An empty region holds no pixel, so comparing it would pass whatever the screen shows.
    if w == 0 || h == 0 {
        bail!("the region {w}x{h} at {x},{y} is empty");
    }
    if x + w > picture.width || y + h > picture.height {
        bail!("the region {w}x{h} at {x},{y} is off the {}x{} screen", picture.width, picture.height);
    }
    let mut rgb = Vec::with_capacity(w * h * 3);
    for row in y..y + h {
        let start = (row * picture.width + x) * 3;
        rgb.extend_from_slice(&picture.rgb[start..start + w * 3]);
    }
    Ok(Picture { width: w, height: h, rgb })
}

/// A binary PPM (P6) of a picture.
fn write_ppm(picture: &Picture) -> Vec<u8> {
    let mut out = format!("P6\n{} {}\n255\n", picture.width, picture.height).into_bytes();
    out.extend_from_slice(&picture.rgb);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 4x3 picture whose every pixel holds its own index, so a crop shows where it came from.
    fn numbered() -> Picture {
        let rgb = (0..12u8).flat_map(|i| [i, i, i]).collect();
        Picture { width: 4, height: 3, rgb }
    }

    /// A check that fails on every screenshot, saying so.
    fn never(_: &Picture) -> Result<std::result::Result<(), String>> {
        Ok(Err("(1,1) is #000000, expected #ffffff".into()))
    }

    #[test]
    fn a_check_passes_on_a_later_screenshot() {
        let mut shown = 0;
        let outcome = retry(3, Duration::ZERO, || Ok(numbered()), |_| {
            shown += 1;
            Ok(if shown < 2 { Err("not yet".into()) } else { Ok(shown) })
        });
        assert_eq!(outcome.unwrap(), Ok(2));
    }

    #[test]
    fn a_check_fails_with_its_last_mismatch() {
        let outcome = retry(3, Duration::ZERO, || Ok(numbered()), never).unwrap();
        assert_eq!(outcome, Err("(1,1) is #000000, expected #ffffff".into()));
    }

    #[test]
    fn a_guest_gone_while_a_check_waits_fails_with_the_mismatch() {
        // The first screenshot shows the wrong pixel; by the second, QEMU has exited.
        let mut taken = 0;
        let capture = || {
            taken += 1;
            if taken == 1 { Ok(numbered()) } else { Err(anyhow::anyhow!("connect to QMP: No such file or directory")) }
        };
        let why = retry(3, Duration::ZERO, capture, never).unwrap().unwrap_err();
        assert!(why.starts_with("(1,1) is #000000, expected #ffffff; then"), "{why}");
        assert!(why.contains("No such file or directory"), "{why}");
    }

    #[test]
    fn a_failure_names_the_first_screenshot_when_the_last_differs() {
        // Right after the marker the screen is wrong; then the guest powers off and it goes black.
        let mut shown = 0;
        let check = |_: &Picture| -> Result<std::result::Result<(), String>> {
            shown += 1;
            Ok(Err(if shown == 1 { "(5,5) is #80b85c, expected #0c1c31" } else { "(5,5) is #000000, expected #0c1c31" }.into()))
        };
        let why = retry(3, Duration::ZERO, || Ok(numbered()), check).unwrap().unwrap_err();
        assert_eq!(why, "(5,5) is #80b85c, expected #0c1c31; on the last screenshot: (5,5) is #000000, expected #0c1c31");
    }

    #[test]
    fn a_screenshot_that_never_came_is_the_error() {
        let outcome = retry(3, Duration::ZERO, || Err(anyhow::anyhow!("connect to QMP")), never);
        assert!(outcome.is_err());
    }

    #[test]
    fn crop_takes_the_region_row_by_row() {
        let region = crop(&numbered(), 1, 1, 2, 2).unwrap();
        assert_eq!((region.width, region.height), (2, 2));
        let firsts: Vec<u8> = region.rgb.chunks(3).map(|px| px[0]).collect();
        assert_eq!(firsts, [5, 6, 9, 10]);
    }

    #[test]
    fn crop_refuses_an_empty_region() {
        for (w, h) in [(0, 2), (2, 0), (0, 0)] {
            let error = crop(&numbered(), 1, 1, w, h).err().map(|e| e.to_string());
            assert!(error.as_deref().is_some_and(|e| e.contains("is empty")), "{w}x{h}: {error:?}");
        }
    }

    #[test]
    fn crop_refuses_a_region_off_the_screen() {
        assert!(crop(&numbered(), 3, 0, 2, 1).is_err());
        assert!(crop(&numbered(), 0, 2, 1, 2).is_err());
    }

    #[test]
    fn a_written_reference_reads_back_the_same() {
        let picture = numbered();
        let read = parse_ppm(&write_ppm(&picture)).unwrap();
        assert_eq!((read.width, read.height, read.rgb), (picture.width, picture.height, picture.rgb));
    }
}
