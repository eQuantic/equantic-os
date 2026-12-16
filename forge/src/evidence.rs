//! What a test boot's screen steps saw, kept: a PNG of each step, as the step found the screen,
//! with what it checked marked on it (each pixel circled, each reference picture's region outlined,
//! green where it held and red where it did not), and `index.html`, a page that walks through them.
//! The page is written again after every step, so a test that stops half way leaves it whole up to
//! there.

use anyhow::{Context, Result};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Where a mark goes, and whether what it marks held.
#[derive(Clone, Debug, PartialEq)]
pub enum Mark {
    /// A pixel the step read.
    Pixel { x: usize, y: usize, held: bool },
    /// A reference picture's region: x, y, width, height.
    Region { x: usize, y: usize, w: usize, h: usize, held: bool },
}

/// One line of a step's report: what was checked, what was expected and what was found.
#[derive(Clone, Debug)]
pub struct Check {
    pub what: String,
    pub expected: String,
    pub found: String,
    pub held: bool,
}

struct Entry {
    title: String,
    wait: String,
    outcome: String,
    passed: bool,
    checks: Vec<Check>,
    /// The picture's file, when there was a screen to take.
    image: Option<String>,
}

pub struct Evidence {
    dir: PathBuf,
    total: usize,
    entries: Vec<Entry>,
}

const HELD: [u8; 3] = [0x2f, 0xbf, 0x5b];
const FAILED: [u8; 3] = [0xff, 0x30, 0x30];
const OUTLINE: [u8; 3] = [0x10, 0x10, 0x10];

impl Evidence {
    /// Starts an empty record in `dir`, of a test with `total` screen steps: what an earlier run
    /// left there goes.
    pub fn new(dir: &Path, total: usize) -> Result<Self> {
        if dir.exists() {
            std::fs::remove_dir_all(dir).with_context(|| format!("clear {}", dir.display()))?;
        }
        std::fs::create_dir_all(dir).with_context(|| format!("create {}", dir.display()))?;
        Ok(Evidence { dir: dir.to_path_buf(), total, entries: Vec::new() })
    }

    /// The page that walks through the steps.
    pub fn index(&self) -> PathBuf {
        self.dir.join("index.html")
    }

    /// Records step `n` (from 1): `screen` is the screen it found (width, height and RGB), or none
    /// when there was none to take, `marks` what it checked, `outcome` what it did or why it failed.
    #[allow(clippy::too_many_arguments)]
    pub fn record(
        &mut self,
        n: usize,
        wait: &str,
        screen: Option<(usize, usize, &[u8])>,
        marks: &[Mark],
        checks: Vec<Check>,
        outcome: &str,
        passed: bool,
    ) -> Result<()> {
        let image = match screen {
            Some((width, height, rgb)) => {
                let image = format!("{n:02}.png");
                let mut marked = rgb.to_vec();
                for mark in marks {
                    draw(&mut marked, width, height, mark);
                }
                std::fs::write(self.dir.join(&image), png(width, height, &marked))?;
                Some(image)
            }
            None => None,
        };
        self.entries.push(Entry {
            title: format!("screen {n}/{}", self.total),
            wait: wait.to_string(),
            outcome: outcome.to_string(),
            passed,
            checks,
            image,
        });
        std::fs::write(self.index(), self.page())?;
        Ok(())
    }

    fn page(&self) -> String {
        let mut page = String::from(
            "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<title>Screen steps</title>\n<style>\
             body{font:14px system-ui,sans-serif;margin:24px;background:#0b1020;color:#eef1f8}\
             section{margin:0 0 32px}h2{font-size:16px;margin:0 0 4px}code{color:#a4acc0}\
             .ok{color:#2fbf5b}.fail{color:#ff5a52}table{border-collapse:collapse;margin:8px 0}\
             td,th{padding:2px 10px;text-align:left;border-bottom:1px solid #222a3d}\
             img{max-width:100%;border:1px solid #222a3d}</style>\n</head>\n<body>\n",
        );
        for entry in &self.entries {
            let class = if entry.passed { "ok" } else { "fail" };
            let _ = write!(
                page,
                "<section>\n<h2>{} <span class=\"{class}\">{}</span></h2>\n<p>on <code>{}</code>: {}</p>\n",
                escape(&entry.title),
                if entry.passed { "passed" } else { "failed" },
                escape(&entry.wait),
                escape(&entry.outcome)
            );
            if !entry.checks.is_empty() {
                page.push_str("<table>\n<tr><th>check</th><th>expected</th><th>found</th><th></th></tr>\n");
                for check in &entry.checks {
                    let (class, word) = if check.held { ("ok", "held") } else { ("fail", "wrong") };
                    let _ = writeln!(
                        page,
                        "<tr><td>{}</td><td><code>{}</code></td><td><code>{}</code></td><td class=\"{class}\">{word}</td></tr>",
                        escape(&check.what),
                        escape(&check.expected),
                        escape(&check.found)
                    );
                }
                page.push_str("</table>\n");
            }
            match &entry.image {
                Some(image) => {
                    let _ = writeln!(page, "<img src=\"{image}\" alt=\"{}\">", escape(&entry.title));
                }
                None => page.push_str("<p>No screenshot could be taken.</p>\n"),
            }
            page.push_str("</section>\n");
        }
        page.push_str("</body>\n</html>\n");
        page
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Paints `mark` on an RGB picture: a ring around a pixel, a frame around a region, in its colour
/// with a dark line each side so it shows on any background.
pub fn draw(rgb: &mut [u8], width: usize, height: usize, mark: &Mark) {
    let mut put = |x: i64, y: i64, colour: [u8; 3]| {
        if x >= 0 && y >= 0 && (x as usize) < width && (y as usize) < height {
            let i = (y as usize * width + x as usize) * 3;
            rgb[i..i + 3].copy_from_slice(&colour);
        }
    };
    match *mark {
        Mark::Pixel { x, y, held } => {
            let colour = if held { HELD } else { FAILED };
            let (cx, cy) = (x as i64, y as i64);
            // A ring from 5 to 9 px around the pixel: the pixel itself stays as it was read.
            for dy in -9i64..=9 {
                for dx in -9i64..=9 {
                    let d = ((dx * dx + dy * dy) as f64).sqrt();
                    if (6.5..8.5).contains(&d) {
                        put(cx + dx, cy + dy, colour);
                    } else if (5.5..6.5).contains(&d) || (8.5..9.5).contains(&d) {
                        put(cx + dx, cy + dy, OUTLINE);
                    }
                }
            }
        }
        Mark::Region { x, y, w, h, held } => {
            let colour = if held { HELD } else { FAILED };
            let (x0, y0, x1, y1) = (x as i64, y as i64, (x + w) as i64, (y + h) as i64);
            // Outside the region, so the region itself stays as it was read: 2 px of colour, 1 of
            // dark each side.
            for (offset, colour) in [(1, OUTLINE), (2, colour), (3, colour), (4, OUTLINE)] {
                for px in x0 - offset..x1 + offset {
                    put(px, y0 - offset, colour);
                    put(px, y1 - 1 + offset, colour);
                }
                for py in y0 - offset..y1 + offset {
                    put(x0 - offset, py, colour);
                    put(x1 - 1 + offset, py, colour);
                }
            }
        }
    }
}

/// An RGB picture as PNG: 8-bit truecolour, each row unfiltered, deflated.
pub fn png(width: usize, height: usize, rgb: &[u8]) -> Vec<u8> {
    let mut raw = Vec::with_capacity((width * 3 + 1) * height);
    for row in rgb.chunks(width * 3).take(height) {
        raw.push(0);
        raw.extend_from_slice(row);
    }
    let mut header = Vec::with_capacity(13);
    header.extend_from_slice(&(width as u32).to_be_bytes());
    header.extend_from_slice(&(height as u32).to_be_bytes());
    // 8 bits a channel, truecolour, deflate, no filter method but the standard, no interlace.
    header.extend_from_slice(&[8, 2, 0, 0, 0]);
    let mut out = vec![0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n'];
    chunk(&mut out, b"IHDR", &header);
    chunk(&mut out, b"IDAT", &miniz_oxide::deflate::compress_to_vec_zlib(&raw, 6));
    chunk(&mut out, b"IEND", &[]);
    out
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let mut crc = Crc::new();
    crc.update(kind);
    crc.update(data);
    out.extend_from_slice(&crc.finish().to_be_bytes());
}

/// CRC-32 as PNG uses it (ISO 3309, the polynomial 0xedb88320 reflected).
struct Crc(u32);

impl Crc {
    fn new() -> Self {
        Crc(0xffff_ffff)
    }

    fn update(&mut self, data: &[u8]) {
        for &byte in data {
            self.0 ^= u32::from(byte);
            for _ in 0..8 {
                self.0 = if self.0 & 1 == 1 { (self.0 >> 1) ^ 0xedb8_8320 } else { self.0 >> 1 };
            }
        }
    }

    fn finish(self) -> u32 {
        !self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reads a PNG this module wrote back: its chunks, each checked against its CRC, and the
    /// pixels of its one IDAT.
    fn read_png(data: &[u8]) -> (usize, usize, Vec<u8>) {
        assert_eq!(&data[..8], b"\x89PNG\r\n\x1a\n", "the signature");
        let mut at = 8;
        let (mut width, mut height, mut idat) = (0, 0, Vec::new());
        loop {
            let len = u32::from_be_bytes(data[at..at + 4].try_into().unwrap()) as usize;
            let kind = &data[at + 4..at + 8];
            let body = &data[at + 8..at + 8 + len];
            let crc = u32::from_be_bytes(data[at + 8 + len..at + 12 + len].try_into().unwrap());
            let mut check = Crc::new();
            check.update(kind);
            check.update(body);
            assert_eq!(check.finish(), crc, "the CRC of {}", String::from_utf8_lossy(kind));
            match kind {
                b"IHDR" => {
                    width = u32::from_be_bytes(body[0..4].try_into().unwrap()) as usize;
                    height = u32::from_be_bytes(body[4..8].try_into().unwrap()) as usize;
                    assert_eq!(&body[8..], &[8, 2, 0, 0, 0]);
                }
                b"IDAT" => idat.extend_from_slice(body),
                b"IEND" => break,
                other => panic!("an unexpected chunk {other:?}"),
            }
            at += 12 + len;
        }
        let raw = miniz_oxide::inflate::decompress_to_vec_zlib(&idat).expect("the data inflates");
        let rgb = raw.chunks(width * 3 + 1).flat_map(|row| {
            assert_eq!(row[0], 0, "every row unfiltered");
            row[1..].to_vec()
        });
        (width, height, rgb.collect())
    }

    #[test]
    fn the_crc_is_png_s() {
        // The CRC of the IEND chunk, the same in every PNG.
        let mut crc = Crc::new();
        crc.update(b"IEND");
        assert_eq!(crc.finish(), 0xae42_6082);
    }

    #[test]
    fn a_written_png_reads_back_pixel_for_pixel() {
        let rgb: Vec<u8> = (0..4 * 3 * 3).map(|i| (i * 7) as u8).collect();
        let (w, h, back) = read_png(&png(4, 3, &rgb));
        assert_eq!((w, h), (4, 3));
        assert_eq!(back, rgb);
    }

    #[test]
    fn a_pixel_is_ringed_and_left_as_it_was() {
        let (w, h) = (40, 40);
        let mut rgb = vec![0x80; w * h * 3];
        draw(&mut rgb, w, h, &Mark::Pixel { x: 20, y: 20, held: true });
        let at = |x: usize, y: usize| [rgb[(y * w + x) * 3], rgb[(y * w + x) * 3 + 1], rgb[(y * w + x) * 3 + 2]];
        assert_eq!(at(20, 20), [0x80; 3], "the pixel read is untouched");
        assert_eq!(at(27, 20), HELD, "the ring, 7 px out");
        assert_eq!(at(20, 13), HELD);
        assert_eq!(at(26, 20), OUTLINE, "the dark line inside the ring");
        assert_eq!(at(29, 20), OUTLINE, "and outside it");
        let mut failed = vec![0x80; w * h * 3];
        draw(&mut failed, w, h, &Mark::Pixel { x: 20, y: 20, held: false });
        assert_eq!(&failed[(20 * w + 27) * 3..(20 * w + 27) * 3 + 3], &FAILED);
    }

    #[test]
    fn a_region_is_framed_outside_itself() {
        let (w, h) = (40, 40);
        let mut rgb = vec![0x80; w * h * 3];
        draw(&mut rgb, w, h, &Mark::Region { x: 10, y: 10, w: 8, h: 6, held: false });
        let at = |x: usize, y: usize| [rgb[(y * w + x) * 3], rgb[(y * w + x) * 3 + 1], rgb[(y * w + x) * 3 + 2]];
        for (x, y) in [(10, 10), (17, 15), (13, 12)] {
            assert_eq!(at(x, y), [0x80; 3], "the region's own pixel {x},{y}");
        }
        assert_eq!(at(8, 12), FAILED, "2 px out of its left side");
        assert_eq!(at(19, 12), FAILED, "2 px out of its right side");
        assert_eq!(at(13, 8), FAILED, "2 px above it");
        assert_eq!(at(9, 12), OUTLINE);
    }

    #[test]
    fn marks_at_the_screen_s_edge_stay_inside_it() {
        let (w, h) = (20, 20);
        let mut rgb = vec![0; w * h * 3];
        draw(&mut rgb, w, h, &Mark::Pixel { x: 0, y: 19, held: true });
        draw(&mut rgb, w, h, &Mark::Region { x: 0, y: 0, w: 20, h: 20, held: true });
        assert_eq!(rgb.len(), w * h * 3);
    }

    #[test]
    fn the_page_lists_each_step_and_escapes_what_it_quotes() {
        let dir = std::env::temp_dir().join(format!("forge-evidence-{}", std::process::id()));
        let mut evidence = Evidence::new(&dir, 3).unwrap();
        let rgb = vec![0u8; 4 * 4 * 3];
        let check = Check { what: "pixel (1,1)".into(), expected: "#ffffff".into(), found: "#000000".into(), held: false };
        evidence
            .record(1, "EQUANTICOS_TOPBAR app=\"<x>\"", Some((4, 4, &rgb)), &[Mark::Pixel { x: 1, y: 1, held: false }], vec![check], "wrong", false)
            .unwrap();
        // A step whose picture was not kept leaves its number unused: the next is still its own.
        evidence.record(3, "EQUANTICOS_DONE", Some((4, 4, &rgb)), &[], Vec::new(), "seen", true).unwrap();
        // A step with no screen to take is still on the page, with how it ended.
        evidence.record(4, "EQUANTICOS_GONE", None, &[], Vec::new(), "QMP is gone", false).unwrap();
        let page = std::fs::read_to_string(evidence.index()).unwrap();
        assert!(page.contains("screen 1/3"));
        assert!(page.contains("QMP is gone") && page.contains("No screenshot could be taken.") && !dir.join("04.png").exists());
        assert!(page.contains("screen 3/3") && dir.join("03.png").exists() && !dir.join("02.png").exists());
        assert!(page.contains("app=&quot;&lt;x&gt;&quot;"), "{page}");
        assert!(page.contains("<img src=\"01.png\""));
        assert!(page.contains("class=\"fail\">wrong"));
        assert!(dir.join("01.png").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
