//! The addresses in a style sheet: a relative one is from the sheet that writes it, not from the page.
//!
//! A sheet's own address is what the page or the sheet that names it calls it, resolved the same way. So every address
//! that comes out is as if the page had written it, and a host reads files by one kind of address alone.

use std::borrow::Cow;
use std::cell::RefCell;
use std::sync::Arc;

use super::token::{Tok, name_eq, tokenize, unescape};

thread_local! {
    /// The address of the sheet being read.
    static SHEET: RefCell<Option<Arc<str>>> = const { RefCell::new(None) };
}

/// Runs `f`, which reads values from the sheet at `sheet`: `None` for the page itself, and for a sheet with no address.
pub(crate) fn within<R>(sheet: Option<&Arc<str>>, f: impl FnOnce() -> R) -> R {
    let was = SHEET.with(|s| s.replace(sheet.cloned()));
    let r = f();
    SHEET.with(|s| s.replace(was));
    r
}

/// `address`, which the sheet being read writes, as the page would write it.
pub(crate) fn here(address: Cow<'_, str>) -> Cow<'_, str> {
    let sheet = SHEET.with(|s| s.borrow().clone());
    match sheet.map(|s| resolve(&s, &address).into_owned()) {
        Some(resolved) if resolved != address => resolved.into(),
        _ => address,
    }
}

/// How long the scheme (`https:`, `res:`) or drive (`C:`) at the start of an address is, with its colon.
fn scheme(address: &str) -> Option<usize> {
    let end = address.find(':')?;
    let mut name = address[..end].bytes();
    let starts = name.next().is_some_and(|b| b.is_ascii_alphabetic());
    (starts && name.all(|b| b.is_ascii_alphanumeric() || b"+-.".contains(&b))).then_some(end + 1)
}

/// `address`, which the sheet at `sheet` writes, from where the sheet's own address is from.
pub fn resolve<'a>(sheet: &str, address: &'a str) -> Cow<'a, str> {
    let sheet = &sheet[..sheet.find(['?', '#']).unwrap_or(sheet.len())];
    let scheme_end = scheme(sheet);
    let is = |name: &str| scheme_end.is_some_and(|end| sheet[..end - 1].eq_ignore_ascii_case(name));
    let web = is("http") || is("https");
    if address.is_empty() || address.starts_with('#') || scheme(address).is_some() || is("data") || is("blob") {
        return address.into();
    }
    // What the address can't climb out of: the site, the scheme or the drive.
    let mut root = scheme_end.unwrap_or(0);
    if web && address.starts_with("//") {
        return format!("{}{address}", &sheet[..root]).into();
    }
    if sheet[root..].starts_with("//") {
        root += 2;
        if web {
            root += sheet[root..].find('/').unwrap_or(sheet.len() - root);
        }
    }
    if address.starts_with(['/', '\\']) {
        return match web {
            true => format!("{}{address}", &sheet[..root]).into(),
            false => address.into(),
        };
    }
    let rooted = sheet[root..].starts_with(['/', '\\']);
    root += usize::from(rooted);
    let Some(dir) = sheet[root.min(sheet.len())..].rfind(['/', '\\']) else {
        // The sheet is at the root, or beside the page.
        return match root {
            0 => address.into(),
            _ if web && !rooted => format!("{}/{address}", &sheet[..root]).into(),
            _ => format!("{}{address}", &sheet[..root]).into(),
        };
    };
    let mut parts: Vec<&str> = sheet[root..root + dir]
        .split(['/', '\\'])
        .filter(|p| *p != ".")
        .collect();
    let path = &address[..address.find(['?', '#']).unwrap_or(address.len())];
    let (folders, file) = path.split_at(path.rfind('/').map_or(0, |i| i + 1));
    for part in folders.split_terminator('/') {
        match part {
            "." => {}
            ".." if parts.last().is_some_and(|p| *p != "..") => {
                parts.pop();
            }
            // Past a root there's nowhere to go.
            ".." if root > 0 => {}
            _ => parts.push(part),
        }
    }
    let mut out = sheet[..root].to_string();
    for part in parts {
        out.push_str(part);
        out.push('/');
    }
    out.push_str(file);
    out.push_str(&address[path.len()..]);
    out.into()
}

/// What to say where the sheet at `sheet` names a file that isn't at `address`, as the page would write it: how to write
/// it if the sheet's author took it to be from the page. `None` where that's the same, or can't be told from the address.
pub fn from_page_help(sheet: &str, address: &str) -> Option<String> {
    let first = resolve(sheet, "a");
    let folder = first.strip_suffix('a').filter(|f| !f.is_empty())?;
    if scheme(folder).is_some() || folder.starts_with(['/', '\\']) || folder.starts_with("../") {
        return None;
    }
    let meant = address.strip_prefix(folder).filter(|a| !a.is_empty())?;
    let write = match meant.strip_prefix(folder) {
        Some(beside) if !beside.is_empty() => beside.to_string(),
        _ => "../".repeat(folder.matches('/').count()) + meant,
    };
    Some(format!(
        "an address in a style sheet is from where the sheet is, `{folder}`: if the file is at `{meant}` from the page, \
         write `url({write})`"
    ))
}

/// `css`, the text of the sheet at `sheet`, with its addresses as the page would write them: for a copy of the sheet that
/// is somewhere else.
pub fn rewrite<'a>(css: &'a str, sheet: &str) -> Cow<'a, str> {
    if resolve(sheet, "a") == "a" {
        return css.into();
    }
    let mut out = String::new();
    let mut from = 0;
    let toks = tokenize(css);
    for (i, t) in toks.iter().enumerate() {
        let (written, span) = match t.tok {
            Tok::Url(s) => (unescape(s), t.span),
            Tok::Function(f) if name_eq(f, "url") => {
                let mut inner = toks[i + 1..].iter().filter(|t| t.tok != Tok::Whitespace);
                let (Some(value), Some(end)) = (inner.next(), inner.next()) else {
                    continue;
                };
                let (Tok::Str(s), Tok::RParen) = (value.tok, end.tok) else {
                    continue;
                };
                let mut span = t.span;
                span.end = end.span.end;
                (unescape(s), span)
            }
            _ => continue,
        };
        let resolved = resolve(sheet, &written);
        if resolved == written {
            continue;
        }
        out.push_str(&css[from..span.start as usize]);
        out.push_str("url(\"");
        for c in resolved.chars() {
            match c {
                '"' | '\\' => out.extend(['\\', c]),
                '\n' => out.push_str("\\a "),
                c => out.push(c),
            }
        }
        out.push_str("\")");
        from = span.end as usize;
    }
    if from == 0 {
        return css.into();
    }
    out.push_str(&css[from..]);
    out.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_is_from_its_sheet() {
        for (sheet, address, expected) in [
            ("style.css", "a.png", "a.png"),
            ("ui/style.css", "a.png", "ui/a.png"),
            ("ui/style.css", "img/a.png#xywh=0,0,8,8", "ui/img/a.png#xywh=0,0,8,8"),
            ("ui/style.css", "./a.png", "ui/a.png"),
            ("ui/style.css", "../a.png", "a.png"),
            ("ui/style.css", "../../a.png", "../a.png"),
            ("../ui/style.css", "../../a.png", "../../a.png"),
            ("./ui/style.css?v=2/3", "a.png?x=../y", "ui/a.png?x=../y"),
            (r"ui\dark\style.css", "a.png", "ui/dark/a.png"),
            // Whole already, or nothing to put a folder before.
            ("ui/style.css", "", ""),
            ("ui/style.css", "#mark", "#mark"),
            ("ui/style.css", "/a.png", "/a.png"),
            ("ui/style.css", "data:image/png;base64,AA", "data:image/png;base64,AA"),
            ("ui/style.css", "pad:south", "pad:south"),
            ("ui/style.css", "https://a.example/b.png", "https://a.example/b.png"),
            ("data:text/css,x/y", "a.png", "a.png"),
            // A site's own rules.
            ("https://a.example/ui/style.css", "../a.png", "https://a.example/a.png"),
            (
                "https://a.example/ui/style.css",
                "../../a.png",
                "https://a.example/a.png",
            ),
            ("https://a.example/ui/style.css", "/a.png", "https://a.example/a.png"),
            (
                "https://a.example/ui/style.css",
                "//b.example/a.png",
                "https://b.example/a.png",
            ),
            ("https://a.example/style.css", "a.png", "https://a.example/a.png"),
            ("https://a.example", "a.png", "https://a.example/a.png"),
            // An engine's, and a computer's.
            ("res://ui/style.css", "../a.png", "res://a.png"),
            ("res://style.css", "a.png", "res://a.png"),
            ("/ui/style.css", "../../a.png", "/a.png"),
            (r"C:\ui\style.css", "a.png", r"C:\ui/a.png"),
            ("asset:ui/style.css", "a.png", "asset:ui/a.png"),
        ] {
            assert_eq!(resolve(sheet, address), expected, "{address} in {sheet}");
        }
    }

    #[test]
    fn an_address_written_from_the_page_gets_the_one_to_write() {
        for (sheet, written, write) in [
            ("ui/style.css", "ui/dot.png", Some("url(dot.png)")),
            ("ui/style.css", "img/dot.png", Some("url(../img/dot.png)")),
            ("ui/dark/style.css", "ui/dark/a/dot.png", Some("url(a/dot.png)")),
            ("ui/dark/style.css", "ui/dot.png", Some("url(../../ui/dot.png)")),
            ("style.css", "dot.png", None),
            ("ui/style.css", "../dot.png", None),
            ("ui/style.css", "/dot.png", None),
            ("../ui/style.css", "dot.png", None),
            ("https://a.example/ui/style.css", "ui/dot.png", None),
        ] {
            let address = resolve(sheet, written);
            let help = from_page_help(sheet, &address);
            assert_eq!(help.is_some(), write.is_some(), "{written} in {sheet}: {help:?}");
            if let (Some(help), Some(write)) = (help, write) {
                assert!(help.contains(&format!("`{written}` from the page")), "{help}");
                assert!(help.ends_with(&format!("write `{write}`")), "{help}");
            }
        }
    }

    #[test]
    fn a_copy_of_a_sheet_has_the_pages_addresses() {
        let css = r#"/* url(no.png) */ a { background: url( b.png ) red, url("c d.png"), url(#e); content: "url(f)" }"#;
        assert_eq!(
            rewrite(css, "ui/style.css"),
            r#"/* url(no.png) */ a { background: url("ui/b.png") red, url("ui/c d.png"), url(#e); content: "url(f)" }"#
        );
        assert!(matches!(rewrite(css, "style.css"), Cow::Borrowed(_)));
    }
}
