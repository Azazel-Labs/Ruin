//! CSS input preprocessing and escape decoding, without allocating for ordinary names.
use std::borrow::Cow;

pub(super) fn whitespace(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r' | b'\x0c')
}

pub(super) fn valid(b: &[u8], at: usize) -> bool {
    b.get(at) == Some(&b'\\') && !matches!(b.get(at + 1), Some(b'\n' | b'\r' | b'\x0c'))
}

/// The original byte after an escape, including its optional hex terminator.
pub(super) fn end(b: &[u8], at: usize) -> usize {
    let mut i = at + 1;
    if i == b.len() {
        return i;
    }
    if b[i].is_ascii_hexdigit() {
        for _ in 0..6 {
            if !b.get(i).is_some_and(u8::is_ascii_hexdigit) {
                break;
            }
            i += 1;
        }
        if b.get(i).is_some_and(|&b| whitespace(b)) {
            let cr = b[i] == b'\r';
            i += 1;
            if cr && b.get(i) == Some(&b'\n') {
                i += 1;
            }
        }
    } else {
        let cr = b[i] == b'\r';
        i += 1;
        if cr && b.get(i) == Some(&b'\n') {
            i += 1;
        }
        while b.get(i).is_some_and(|b| b & 0xc0 == 0x80) {
            i += 1;
        }
    }
    i
}

/// A name's decoded value; tokens retain original spelling so spans still address the source.
pub fn name(raw: &str) -> Cow<'_, str> {
    if !raw.bytes().any(|b| matches!(b, b'\\' | 0 | b'\r' | b'\x0c')) {
        Cow::Borrowed(raw)
    } else {
        Cow::Owned(decode(raw, false))
    }
}

/// CSS keyword comparison, including escaped spelling and ASCII case folding. `keyword` is ASCII without
/// whitespace, escapes or NUL, as keywords are.
pub fn eq(raw: &str, keyword: &str) -> bool {
    // Each of a keyword's characters takes at least a byte of the source, and an escaped one more than one: a
    // shorter name can't spell it, and one as long spells it only as it is (decoding would make it shorter, or
    // put a character in no keyword in it).
    match raw.len().cmp(&keyword.len()) {
        std::cmp::Ordering::Less => false,
        std::cmp::Ordering::Equal => raw.eq_ignore_ascii_case(keyword),
        // Up to where they differ, or the keyword ends, it's as it is: only an escape there can still spell the keyword.
        std::cmp::Ordering::Greater => {
            let same = raw.bytes().zip(keyword.bytes());
            let same = same.take_while(|(a, b)| a.eq_ignore_ascii_case(b)).count();
            raw.as_bytes()[same] == b'\\' && name(raw).eq_ignore_ascii_case(keyword)
        }
    }
}

/// Decode a CSS string token. Unlike a name, a trailing backslash at EOF contributes nothing.
pub fn string(raw: &str) -> String {
    decode(raw, true)
}

fn decode(raw: &str, string: bool) -> String {
    let b = raw.as_bytes();
    let mut out = String::with_capacity(raw.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' {
            let start = i + 1;
            i = end(b, i);
            if start == b.len() {
                if !string {
                    out.push('\u{fffd}');
                }
            } else if b[start].is_ascii_hexdigit() {
                let mut code = 0;
                for &h in b[start..].iter().take(6).take_while(|h| h.is_ascii_hexdigit()) {
                    code = code * 16
                        + u32::from(if h.is_ascii_digit() {
                            h - b'0'
                        } else {
                            h.to_ascii_lowercase() - b'a' + 10
                        });
                }
                out.push(char::from_u32(code).filter(|&c| c != '\0').unwrap_or('\u{fffd}'));
            } else if !matches!(b[start], b'\n' | b'\r' | b'\x0c') {
                out.push(raw[start..].chars().next().filter(|&c| c != '\0').unwrap_or('\u{fffd}'));
            }
        } else {
            let c = raw[i..].chars().next().expect("character boundary");
            i += c.len_utf8();
            out.push(match c {
                '\0' => '\u{fffd}',
                '\r' | '\x0c' => '\n',
                _ => c,
            });
            if c == '\r' && b.get(i) == Some(&b'\n') {
                i += 1;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests;
