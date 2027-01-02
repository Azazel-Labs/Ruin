//! SVG path data as CSS's `path()` interpolates it: its commands and their numbers, apart.

use std::fmt::Write;

mod outline;
mod polygon;

/// A length in SVG user units. The markup checker and painter accept the same absolute units and percentages.
#[doc(hidden)]
pub fn svg_length(v: &str, basis: f32) -> Option<f32> {
    let v = v.trim();
    let n = v.trim_end_matches(|c: char| c.is_ascii_alphabetic());
    let px = if let Some(p) = v.strip_suffix('%') {
        p.parse::<f32>().ok()? / 100.0 * basis
    } else if n.len() == v.len() {
        v.parse::<f32>().ok()?
    } else {
        let super::values::Length::Px(px) = super::values::dimension(n.parse().ok()?, &v[n.len()..])? else {
            return None;
        };
        px
    };
    px.is_finite().then_some(px)
}

/// SVG's `transform` attribute: `matrix`, `translate`, `scale`, `rotate`, `skewX` and `skewY`, applied left to
/// right as written (the first is outermost).
#[doc(hidden)]
pub fn svg_transform(s: &str) -> Option<[f32; 6]> {
    use super::transition::concat;
    let mut t = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    let mut rest = s.trim();
    let mut args = [0.0f32; 6];
    while !rest.is_empty() {
        let open = rest.find('(')?;
        let close = rest[open..].find(')')? + open;
        let name = rest[..open].trim();
        let mut r = Numbers::new(&rest[open + 1..close]);
        let mut n = 0;
        while !r.at_end() {
            if n == 6 {
                return None;
            }
            args[n] = r.number()?;
            n += 1;
        }
        let a = &args[..n];
        let m = match (name, a.len()) {
            ("matrix", 6) => [a[0], a[1], a[2], a[3], a[4], a[5]],
            ("translate", 1) => [1.0, 0.0, 0.0, 1.0, a[0], 0.0],
            ("translate", 2) => [1.0, 0.0, 0.0, 1.0, a[0], a[1]],
            ("scale", 1) => [a[0], 0.0, 0.0, a[0], 0.0, 0.0],
            ("scale", 2) => [a[0], 0.0, 0.0, a[1], 0.0, 0.0],
            ("rotate", 1 | 3) => {
                // Exact quarter turns keep the same subpixel edges as the unturned shape.
                let (s, c) = match a[0] % 360.0 {
                    0.0 => (0.0, 1.0),
                    90.0 | -270.0 => (1.0, 0.0),
                    180.0 | -180.0 => (0.0, -1.0),
                    270.0 | -90.0 => (-1.0, 0.0),
                    _ => a[0].to_radians().sin_cos(),
                };
                let r = [c, s, -s, c, 0.0, 0.0];
                if a.len() == 3 {
                    let (cx, cy) = (a[1], a[2]);
                    concat(
                        &concat(&[1.0, 0.0, 0.0, 1.0, cx, cy], &r),
                        &[1.0, 0.0, 0.0, 1.0, -cx, -cy],
                    )
                } else {
                    r
                }
            }
            ("skewX", 1) => [1.0, 0.0, a[0].to_radians().tan(), 1.0, 0.0, 0.0],
            ("skewY", 1) => [1.0, a[0].to_radians().tan(), 0.0, 1.0, 0.0, 0.0],
            _ => return None,
        };
        t = concat(&t, &m);
        if !t.iter().all(|v| v.is_finite()) {
            return None;
        }
        rest = rest[close + 1..].trim_start_matches(|c: char| c.is_ascii_whitespace() || c == ',');
    }
    Some(t)
}

/// Numbers in SVG's attribute syntax: separated by whitespace or commas, or by nothing where a sign or a second
/// decimal point starts the next.
pub struct Numbers<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Numbers<'a> {
    pub fn new(s: &'a str) -> Numbers<'a> {
        Numbers {
            bytes: s.as_bytes(),
            pos: 0,
        }
    }

    pub fn skip_separators(&mut self) {
        while self
            .bytes
            .get(self.pos)
            .is_some_and(|b| b.is_ascii_whitespace() || *b == b',')
        {
            self.pos += 1;
        }
    }

    /// The next byte that isn't a separator.
    pub fn peek(&mut self) -> Option<u8> {
        self.skip_separators();
        self.bytes.get(self.pos).copied()
    }

    /// Passes over the byte [`Numbers::peek`] found.
    pub fn bump(&mut self) {
        self.pos += 1;
    }

    pub fn at_end(&mut self) -> bool {
        self.skip_separators();
        self.pos >= self.bytes.len()
    }

    pub fn number(&mut self) -> Option<f32> {
        self.skip_separators();
        let b = self.bytes;
        let start = self.pos;
        let mut i = start;
        if matches!(b.get(i), Some(b'+' | b'-')) {
            i += 1;
        }
        let digits = |i: &mut usize| {
            let s = *i;
            while b.get(*i).is_some_and(u8::is_ascii_digit) {
                *i += 1;
            }
            *i > s
        };
        let int = digits(&mut i);
        let mut frac = false;
        if b.get(i) == Some(&b'.') {
            i += 1;
            frac = digits(&mut i);
        }
        if !int && !frac {
            return None;
        }
        if matches!(b.get(i), Some(b'e' | b'E')) {
            let mut j = i + 1;
            if matches!(b.get(j), Some(b'+' | b'-')) {
                j += 1;
            }
            if digits(&mut j) {
                i = j;
            }
        }
        let v = std::str::from_utf8(&b[start..i]).ok()?.parse().ok()?;
        self.pos = i;
        Some(v)
    }

    /// An arc flag: one `0` or `1`, which needn't be separated from what follows.
    pub fn flag(&mut self) -> Option<bool> {
        self.skip_separators();
        let f = match self.bytes.get(self.pos)? {
            b'0' => false,
            b'1' => true,
            _ => return None,
        };
        self.pos += 1;
        Some(f)
    }
}

/// Path data taken apart: its commands, one byte each, and their numbers in absolute coordinates, end to end.
/// Two with the same commands interpolate number by number, whichever was written in relative coordinates.
#[derive(Clone, Debug, PartialEq)]
pub struct PathNumbers {
    pub commands: Vec<u8>,
    pub numbers: Vec<f32>,
}

/// How many numbers command `c` (uppercase) takes.
pub(crate) fn takes(c: u8) -> usize {
    match c {
        b'M' | b'L' | b'T' => 2,
        b'H' | b'V' => 1,
        b'C' => 6,
        b'S' | b'Q' => 4,
        b'A' => 7,
        _ => 0,
    }
}

impl PathNumbers {
    /// `d`'s; `None` when some of it doesn't parse.
    pub fn parse(d: &str) -> Option<PathNumbers> {
        let mut r = Numbers::new(d);
        let mut out = PathNumbers {
            commands: Vec::new(),
            numbers: Vec::new(),
        };
        let mut cmd = 0u8;
        let (mut at, mut start) = ([0.0f32; 2], [0.0f32; 2]);
        while let Some(c) = r.peek() {
            if c.is_ascii_alphabetic() {
                cmd = c;
                r.bump();
                if matches!(c, b'Z' | b'z') {
                    out.commands.push(b'Z');
                    at = start;
                    continue;
                }
            } else if matches!(cmd, 0 | b'Z' | b'z') {
                return None;
            }
            let o = if cmd.is_ascii_lowercase() { at } else { [0.0; 2] };
            let c = cmd.to_ascii_uppercase();
            let n = takes(c);
            if n == 0 {
                return None;
            }
            let from = out.numbers.len();
            for k in 0..n {
                let v = match (c, k) {
                    (b'A', 3 | 4) => f32::from(u8::from(r.flag()?)),
                    (b'A', 0..=2) => r.number()?,
                    // An arc's end comes after five numbers, so its x is the odd one.
                    (b'A', k) => r.number()? + o[k - 5],
                    (b'V', _) => r.number()? + o[1],
                    (_, k) => r.number()? + o[k % 2],
                };
                out.numbers.push(v);
            }
            out.commands.push(c);
            let args = &out.numbers[from..];
            match c {
                b'H' => at[0] = args[0],
                b'V' => at[1] = args[0],
                _ => at = [args[n - 2], args[n - 1]],
            }
            if c == b'M' {
                start = at;
                // Pairs after a moveto are linetos.
                cmd = if cmd == b'm' { b'l' } else { b'L' };
            }
        }
        Some(out)
    }

    /// Path data of `commands` with `numbers`, an arc's flags set from a half up.
    pub fn text(commands: &[u8], numbers: &[f32]) -> String {
        let mut s = String::with_capacity(numbers.len() * 8);
        let mut rest = numbers.iter();
        for &c in commands {
            s.push(c as char);
            for (k, v) in rest.by_ref().take(takes(c)).enumerate() {
                let _ = match (c, k) {
                    (b'A', 3 | 4) => write!(s, " {}", u8::from(*v >= 0.5)),
                    _ => write!(s, " {v}"),
                };
            }
        }
        s
    }
}

#[cfg(test)]
mod tests;
