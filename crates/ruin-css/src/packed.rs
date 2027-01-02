//! Text that's part of a program, packed to a third of its size or less: shaders and style sheets that most programs
//! unpack once, or never.
//!
//! The packing is LZ4's block format, which takes a page of code and a thousandth of a second to unpack a shader with.
//! `ruin-macros` packs a file as the program that has it is compiled.

/// A text of the program's own.
#[derive(Clone, Copy)]
pub struct Packed {
    /// The text's length.
    len: usize,
    bytes: &'static [u8],
}

impl Packed {
    /// A text that isn't packed, for a build without `ruin-macros`.
    pub const fn plain(text: &'static str) -> Packed {
        Packed {
            len: text.len(),
            bytes: text.as_bytes(),
        }
    }

    /// What [`pack`] made of a text of `len` bytes: fewer than those, or it's the text itself.
    pub const fn new(len: usize, bytes: &'static [u8]) -> Packed {
        Packed { len, bytes }
    }

    pub fn text(&self) -> String {
        joined(&[*self])
    }

    fn unpack(&self, out: &mut Vec<u8>) {
        if self.bytes.len() == self.len {
            return out.extend_from_slice(self.bytes);
        }
        let mut bytes = self.bytes;
        while let Some(token) = bytes.split_off_first() {
            let literals = length(&mut bytes, token >> 4);
            out.extend_from_slice(bytes.split_off(..literals).unwrap_or_default());
            let Some(&[low, high]) = bytes.split_off(..2) else {
                return;
            };
            let from = out.len() - usize::from(u16::from_le_bytes([low, high]));
            let count = length(&mut bytes, token & 15) + SHORTEST;
            // What repeats may run into itself: `ababab` is `ab` and four more from two back.
            for at in from..from + count {
                out.push(out[at]);
            }
        }
    }
}

/// `texts` in a row.
pub fn joined(texts: &[Packed]) -> String {
    let mut out = Vec::with_capacity(texts.iter().map(|t| t.len).sum());
    for text in texts {
        text.unpack(&mut out);
    }
    String::from_utf8(out).expect("packed from text")
}

/// The fewest bytes that are worth naming where they were before.
const SHORTEST: usize = 4;
/// How far back a repeat may be.
const FARTHEST: usize = u16::MAX as usize;
/// How many of the places that start the same are looked at for the longest repeat.
const LOOKS: usize = 64;

/// A length whose first four bits are `first`: past 15, each byte adds to it, and one below 255 is the last.
fn length(bytes: &mut &[u8], first: u8) -> usize {
    let mut length = usize::from(first);
    if first == 15 {
        while let Some(more) = bytes.split_off_first() {
            length += usize::from(*more);
            if *more < 255 {
                break;
            }
        }
    }
    length
}

/// The bytes for [`Packed::new`]: `text` itself where packing gains nothing.
pub fn pack(text: &str) -> Vec<u8> {
    let text = text.as_bytes();
    // Where each four bytes are, up to the place that's being looked at.
    let mut starts = std::collections::HashMap::<&[u8], Vec<usize>>::new();
    let mut noted = 0;
    let mut longest = |at: usize| -> (usize, usize) {
        while noted < at {
            starts
                .entry(&text[noted..text.len().min(noted + SHORTEST)])
                .or_default()
                .push(noted);
            noted += 1;
        }
        let places = text.get(at..at + SHORTEST).and_then(|start| starts.get(start));
        let mut found = (0, 0);
        for &place in places.into_iter().flat_map(|p| p.iter().rev().take(LOOKS)) {
            if at - place > FARTHEST || at + found.0 >= text.len() {
                break;
            }
            // One that's longer has the byte after the longest too.
            if text[at + found.0] == text[place + found.0] {
                let count = text[at..]
                    .iter()
                    .zip(&text[place..])
                    .take_while(|(a, b)| a == b)
                    .count();
                if count > found.0 {
                    found = (count, at - place);
                }
            }
        }
        found
    };
    let mut out = Vec::new();
    let mut put = |literals: &[u8], repeat: Option<(usize, usize)>| {
        let count = repeat.map_or(0, |(count, _)| count - SHORTEST);
        let nibble = |n: usize| n.min(15) as u8;
        let long = |out: &mut Vec<u8>, n: usize| {
            if let Some(more) = n.checked_sub(15) {
                out.extend(std::iter::repeat_n(255, more / 255));
                out.push((more % 255) as u8);
            }
        };
        out.push(nibble(literals.len()) << 4 | nibble(count));
        long(&mut out, literals.len());
        out.extend_from_slice(literals);
        if let Some((_, back)) = repeat {
            out.extend_from_slice(&(back as u16).to_le_bytes());
            long(&mut out, count);
        }
    };
    let (mut at, mut kept) = (0, 0);
    let mut found = longest(0);
    while at < text.len() {
        let (count, _) = found;
        // A longer repeat may start a byte later.
        let next = longest(at + 1);
        if count < SHORTEST || next.0 > count {
            (at, found) = (at + 1, next);
            continue;
        }
        put(&text[kept..at], Some(found));
        at += count;
        kept = at;
        found = longest(at);
    }
    put(&text[kept..], None);
    match out.len() < text.len() {
        true => out,
        false => text.to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn packed(text: &str) -> Packed {
        Packed::new(text.len(), pack(text).leak())
    }

    #[test]
    fn a_text_is_the_same_once_unpacked() {
        let mut random = 7_u32;
        let mut next = || {
            random = random.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            random >> 8
        };
        let mut noise = |letters: u32, len: usize| -> String {
            (0..len)
                .map(|_| char::from_u32(97 + next() % letters).unwrap())
                .collect()
        };
        let texts = [
            String::new(),
            "a".to_owned(),
            "abcabcabcabcabcabcabcabcabcabc".to_owned(),
            "\u{e9}t\u{e9} ".repeat(500),
            "x".repeat(100_000),
            noise(26, 5_000),
            noise(2, 5_000),
            // A repeat from farther back than can be said.
            format!("{0}{1}{0}", noise(26, 300), noise(26, 70_000)),
            include_str!("packed.rs").to_owned(),
        ];
        for text in &texts {
            assert!(
                packed(text).text() == *text,
                "{} bytes from {:?}",
                text.len(),
                text.get(..20)
            );
        }
        let all: Vec<Packed> = texts.iter().map(|t| packed(t)).collect();
        assert!(joined(&all) == texts.concat(), "in a row");
        assert_eq!(Packed::plain("as it is").text(), "as it is");
    }

    #[test]
    fn code_packs_to_half() {
        let text = include_str!("packed.rs");
        assert!(
            pack(text).len() < text.len() / 2 + 200,
            "{} of {}",
            pack(text).len(),
            text.len()
        );
    }
}
