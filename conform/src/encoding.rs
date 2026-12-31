//! What a file of the tests says, whatever encoding it's in: a browser is sent bytes, and finds out which characters
//! they are (<https://encoding.spec.whatwg.org>, <https://drafts.csswg.org/css-syntax/#input-byte-stream>). Ruin has a
//! page and its sheets from the app, as text.
use std::path::Path;

use encoding_rs::{Encoding, UTF_8, UTF_16BE, UTF_16LE};

/// What the tests' server says a file is: `text/css; charset=koi8-r`, from the `.headers` file beside it.
#[derive(Default)]
struct Sent {
    /// Its type, in lowercase.
    kind: Option<String>,
    encoding: Option<&'static Encoding>,
}

fn sent(file: &Path) -> Sent {
    let mut name = file.as_os_str().to_owned();
    name.push(".headers");
    let said = std::fs::read_to_string(name).unwrap_or_default();
    let content = said.lines().find_map(|l| {
        let (name, value) = l.split_once(':')?;
        name.trim()
            .eq_ignore_ascii_case("content-type")
            .then(|| value.trim().to_ascii_lowercase())
    });
    let Some(content) = content else {
        return Sent::default();
    };
    let mut parts = content.split(';').map(str::trim);
    Sent {
        kind: parts.next().map(str::to_string),
        encoding: parts
            .find_map(|p| p.strip_prefix("charset="))
            .and_then(|l| Encoding::for_label(l.trim_matches('"').as_bytes())),
    }
}

/// The encoding that `label` names in a file's own first bytes, which couldn't be read as they were if it were UTF-16.
fn named(label: &[u8]) -> Option<&'static Encoding> {
    Encoding::for_label(label).map(|e| if e == UTF_16BE || e == UTF_16LE { UTF_8 } else { e })
}

/// What's between `before` and the next `"`, where `before` is.
fn quoted<'a>(bytes: &'a [u8], before: &[u8]) -> Option<&'a [u8]> {
    let at = bytes
        .windows(before.len())
        .position(|w| w.eq_ignore_ascii_case(before))?
        + before.len();
    let len = bytes[at..].iter().position(|&b| b == b'"')?;
    Some(&bytes[at..at + len])
}

/// The text of the page `file`, and the encoding it's in. A byte order mark says so first of all, then the server, then
/// the page.
pub(crate) fn page(file: &Path) -> std::io::Result<(String, &'static Encoding)> {
    let bytes = std::fs::read(file)?;
    let start = &bytes[..bytes.len().min(1024)];
    let xml = start
        .starts_with(b"<?xml")
        .then(|| quoted(start, b"encoding=\""))
        .flatten();
    let said = xml
        .or_else(|| quoted(start, b"charset=\""))
        .or_else(|| quoted(start, b"charset="));
    let encoding = sent(file).encoding.or_else(|| named(said?)).unwrap_or(UTF_8);
    let (text, encoding, _) = encoding.decode(&bytes);
    Ok((text.into_owned(), encoding))
}

/// The text of the style sheet `file`, or why it isn't one. A byte order mark says its encoding first of all, then the
/// server, then its own `@charset`, and then `otherwise`: what names the sheet, or the page's own.
pub(crate) fn sheet(file: &Path, otherwise: &'static Encoding) -> Result<String, String> {
    let bytes = std::fs::read(file).map_err(|e| e.to_string())?;
    let sent = sent(file);
    let plain = file
        .extension()
        .is_some_and(|e| e == "txt")
        .then(|| "text/plain".to_string());
    if let Some(kind) = sent.kind.or(plain).filter(|k| k != "text/css") {
        return Err(format!("it's {kind}, and not text/css"));
    }
    let own = || {
        let label = bytes.strip_prefix(b"@charset \"")?;
        let end = label.iter().take(1024).position(|&b| b == b'"')?;
        label[end..].starts_with(b"\";").then(|| named(&label[..end])).flatten()
    };
    let encoding = sent.encoding.or_else(own).unwrap_or(otherwise);
    Ok(encoding.decode(&bytes).0.into_owned())
}

/// The encoding that the page `html` says the sheet it links to as `href` is in, or else the page's own.
pub(crate) fn of_link(html: &str, href: &str, page: &'static Encoding) -> &'static Encoding {
    let of = |tag: &str| {
        let tag = &tag[..tag.find('>')?];
        let named = tag
            .contains(&format!("href=\"{href}\""))
            .then(|| quoted(tag.as_bytes(), b"charset=\""));
        Encoding::for_label(named??)
    };
    html.split("<link ").skip(1).find_map(of).unwrap_or(page)
}

#[cfg(test)]
mod tests {
    use encoding_rs::WINDOWS_1252;

    use super::*;

    /// A sheet of `bytes`, which the server says is `sent`, in a page of windows-1252.
    fn sheet_of(name: &str, bytes: &[u8], says: &str) -> Result<String, String> {
        let dir = std::env::temp_dir().join(format!("ruin-conform-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join(name);
        std::fs::write(&file, bytes).unwrap();
        let headers = dir.join(format!("{name}.headers"));
        std::fs::write(&headers, says).unwrap();
        let text = sheet(&file, WINDOWS_1252);
        std::fs::remove_file(file).unwrap();
        std::fs::remove_file(headers).unwrap();
        text
    }

    #[test]
    fn a_sheet_is_in_the_encoding_said_first() {
        let of = |name, bytes: &[u8], says| sheet_of(name, bytes, says).unwrap();
        // The page's, for one that nothing is said of.
        assert_eq!(of("page.css", b".\xe9{}", ""), ".é{}");
        assert_eq!(
            of("own.css", b"@charset \"koi8-r\";.\xc1{}", ""),
            "@charset \"koi8-r\";.а{}"
        );
        assert_eq!(
            of(
                "server.css",
                b"@charset \"koi8-r\";.\xe9{}",
                "Content-Type: text/css; charset=iso-8859-1"
            ),
            "@charset \"koi8-r\";.é{}"
        );
        let marked = b"\xef\xbb\xbf@charset \"koi8-r\";.\xc3\xa9{}";
        assert_eq!(
            of("mark.css", marked, "Content-Type: text/css; charset=koi8-r"),
            "@charset \"koi8-r\";.é{}"
        );
        // It was read as one byte to a letter, so it isn't what it says.
        assert_eq!(
            of("wide.css", b"@charset \"utf-16be\";.\xc3\xa9{}", ""),
            "@charset \"utf-16be\";.é{}"
        );
    }

    #[test]
    fn what_is_not_css_is_no_sheet() {
        assert!(sheet_of("plain.css", b"p {}", "Content-Type: text/plain").is_err());
        assert!(sheet_of("plain.txt", b"p {}", "").is_err());
    }

    #[test]
    fn a_link_says_what_its_sheet_is_in() {
        let html = r#"<link rel="stylesheet" href="a.css"><link charset="koi8-r" rel="stylesheet" href="b.css">"#;
        assert_eq!(of_link(html, "a.css", UTF_8), UTF_8);
        assert_eq!(of_link(html, "b.css", UTF_8), encoding_rs::KOI8_R);
    }
}
