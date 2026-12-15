//! Vector paths: the subset of SVG path data the eQuantic symbol uses, filled by coverage.
//!
//! Absolute `M`, `L`, `C` and `Z` are read; anything else is refused, so a drawing that needs more
//! fails a test instead of being drawn wrong. Curves are flattened into lines, and a path is filled
//! with the nonzero rule, each pixel's coverage taken from 4 × 4 samples.

use crate::picture::{Colour, Picture};

/// Straight pieces a cubic curve is flattened into.
const CURVE_STEPS: usize = 24;
/// Samples a pixel along each axis.
const SAMPLES: usize = 4;

/// A path's outline, as closed polylines.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Path {
    pub contours: Vec<Vec<(f32, f32)>>,
}

/// Reads SVG path data: absolute `M`, `L`, `C` and `Z` only.
pub fn parse(data: &str) -> Result<Path, String> {
    let mut path = Path::default();
    let mut tokens = Tokens { rest: data };
    let mut current: Vec<(f32, f32)> = Vec::new();
    let mut at = (0.0f32, 0.0f32);
    let mut command = None;
    loop {
        match tokens.next()? {
            None => break,
            Some(Token::Command(c)) => {
                command = Some(c);
                if c == 'Z' {
                    if current.len() > 1 {
                        path.contours.push(std::mem::take(&mut current));
                    }
                    current.clear();
                    command = None;
                }
            }
            Some(Token::Number(first)) => {
                // A number after a command's last argument repeats the command (after M, as L).
                let Some(c) = command else { return Err(format!("a number ({first}) without a command")) };
                match c {
                    'M' => {
                        if current.len() > 1 {
                            path.contours.push(std::mem::take(&mut current));
                        }
                        current.clear();
                        at = (first, tokens.number()?);
                        current.push(at);
                        command = Some('L');
                    }
                    'L' => {
                        at = (first, tokens.number()?);
                        current.push(at);
                    }
                    'C' => {
                        let c1 = (first, tokens.number()?);
                        let c2 = (tokens.number()?, tokens.number()?);
                        let end = (tokens.number()?, tokens.number()?);
                        for i in 1..=CURVE_STEPS {
                            current.push(cubic(at, c1, c2, end, i as f32 / CURVE_STEPS as f32));
                        }
                        at = end;
                    }
                    other => return Err(format!("path command {other} is not read")),
                }
            }
        }
    }
    if current.len() > 1 {
        path.contours.push(current);
    }
    Ok(path)
}

fn cubic(p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), p3: (f32, f32), t: f32) -> (f32, f32) {
    let u = 1.0 - t;
    let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
    (a * p0.0 + b * p1.0 + c * p2.0 + d * p3.0, a * p0.1 + b * p1.1 + c * p2.1 + d * p3.1)
}

enum Token {
    Command(char),
    Number(f32),
}

struct Tokens<'a> {
    rest: &'a str,
}

impl Tokens<'_> {
    fn next(&mut self) -> Result<Option<Token>, String> {
        self.rest = self.rest.trim_start_matches(|c: char| c.is_whitespace() || c == ',');
        let Some(c) = self.rest.chars().next() else { return Ok(None) };
        if c.is_ascii_alphabetic() {
            self.rest = &self.rest[1..];
            return match c {
                'M' | 'L' | 'C' | 'Z' => Ok(Some(Token::Command(c))),
                'z' => Ok(Some(Token::Command('Z'))),
                other => Err(format!("path command {other} is not read")),
            };
        }
        // A number: a sign, digits with at most one point, and an exponent. A second point starts
        // the next number, as SVG allows ("0.5.5" is 0.5 and .5).
        let bytes = self.rest.as_bytes();
        let mut end = 0;
        if matches!(bytes.first(), Some(b'-' | b'+')) {
            end += 1;
        }
        let mut point = false;
        while end < bytes.len() {
            match bytes[end] {
                b'0'..=b'9' => end += 1,
                b'.' if !point => {
                    point = true;
                    end += 1;
                }
                b'e' | b'E' if end + 1 < bytes.len() => {
                    end += 1;
                    if matches!(bytes[end], b'-' | b'+') {
                        end += 1;
                    }
                    while end < bytes.len() && bytes[end].is_ascii_digit() {
                        end += 1;
                    }
                    break;
                }
                _ => break,
            }
        }
        let text = &self.rest[..end];
        self.rest = &self.rest[end..];
        text.parse::<f32>().map(|n| Some(Token::Number(n))).map_err(|_| format!("not a number: {text:?}"))
    }

    fn number(&mut self) -> Result<f32, String> {
        match self.next()? {
            Some(Token::Number(n)) => Ok(n),
            _ => Err("a command is missing its numbers".into()),
        }
    }
}

/// Fills `path`, scaled by `scale` and moved by `offset` (in the picture's pixels), with `colour`,
/// by the nonzero rule.
pub fn fill(picture: &mut Picture, path: &Path, scale: f32, offset: (f32, f32), colour: Colour) {
    let edges: Vec<((f32, f32), (f32, f32))> = path
        .contours
        .iter()
        .flat_map(|contour| {
            let points: Vec<(f32, f32)> =
                contour.iter().map(|&(x, y)| (x * scale + offset.0, y * scale + offset.1)).collect();
            let n = points.len();
            (0..n).map(move |i| (points[i], points[(i + 1) % n]))
        })
        .filter(|(a, b)| a.1 != b.1)
        .collect();
    let (w, h) = (picture.width as usize, picture.height as usize);
    let mut row = vec![0u32; w];
    for y in 0..h {
        row.iter_mut().for_each(|c| *c = 0);
        for sy in 0..SAMPLES {
            let sample_y = y as f32 + (sy as f32 + 0.5) / SAMPLES as f32;
            // Where the edges cross this sample row, and which way each goes.
            let mut crossings: Vec<(f32, i32)> = edges
                .iter()
                .filter_map(|&((x0, y0), (x1, y1))| {
                    let (lo, hi) = if y0 < y1 { (y0, y1) } else { (y1, y0) };
                    if sample_y < lo || sample_y >= hi {
                        return None;
                    }
                    let t = (sample_y - y0) / (y1 - y0);
                    Some((x0 + t * (x1 - x0), if y1 > y0 { 1 } else { -1 }))
                })
                .collect();
            crossings.sort_by(|a, b| a.0.total_cmp(&b.0));
            // Spans where the winding number is not zero: inside.
            let mut winding = 0;
            for pair in crossings.windows(2) {
                winding += pair[0].1;
                if winding == 0 {
                    continue;
                }
                let (from, to) = (pair[0].0, pair[1].0);
                for (x, count) in row.iter_mut().enumerate() {
                    for sx in 0..SAMPLES {
                        let sample_x = x as f32 + (sx as f32 + 0.5) / SAMPLES as f32;
                        if sample_x >= from && sample_x < to {
                            *count += 1;
                        }
                    }
                }
            }
        }
        let total = (SAMPLES * SAMPLES) as f32;
        for (x, &count) in row.iter().enumerate() {
            if count > 0 {
                let coverage = count as f32 / total;
                picture.paint_pixel(x as i32, y as i32, colour, coverage);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_square_is_read_and_filled() {
        let path = parse("M1 1L3 1L3 3L1 3Z").unwrap();
        assert_eq!(path.contours, vec![vec![(1.0, 1.0), (3.0, 1.0), (3.0, 3.0), (1.0, 3.0)]]);
        let mut picture = Picture::new(4, 4);
        fill(&mut picture, &path, 1.0, (0.0, 0.0), Colour::rgb(255, 255, 255));
        assert_eq!(picture.pixel(1, 1), [255; 4]);
        assert_eq!(picture.pixel(2, 2), [255; 4]);
        assert_eq!(picture.pixel(0, 0), [0; 4]);
        assert_eq!(picture.pixel(3, 3), [0; 4]);
    }

    #[test]
    fn a_hole_wound_the_other_way_stays_empty() {
        // An outer square clockwise and an inner one anticlockwise: the inside is a hole.
        let path = parse("M0 0L8 0L8 8L0 8Z M2 2L2 6L6 6L6 2Z").unwrap();
        let mut picture = Picture::new(8, 8);
        fill(&mut picture, &path, 1.0, (0.0, 0.0), Colour::rgb(255, 255, 255));
        assert_eq!(picture.pixel(1, 1)[3], 255);
        assert_eq!(picture.pixel(4, 4)[3], 0);
    }

    #[test]
    fn an_edge_through_a_pixel_shares_it() {
        let path = parse("M0 0L2.5 0L2.5 2L0 2Z").unwrap();
        let mut picture = Picture::new(4, 2);
        fill(&mut picture, &path, 1.0, (0.0, 0.0), Colour::rgb(255, 255, 255));
        assert_eq!(picture.pixel(2, 0)[3], 128, "half the pixel's samples are inside");
    }

    #[test]
    fn a_curve_is_flattened_through_its_end_points() {
        let path = parse("M0 0C0 10 10 10 10 0Z").unwrap();
        let contour = &path.contours[0];
        assert_eq!(contour.first(), Some(&(0.0, 0.0)));
        assert_eq!(contour.last(), Some(&(10.0, 0.0)));
        assert!(contour.iter().any(|&(_, y)| y > 7.0), "the curve bulges down");
    }

    #[test]
    fn numbers_run_together_as_svg_writes_them() {
        let path = parse("M512 856.288C501.533 856.288 490.972 855.654 480.611 854.403L-1.5.5Z").unwrap();
        assert_eq!(path.contours[0].last(), Some(&(-1.5, 0.5)));
    }

    #[test]
    fn a_command_it_does_not_read_is_refused() {
        assert!(parse("M0 0 l1 1").is_err());
        assert!(parse("M0 0 Q1 1 2 2").is_err());
        assert!(parse("M0 0 A1 1 0 0 1 2 2").is_err());
    }
}
