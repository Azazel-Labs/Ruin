//! Whether a file does the same once it's formatted: it's compared as what it compiles to, its spaces and line breaks aside.

use crate::rnx::markup::{Compiled, Found, quoted};

type File<'a> = (&'a Compiled, &'a Found);

pub(super) fn is_same(before: File<'_>, after: File<'_>) -> bool {
    let ((a, a_found), (b, b_found)) = (before, after);
    let styles = |c: &Compiled| -> Vec<_> { c.styles.iter().map(|(name, css)| (name.clone(), bare(css))).collect() };
    let sites = |found: &Found| -> Vec<_> {
        let mut sites = found.sites.clone();
        for site in &mut sites {
            (site.line, site.column) = (0, 0);
            site.written.iter_mut().for_each(|w| w.0 = 0..0);
        }
        sites
    };
    let signatures = |found: &Found| -> Vec<_> {
        let mut signatures = found.signatures.clone();
        for signature in &mut signatures {
            signature.of.iter_mut().for_each(|of| of.1 = 0..0);
            let defaults = signature.props.iter_mut().filter_map(|p| p.default.as_mut());
            defaults.for_each(|d| d.1 = 0..0);
        }
        signatures
    };
    words(&a.code) == words(&b.code)
        && bare(&a.css) == bare(&b.css)
        && styles(a) == styles(b)
        && sites(a_found) == sites(b_found)
        && signatures(a_found) == signatures(b_found)
        && a_found.types == b_found.types
        && a.renamed == b.renamed
}

/// Code without what's between its words, its texts as they are and its comments with one space for any.
fn words(code: &str) -> Vec<String> {
    let mut all = vec![];
    let mut at = 0;
    while let Some(c) = code[at..].chars().next() {
        let rest = &code[at..];
        let is_word = |c: char| c.is_alphanumeric() || c == '_';
        let len = match c {
            c if c.is_whitespace() => {
                at += c.len_utf8();
                continue;
            }
            '"' | '`' => quoted(rest, c),
            '\'' if rest[1..].starts_with('\\') || rest[1..].chars().nth(1) == Some('\'') => quoted(rest, c),
            '/' if rest.starts_with("//") => rest.find('\n').unwrap_or(rest.len()),
            '/' if rest.starts_with("/*") => rest.find("*/").map_or(rest.len(), |i| i + 2),
            c if is_word(c) => rest.find(|c| !is_word(c)).unwrap_or(rest.len()),
            c => c.len_utf8(),
        };
        let word = &rest[..len];
        all.push(if word.starts_with("//") || word.starts_with("/*") {
            word.split_whitespace().collect::<Vec<_>>().join(" ")
        } else {
            word.to_owned()
        });
        at += len;
    }
    all
}

/// CSS with one space for any, and none where it says nothing.
fn bare(css: &str) -> String {
    let mut out = String::new();
    let mut at = 0;
    let mut space = false;
    while let Some(c) = css[at..].chars().next() {
        let rest = &css[at..];
        if c.is_whitespace() {
            space = true;
            at += c.len_utf8();
            continue;
        }
        let needs_none = |c: char| matches!(c, '{' | '}' | ';' | ',' | '(' | ':');
        if space && !out.ends_with(needs_none) && !matches!(c, '{' | '}' | ';' | ',' | ')') {
            out.push(' ');
        }
        space = false;
        let len = match c {
            '"' | '\'' => quoted(rest, c),
            c => c.len_utf8(),
        };
        out.push_str(&rest[..len]);
        at += len;
    }
    out.trim_start().to_owned()
}
