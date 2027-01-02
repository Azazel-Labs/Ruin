//! `with linked-addresses`: an address in a linked style sheet was read from the page's folder, and is read from the
//! sheet's now, as CSS says. The project's files say which addresses that breaks.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};

use ruin::style::token::{Tok, tokenize};

use super::css::{Found, What};
use super::markup::{Piece, pieces};

/// The folders of the pages that link each style sheet.
#[derive(Default)]
pub struct Links(BTreeMap<PathBuf, BTreeSet<PathBuf>>);

impl Links {
    /// Notes the sheets that the page `text` at `page` links.
    pub fn add(&mut self, page: &Path, text: &str) {
        let folder = plain(page.parent().unwrap_or(Path::new("")));
        for piece in pieces(text) {
            let Piece::Tag { name, attributes, .. } = piece else {
                continue;
            };
            let get = |n: &str| {
                attributes
                    .iter()
                    .find(|a| text[a.name.clone()].eq_ignore_ascii_case(n))
                    .map(|a| &text[a.value.clone()])
            };
            let sheet =
                get("rel").is_some_and(|r| r.split_ascii_whitespace().any(|w| w.eq_ignore_ascii_case("stylesheet")));
            if text[name].eq_ignore_ascii_case("link")
                && sheet
                && let Some(path) = get("href").and_then(relative)
            {
                self.0
                    .entry(plain(&folder.join(path)))
                    .or_default()
                    .insert(folder.clone());
            }
        }
    }

    /// Finds the addresses to change in `text`, the style sheet at `sheet`. `exists` is whether there's a file.
    pub fn find(&self, sheet: &Path, text: &str, exists: impl Fn(&Path) -> bool, out: &mut Vec<Found>) {
        let sheet = plain(sheet);
        let Some(pages) = self.0.get(&sheet) else { return };
        let home = sheet.parent().unwrap_or(Path::new(""));
        if pages.iter().all(|p| p == home) {
            return;
        }
        let toks = tokenize(text);
        let mut import = false;
        for (i, t) in toks.iter().enumerate() {
            let address = match t.tok {
                Tok::AtKeyword(name) => {
                    import = name.eq_ignore_ascii_case("import");
                    continue;
                }
                Tok::Semicolon => {
                    import = false;
                    continue;
                }
                Tok::Url(s) => s,
                Tok::Function(f) if f.eq_ignore_ascii_case("url") => {
                    match toks[i + 1..].iter().find(|t| t.tok != Tok::Whitespace).map(|t| t.tok) {
                        Some(Tok::Str(s)) => s,
                        _ => continue,
                    }
                }
                _ => continue,
            };
            // Importing came with the new reading.
            let Some(path) = relative(address).filter(|_| !import) else {
                continue;
            };
            let at = address.as_ptr() as usize - text.as_ptr() as usize;
            let quoted = !matches!(t.tok, Tok::Url(_));
            let what = if address.contains('\\') {
                Some(What::Left(
                    "this is read from the style sheet's folder now, not the page's: see that it's right".into(),
                ))
            } else {
                let there = plain(&home.join(path));
                let was: BTreeSet<PathBuf> = pages
                    .iter()
                    .map(|p| plain(&p.join(path)))
                    .filter(|p| exists(p))
                    .collect();
                now(home, &there, exists(&there), &was, &address[path.len()..], quoted)
            };
            out.extend(what.map(|what| Found {
                span: at..at + address.len(),
                what,
            }));
        }
    }
}

/// What to do about an address that is `there` as it's read now, and `was` one of these files. `rest` is what follows its
/// path.
fn now(home: &Path, there: &Path, found: bool, was: &BTreeSet<PathBuf>, rest: &str, quoted: bool) -> Option<What> {
    let names = |files: &BTreeSet<PathBuf>| {
        files
            .iter()
            .map(|f| format!("`{}`", from(home, f)))
            .collect::<Vec<_>>()
            .join(" or ")
    };
    let others: BTreeSet<PathBuf> = was.iter().filter(|f| *f != there).cloned().collect();
    let mut all = others.iter();
    match (found, all.next(), all.next()) {
        (true, None, _) => None,
        (true, Some(_), _) => Some(What::Left(format!(
            "this is the file in the style sheet's folder now, where it was {} from there: write the one you mean",
            names(&others)
        ))),
        (false, Some(one), None) => {
            let new = from(home, one) + rest;
            let bare = !new.contains(|c: char| c.is_whitespace() || "\"'()\\".contains(c));
            match (bare || quoted, new.contains(['"', '\'', '\\'])) {
                (_, true) => Some(What::Left(format!("this is read from the style sheet's folder now: it's {new} from there"))),
                (true, _) => Some(What::Change(new)),
                (false, _) => Some(What::Change(format!("\"{new}\""))),
            }
        }
        (false, Some(_), Some(_)) => Some(What::Left(format!(
            "this is read from the style sheet's folder now, and pages in several folders meant different files: {} from there",
            names(&others)
        ))),
        (false, None, _) => Some(What::Left(
            "this is read from the style sheet's folder now, not the page's, and there's no such file from either: see that it's right".into(),
        )),
    }
}

/// The path of an address that is from the folder of what writes it, without its `?` and `#`.
fn relative(address: &str) -> Option<&str> {
    let scheme = address.split_once(':').is_some_and(|(s, _)| {
        s.starts_with(|c: char| c.is_ascii_alphabetic())
            && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"+-.".contains(&b))
    });
    let path = &address[..address.find(['?', '#']).unwrap_or(address.len())];
    // A hole in a template isn't a path.
    (!scheme && !path.is_empty() && !path.starts_with(['/', '\\']) && !path.contains(['{', '<'])).then_some(path)
}

/// `path` without `.` and what `..` takes back.
fn plain(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir if matches!(out.components().next_back(), Some(Component::Normal(_))) => {
                out.pop();
            }
            c => out.push(c),
        }
    }
    out
}

/// The address of `file` from the folder `home`, both plain.
fn from(home: &Path, file: &Path) -> String {
    let (h, f): (Vec<_>, Vec<_>) = (home.components().collect(), file.components().collect());
    let same = h.iter().zip(&f).take_while(|(a, b)| a == b).count();
    let up = h[same..].iter().map(|_| "..".to_owned());
    let down = f[same..].iter().map(|c| c.as_os_str().to_string_lossy().into_owned());
    up.chain(down).collect::<Vec<_>>().join("/")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::upgrade::apply;

    /// `css` at `ui/main.css` after an upgrade, in a project of `files` whose `pages` link it, and how many were left.
    fn up(pages: &[&str], files: &[&str], css: &str) -> (String, usize) {
        let root = Path::new("project");
        let mut links = Links::default();
        for page in pages {
            let sheet = from(&plain(root.join(page).parent().unwrap()), &root.join("ui/main.css"));
            links.add(
                &root.join(page),
                &format!("<link rel=stylesheet href=\"{sheet}?v=2\"><link rel=icon href=x.png>"),
            );
        }
        let mut out = Vec::new();
        links.find(
            &root.join("ui/main.css"),
            css,
            |p| files.iter().any(|f| root.join(f) == p),
            &mut out,
        );
        let left = out.iter().filter(|f| matches!(f.what, What::Left(_))).count();
        (apply(css, &out), left)
    }

    #[test]
    fn from_the_sheet() {
        let files = [
            "ui/dot.png",
            "img/a b.png",
            "logo.png",
            "ui/here.png",
            "both.png",
            "ui/both.png",
            "fonts/x.woff2",
            "my art/c.png",
        ];
        for (old, new, left) in [
            (
                "a { background: red url(ui/dot.png) }",
                "a { background: red url(dot.png) }",
                0,
            ),
            (
                "a { background: url( 'ui/dot.png' ), url(\"logo.png?x#y\") }",
                "a { background: url( 'dot.png' ), url(\"../logo.png?x#y\") }",
                0,
            ),
            (
                "a { border-image: url(\"img/a b.png\") 3 }",
                "a { border-image: url(\"../img/a b.png\") 3 }",
                0,
            ),
            (
                "@font-face { font-family: x; src: url(./fonts/x.woff2) format('woff2') }",
                "@font-face { font-family: x; src: url(../fonts/x.woff2) format('woff2') }",
                0,
            ),
            // Right already, as after an upgrade.
            (
                "a { background: url(here.png), url(../logo.png) }",
                "a { background: url(here.png), url(../logo.png) }",
                0,
            ),
            // Two files, or none.
            ("a { background: url(both.png) }", "a { background: url(both.png) }", 1),
            ("a { background: url(gone.png) }", "a { background: url(gone.png) }", 1),
            // Not from a folder, or never read the old way.
            (
                "a { background: url(#p), url(/logo.png), url(https://a.example/b.png), url(data:image/png;base64,AA) }",
                "a { background: url(#p), url(/logo.png), url(https://a.example/b.png), url(data:image/png;base64,AA) }",
                0,
            ),
            (
                "@import url(logo.png); a { content: 'url(logo.png)' } /* url(logo.png) */",
                "@import url(logo.png); a { content: 'url(logo.png)' } /* url(logo.png) */",
                0,
            ),
        ] {
            assert_eq!(up(&["page.html"], &files, old), (new.to_owned(), left), "{old}");
            assert_eq!(up(&["page.html"], &files, new).0, new, "again: {new}");
        }
    }

    #[test]
    fn whose_page_it_is() {
        let css = "a { background: url(ui/dot.png) }";
        let new = "a { background: url(dot.png) }";
        // One page beside the sheet reads it as before, and nothing links another.
        assert_eq!(up(&["ui/page.html"], &["ui/dot.png"], css), (css.to_owned(), 0));
        assert_eq!(up(&[], &["ui/dot.png"], css), (css.to_owned(), 0));
        // Pages in two folders, where one had the file, and where each had its own.
        assert_eq!(
            up(&["page.html", "more/page.html"], &["ui/dot.png"], css),
            (new.to_owned(), 0)
        );
        assert_eq!(
            up(
                &["page.html", "more/page.html"],
                &["ui/dot.png", "more/ui/dot.png"],
                css
            ),
            (css.to_owned(), 1)
        );
        // A folder whose name needs quotes.
        let art = up(&["my art/page.html"], &["my art/c.png"], "a { background: url(c.png) }");
        assert_eq!(art, ("a { background: url(\"../my art/c.png\") }".to_owned(), 0));
    }
}
