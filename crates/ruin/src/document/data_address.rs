//! Files written into the page itself, as `data:` addresses: `url("data:image/svg+xml,%3Csvg ...")`. The document reads them
//! where it would ask its host for a file.

use std::borrow::Cow;

/// The bytes that a `data:` address holds (`data:image/png;base64,iVBOR...`, `data:text/css,p%7Bcolor:red%7D`), or why
/// they can't be read; `None` for an address of any other kind.
///
/// [`Document::load_images_with`](super::Document::load_images_with) and its like read these themselves. It's for a host
/// that goes by [`Document::wanted_images`](super::Document::wanted_images) and its like, which name them too.
///
/// ```
/// use ruin::document::data_address;
///
/// assert_eq!(data_address("data:text/plain,a%20b"), Some(Ok(b"a b".to_vec())));
/// assert_eq!(data_address("logo.png"), None);
/// ```
pub fn data_address(address: &str) -> Option<Result<Vec<u8>, String>> {
    let rest = after_scheme(address)?;
    // As in any address, line breaks and tabs aren't part of it, and a `#` ends it.
    let rest = rest.split_once('#').map_or(rest, |(rest, _)| rest);
    let rest: Cow<'_, str> = match rest.contains(['\t', '\n', '\r']) {
        true => rest.replace(['\t', '\n', '\r'], "").into(),
        false => rest.into(),
    };
    let Some((kind, payload)) = rest.split_once(',') else {
        return Some(Err("a `data:` address has a `,` before its data".into()));
    };
    let payload = percent_decoded(payload);
    Some(match is_base64(kind) {
        true => base64(&payload),
        false => Ok(payload),
    })
}

/// What's after the `data:` of an address that starts with one.
fn after_scheme(address: &str) -> Option<&str> {
    let address = address.trim_matches(|c: char| c <= ' ');
    let scheme = address.get(..5)?;
    scheme.eq_ignore_ascii_case("data:").then(|| &address[5..])
}

/// Whether `address` is a `data:` one, whatever it holds.
pub(crate) fn is(address: &str) -> bool {
    after_scheme(address).is_some()
}

/// Whether `address` is a `data:` one with its file in it as text, which braces may be part of. In base64 they can't be.
#[cfg(feature = "bind")]
pub(crate) fn is_text(address: &str) -> bool {
    after_scheme(address).is_some_and(|rest| rest.split_once(',').is_some_and(|(kind, _)| !is_base64(kind)))
}

/// `address` as a message names it: a `data:` address by its start.
pub(crate) fn short(address: &str) -> Cow<'_, str> {
    const SHOWN: usize = 40;
    match after_scheme(address).and_then(|_| address.char_indices().nth(SHOWN)) {
        Some((end, _)) => format!("{}…", &address[..end]).into(),
        None => address.into(),
    }
}

/// Help for an SVG picture that's cut off, when it's in a `data:` address: the mistake people make in one.
pub(crate) fn help(address: &str) -> Option<&'static str> {
    let rest = after_scheme(address)?;
    let kind = rest.split_once(',').map_or(rest, |(kind, _)| kind);
    (kind.to_ascii_lowercase().contains("svg") && !is_base64(kind))
        .then_some("a `#` ends an address: write each in the SVG, as in a color, as `%23`")
}

fn is_base64(kind: &str) -> bool {
    let end = kind.len().saturating_sub(6);
    kind.get(end..).is_some_and(|k| k.eq_ignore_ascii_case("base64"))
        && kind[..end].trim_end_matches(' ').ends_with(';')
}

/// Base64 as the web decodes it: white space is skipped, and the padding may be left out.
fn base64(text: &[u8]) -> Result<Vec<u8>, String> {
    let mut text: Vec<u8> = text.iter().copied().filter(|c| !c.is_ascii_whitespace()).collect();
    if text.len().is_multiple_of(4) {
        let padding = text.iter().rev().take(2).take_while(|&&c| c == b'=').count();
        text.truncate(text.len() - padding);
    }
    if text.len() % 4 == 1 {
        return Err("its base64 is cut short".into());
    }
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let (mut bits, mut n) = (0u32, 0);
    for c in text {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return Err(format!("`{}` isn't base64", c.escape_ascii())),
        };
        bits = bits << 6 | u32::from(v);
        n += 6;
        if n >= 8 {
            n -= 8;
            out.push((bits >> n) as u8);
        }
    }
    Ok(out)
}

/// The bytes of `text` with its `%XX` escapes decoded; a `%` not followed by two hex digits is kept.
pub(crate) fn percent_decoded(text: &str) -> Vec<u8> {
    let b = text.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = |c: u8| (c as char).to_digit(16);
        if b[i] == b'%'
            && let (Some(h), Some(l)) = (b.get(i + 1).and_then(|&c| hex(c)), b.get(i + 2).and_then(|&c| hex(c)))
        {
            out.push((h * 16 + l) as u8);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests;
