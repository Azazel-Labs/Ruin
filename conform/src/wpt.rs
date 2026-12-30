//! web-platform-tests: the CSS tests browser makers share, those that need no JavaScript.
//!
//! Such a test (a "reftest") is a page and a reference: another page, written with simpler features, that the
//! specification says must look the same (`rel="match"`), or must not (`rel="mismatch"`). Ruin draws both, so what's
//! right comes from the specification and not from what a browser drew. The tests aren't in this repository:
//! `wpt/revision.txt` is the commit of <https://github.com/web-platform-tests/wpt> they're run at, and
//! `wpt/passing.txt` lists those that Ruin passes there.
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::Write as _;
use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

use encoding_rs::Encoding;
use ruin::document::data_address;
use ruin::dom::json;
use ruin::paint::cpu::{Image, Renderer};
use ruin::style::Origin;
use ruin::style::values::Color;
use ruin::{Document, FaceInfo, Severity};

use crate::{VIEWPORT, encoding};

/// The commit of web-platform-tests that `wpt/passing.txt` is for.
const REVISION: &str = include_str!("../wpt/revision.txt");

/// The row of every test, whatever part of CSS it's about.
const ALL: &str = "(all)";

/// Longer than this and a test is given up on.
const PATIENCE: Duration = Duration::from_secs(60);

/// The most, of 255, that a channel is off by in a test that nearly passes.
const NEAR: u32 = 5;

/// What the HTML standard gives every page that Ruin leaves out on purpose (its images are blocks until told), and the
/// fonts below: a user's style sheet, over Ruin's defaults and under the page's own.
const BROWSER_CSS: &str = "html { font-family: serif } img, svg, canvas { display: inline } \
     center, details, dialog, dir, hgroup, legend, listing, menu, plaintext, search, summary, xmp { display: block }";

/// Families the built-in font stands for, added as faces of [`whole_font`].
const FAMILIES: [&str; 5] = ["serif", "sans-serif", "system-ui", "arial", "helvetica"];
/// Those that [`monospaced`] stands for.
const MONOSPACED: [&str; 3] = ["monospace", "courier", "courier new"];

/// The big-endian 16 bits at byte `at` of `font`.
fn u16_at(font: &[u8], at: usize) -> u16 {
    u16::from_be_bytes([font[at], font[at + 1]])
}

/// Where the record and the data of `font`'s table `tag` start.
fn table(font: &[u8], tag: &[u8; 4]) -> Option<(usize, usize)> {
    let record = (0..usize::from(u16_at(font, 4)))
        .map(|i| 12 + i * 16)
        .find(|&r| &font[r..r + 4] == tag)?;
    let at = u32::from_be_bytes([font[record + 8], font[record + 9], font[record + 10], font[record + 11]]);
    Some((record, at as usize))
}

/// `font` with every glyph as wide as any other, nine sixteenths of an em (9 pixels at 16, about as wide as
/// Consolas), and none moved for the one beside it: tests put columns of `monospace` text against boxes sized in `ch`,
/// and lines of it in a window it has to fit. Its letters are nine tenths as big, so that they fit too: what a test
/// clips at some `ch` would cut a wider one. A mark that takes no room still takes none.
fn monospaced(font: &[u8]) -> Vec<u8> {
    let mut font = font.to_vec();
    let at = |tag| table(&font, tag);
    let (Some(head), Some(hhea), Some(hmtx)) = (at(b"head"), at(b"hhea"), at(b"hmtx")) else {
        return font;
    };
    // Kerning, under a name nothing reads.
    let kerning = at(b"GPOS");
    let em = u16_at(&font, head.1 + 18) / 144 * 160;
    font[head.1 + 18..head.1 + 20].copy_from_slice(&em.to_be_bytes());
    let wide = em / 16 * 9;
    for i in 0..usize::from(u16_at(&font, hhea.1 + 34)) {
        let advance = hmtx.1 + i * 4;
        if u16_at(&font, advance) != 0 {
            font[advance..advance + 2].copy_from_slice(&wide.to_be_bytes());
        }
    }
    if let Some((record, _)) = kerning {
        font[record..record + 4].copy_from_slice(b"GPOR");
    }
    font
}

/// `font` with lines of whole pixels at the usual sizes: 15/16em over the baseline and a quarter of an em under it, about
/// where Inter's own are, so that no letter reaches out of its line. Older references have margins written for a font whose
/// lines go 4 pixels under the baseline at 16, as this and Times do. A browser rounds a font's ascent and descent;
/// Ruin doesn't, so in a font whose lines are 19.36 pixels a test's box can be antialiased where its reference's isn't,
/// over the same place.
fn whole_font(font: &[u8]) -> Vec<u8> {
    let mut font = font.to_vec();
    let table = |f: &[u8], tag: &[u8; 4]| Some(table(f, tag)?.1);
    let (Some(head), Some(hhea), Some(os2)) = (table(&font, b"head"), table(&font, b"hhea"), table(&font, b"OS/2"))
    else {
        return font;
    };
    let em = u16_at(&font, head + 18) as i16;
    let mut put = |at: usize, v: i16| font[at..at + 2].copy_from_slice(&v.to_be_bytes());
    for (at, v) in [
        (hhea + 4, em / 16 * 15),
        (hhea + 6, -em / 4),
        (hhea + 8, 0),
        (os2 + 68, em / 16 * 15),
        (os2 + 70, -em / 4),
        (os2 + 72, 0),
    ] {
        put(at, v);
    }
    // The Windows ones count down as well as up from the baseline.
    put(os2 + 74, em / 16 * 15);
    put(os2 + 76, em / 4);
    whole_advances(&mut font);
    font
}

/// Makes every glyph of `font` a whole number of sixteenths of an em wide, whatever its weight and the glyph beside it.
fn whole_advances(font: &mut [u8]) {
    let at = |tag| table(font, tag);
    let (Some(head), Some(hhea), Some(hmtx)) = (at(b"head"), at(b"hhea"), at(b"hmtx")) else {
        return;
    };
    let varied = [at(b"GPOS"), at(b"HVAR")];
    let sixteenth = u16_at(font, head.1 + 18) / 16;
    for i in 0..usize::from(u16_at(font, hhea.1 + 34)) {
        let advance = hmtx.1 + i * 4;
        let wide = (u16_at(font, advance) + sixteenth / 2) / sixteenth * sixteenth;
        font[advance..advance + 2].copy_from_slice(&wide.to_be_bytes());
    }
    // Under names nothing reads.
    for (record, _) in varied.into_iter().flatten() {
        font[record + 3] = b'_';
    }
}

/// The fonts every page is drawn with.
struct Fonts {
    ahem: Vec<u8>,
    upright: Vec<u8>,
    italic: Vec<u8>,
    mono: Vec<u8>,
}

impl Fonts {
    fn load() -> Result<Fonts, String> {
        Ok(Fonts {
            ahem: crate::ahem(&crate::home())?,
            upright: whole_font(ruin::text::INTER),
            italic: whole_font(ruin::text::INTER_ITALIC),
            mono: whole_font(&monospaced(ruin::text::INTER)),
        })
    }

    fn add_to(&self, doc: &mut Document) {
        // A page that asks for a font that isn't there has the same as one that asks for none, as in a browser.
        let engine = doc.engine_mut();
        engine.stand_in_for_builtin(self.upright.clone(), self.italic.clone());
        doc.add_font("Ahem", self.ahem.clone(), FaceInfo::default());
        for (font, italic) in [(&self.upright, false), (&self.italic, true)] {
            let info = FaceInfo {
                italic,
                variable_weight: Some((100, 900)),
                ..FaceInfo::default()
            };
            for family in FAMILIES {
                doc.add_font(family, font.clone(), info);
            }
        }
        for family in MONOSPACED {
            doc.add_font(family, self.mono.clone(), FaceInfo::default());
        }
    }
}

/// A page another must look like, or must not.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Reference {
    /// From the checkout's root, with `/` between directories and none at the start.
    path: String,
    matches: bool,
}

/// How far a test may be from its reference (`<meta name="fuzzy">`): the most a channel may differ, and how many pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Fuzzy {
    difference: u32,
    pixels: usize,
}

/// A test that Ruin can be asked.
#[derive(Clone, Debug)]
struct Test {
    path: String,
    references: Vec<Reference>,
    fuzzy: Vec<(Option<String>, Fuzzy)>,
}

/// How a test came out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Outcome {
    /// As the specification has it.
    Pass,
    /// The two pages differ, but no channel of any pixel by more than a few of 255: rounding, usually.
    Near,
    /// The two pages differ, or look the same when they mustn't.
    Fail,
    /// Ruin panicked.
    Crash,
    /// It took longer than a minute.
    Timeout,
}

impl Outcome {
    const ALL: [Outcome; 5] = [
        Outcome::Pass,
        Outcome::Near,
        Outcome::Fail,
        Outcome::Crash,
        Outcome::Timeout,
    ];

    fn name(self) -> &'static str {
        match self {
            Outcome::Pass => "pass",
            Outcome::Near => "near",
            Outcome::Fail => "fail",
            Outcome::Crash => "crash",
            Outcome::Timeout => "timeout",
        }
    }
}

/// A test's result.
#[derive(Clone, Debug)]
struct Run {
    outcome: Outcome,
    /// How many pixels differ from the closest reference, and by how much at most.
    pixels: usize,
    difference: u32,
    /// The reference that was closest.
    reference: String,
    note: String,
    /// What Ruin said of the test, and of its references: `code: message`.
    diagnostics: Vec<String>,
    reference_diagnostics: Vec<String>,
}

/// The value of attribute `name` in the tag `tag` (its text between `<` and `>`).
fn attr(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let mut from = 0;
    while let Some(at) = lower[from..].find(name).map(|i| i + from) {
        from = at + name.len();
        let starts = at > 0 && lower.as_bytes()[at - 1].is_ascii_whitespace();
        let rest = tag[from..].trim_start();
        let Some(value) = rest.strip_prefix('=').filter(|_| starts).map(str::trim_start) else {
            continue;
        };
        let value = match value.chars().next() {
            Some(q @ ('"' | '\'')) => value[1..].split(q).next(),
            _ => value.split(|c: char| c.is_whitespace() || c == '>').next(),
        };
        return value.map(|v| v.replace("&amp;", "&"));
    }
    None
}

/// The tags of `html` named `name`, but for those in comments and in a style sheet's text.
fn tags<'a>(html: &'a str, name: &'a str) -> impl Iterator<Item = &'a str> {
    let mut rest = html;
    std::iter::from_fn(move || {
        loop {
            let at = rest.find('<')?;
            rest = &rest[at + 1..];
            if let Some(comment) = rest.strip_prefix("!--") {
                rest = comment.split_once("-->").map_or("", |(_, r)| r);
                continue;
            }
            let end = tag_end(rest).unwrap_or(rest.len());
            let tag = &rest[..end];
            let after = &rest[end..];
            rest = match tag.get(..5).is_some_and(|n| n.eq_ignore_ascii_case("style")) {
                true => after.find("</").map_or("", |e| &after[e..]),
                false => after,
            };
            let is = tag.get(..name.len()).is_some_and(|n| n.eq_ignore_ascii_case(name))
                && !tag[name.len()..].starts_with(|c: char| c.is_ascii_alphanumeric() || c == '-');
            if is {
                return Some(tag);
            }
        }
    })
}

/// `href` seen from the page `base`, both from the checkout's root; none for another site's.
fn resolve(base: &str, href: &str) -> Option<String> {
    let href = href.trim();
    let href = href.split(['#', '?']).next().unwrap_or_default();
    if href.contains("://") || href.starts_with("//") || href.starts_with("data:") || href.starts_with("about:") {
        return None;
    }
    let mut parts: Vec<&str> = match href.starts_with('/') {
        true => Vec::new(),
        false => base
            .rsplit_once('/')
            .map_or(Vec::new(), |(dir, _)| dir.split('/').collect()),
    };
    for p in href.split('/') {
        match p {
            "" | "." => {}
            ".." => drop(parts.pop()),
            p => parts.push(p),
        }
    }
    Some(parts.join("/"))
}

/// The file that a `data:` address is itself, or why it can't be read; none for other addresses.
fn in_address(href: &str) -> Option<Result<Vec<u8>, String>> {
    data_address(href.trim())
}

/// An address with each `%` and two hexadecimal digits as the byte they stand for, as the name of a file has it.
fn percent_decoded(href: &str) -> String {
    let mut out = Vec::with_capacity(href.len());
    let mut rest = href.as_bytes();
    while let [first, after @ ..] = rest {
        let digits = after.get(..2).and_then(|d| str::from_utf8(d).ok());
        match digits
            .and_then(|d| u8::from_str_radix(d, 16).ok())
            .filter(|_| *first == b'%')
        {
            Some(byte) => {
                out.push(byte);
                rest = &after[2..];
            }
            None => {
                out.push(*first);
                rest = after;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Reads `maxDifference=0-2;totalPixels=0-300`, or `0-2;0-300`: the upper ends.
fn fuzzy(content: &str) -> Option<(Option<&str>, Fuzzy)> {
    let (page, limits) = match content.rsplit_once(':') {
        Some((page, limits)) => (Some(page.trim()), limits),
        None => (None, content),
    };
    let upper = |s: &str| -> Option<usize> {
        let s = s.rsplit('=').next()?.trim();
        s.rsplit('-').next()?.trim().parse().ok()
    };
    let (a, b) = limits.split_once(';')?;
    let swapped = a.trim_start().starts_with("totalPixels");
    let (difference, pixels) = if swapped { (b, a) } else { (a, b) };
    let f = Fuzzy {
        difference: upper(difference)? as u32,
        pixels: upper(pixels)?,
    };
    Some((page, f))
}

/// Why a page isn't one Ruin can be asked: it needs what a UI library hasn't.
fn needs(html: &str) -> Option<&'static str> {
    let has = |name| tags(html, name).next().is_some();
    if has("script") || html.contains("onload=") || html.contains("reftest-wait") {
        Some("script")
    } else if has("iframe") || has("object") || has("embed") || has("frameset") {
        Some("another page in it")
    } else if has("video") || has("audio") {
        Some("media")
    } else if has("canvas") {
        Some("canvas")
    } else {
        None
    }
}

fn read(root: &Path, path: &str) -> Result<(String, &'static Encoding), String> {
    encoding::page(&root.join(path)).map_err(|e| format!("{path}: {e}"))
}

fn is_xhtml(path: &str) -> bool {
    path.ends_with(".xht") || path.ends_with(".xhtml")
}

/// An XHTML page as the HTML that means the same: no XML declaration or CDATA marks, and an end tag for each element
/// closed in its own start tag. A `<style>` has the text XML reads in it, and `xml:lang` is HTML's `lang`. Ruin reads HTML
/// alone.
fn html_of_xhtml(xml: &str) -> String {
    const VOID: [&str; 14] = [
        "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source", "track", "wbr",
    ];
    // HTML knows an SVG's elements by their names alone.
    let mut text = xml.replace("<svg:", "<").replace("</svg:", "</");
    while let Some(at) = text.find("<?") {
        let end = text[at..].find("?>").map_or(text.len(), |e| at + e + 2);
        text.replace_range(at..end, "");
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text.as_str();
    while let Some(at) = rest.find('<') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        if rest.starts_with("<!--") {
            let end = rest.find("-->").map_or(rest.len(), |e| e + 3);
            out.push_str(&rest[..end]);
            rest = &rest[end..];
            continue;
        }
        if let Some(marked) = rest.strip_prefix("<![CDATA[") {
            let (data, after) = marked.split_once("]]>").unwrap_or((marked, ""));
            out.push_str(data);
            rest = after;
            continue;
        }
        let Some(end) = tag_end(rest) else { break };
        let tag = &rest[1..end];
        let name: &str = tag
            .split(|c: char| c.is_whitespace() || c == '/')
            .next()
            .unwrap_or_default();
        let own = attr(tag, "xml:lang").map(|_| tag.replace(" lang=", " data-lang=").replace("xml:lang", "lang"));
        let tag = own.as_deref().unwrap_or(tag);
        match tag.strip_suffix('/') {
            Some(open) if !name.is_empty() && !VOID.contains(&name.to_ascii_lowercase().as_str()) => {
                let _ = write!(out, "<{open}></{name}>");
            }
            _ => {
                let _ = write!(out, "<{tag}>");
            }
        }
        rest = &rest[end + 1..];
        if name == "style" && !tag.ends_with('/') {
            let end = rest.find("</style").unwrap_or(rest.len());
            out.push_str(&text_of_xml(&rest[..end]));
            rest = &rest[end..];
        }
        // HTML's parser drops a line break these start with, and XML's doesn't.
        if matches!(name, "pre" | "listing" | "textarea") && rest.starts_with(['\r', '\n']) {
            out.push('\n');
        }
    }
    out.push_str(rest);
    out
}

/// Where the tag that `html` starts with ends, past any `>` in a quoted value.
fn tag_end(html: &str) -> Option<usize> {
    let mut quote = None;
    let end = html.char_indices().find_map(|(i, c)| {
        match (quote, c) {
            (Some(q), c) if q == c => quote = None,
            (None, '"' | '\'') => quote = Some(c),
            (None, '>') => return Some(i),
            _ => {}
        }
        None
    });
    // A quote that's never closed is a letter like any other.
    end.or_else(|| html.find('>'))
}

/// The text of an XML element that holds nothing else: without its comments, its entities read, and its CDATA as it is.
fn text_of_xml(xml: &str) -> String {
    let mut out = String::with_capacity(xml.len());
    let mut rest = xml;
    while let Some(at) = rest.find(['<', '&']) {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        if let Some(marked) = rest.strip_prefix("<![CDATA[") {
            let (data, after) = marked.split_once("]]>").unwrap_or((marked, ""));
            out.push_str(data);
            rest = after;
        } else if let Some(comment) = rest.strip_prefix("<!--") {
            rest = comment.split_once("-->").map_or("", |(_, r)| r);
        } else {
            let entity = rest[1..].split_once(';').filter(|_| rest.starts_with('&'));
            let c = entity.and_then(|(name, _)| match name {
                "lt" => Some('<'),
                "gt" => Some('>'),
                "amp" => Some('&'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                _ => char::from_u32(match name.strip_prefix('#')?.strip_prefix('x') {
                    Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                    None => name[1..].parse().ok()?,
                }),
            });
            match (c, entity) {
                (Some(c), Some((_, after))) => {
                    out.push(c);
                    rest = after;
                }
                _ => {
                    out.push_str(&rest[..1]);
                    rest = &rest[1..];
                }
            }
        }
    }
    out.push_str(rest);
    out
}

/// `html` with the `<html>`, `<head>` and `<body>` tags that HTML lets a page leave out, where a browser starts them:
/// after the doctype, and before the first thing a head can't hold. Ruin has no root, head or body for a page that
/// doesn't write one, which is known, and would fail every such test whatever it's about.
fn with_root_and_body(html: &str) -> String {
    let html = with_root(&with_body(html));
    if tags(&html, "head").next().is_some() {
        return html;
    }
    // Where a tag is in it, from after its `<`.
    let at = |name| {
        tags(&html, name)
            .next()
            .map(|t| t.as_ptr() as usize - html.as_ptr() as usize)
    };
    let (Some(root), Some(body)) = (at("html"), at("body")) else {
        return html;
    };
    let head = root + tag_end(&html[root..]).map_or(html.len() - root, |e| e + 1);
    if head >= body {
        return html;
    }
    let (start, after) = (&html[..head], &html[body - 1..]);
    format!("{start}<head>{}</head>{after}", &html[head..body - 1])
}

/// `html` with the `<html>` tag alone (see [`with_root_and_body`]).
fn with_root(html: &str) -> String {
    if tags(html, "html").next().is_some() {
        return html.to_string();
    }
    let mut at = 0;
    loop {
        let next = html[at..].trim_start();
        let start = html.len() - next.len();
        let mark = match next {
            _ if next.starts_with("<!--") => "-->",
            _ if next.starts_with("<!") || next.starts_with("<?") => ">",
            _ => break,
        };
        at = next.find(mark).map_or(html.len(), |e| start + e + mark.len());
    }
    format!("{}<html>{}", &html[..at], &html[at..])
}

/// `html` with the `<body>` tag alone (see [`with_root_and_body`]).
fn with_body(html: &str) -> String {
    const HEAD: [&str; 9] = [
        "html", "head", "title", "meta", "link", "style", "base", "script", "noscript",
    ];
    if tags(html, "body").next().is_some() {
        return html.to_string();
    }
    let mut at = 0;
    loop {
        let rest = &html[at..];
        let next = rest.trim_start();
        at += rest.len() - next.len();
        let after = |mark: &str| next.find(mark).map_or(html.len(), |e| at + e + mark.len());
        let Some(tag) = next.strip_prefix('<') else { break };
        if tag.starts_with("!--") {
            at = after("-->");
            continue;
        }
        let name = tag.trim_start_matches('/');
        let name = &name[..name.find(|c: char| !c.is_ascii_alphanumeric()).unwrap_or(name.len())];
        let name = name.to_ascii_lowercase();
        at = match name.as_str() {
            _ if tag.starts_with(['!', '?']) => after(">"),
            "title" | "style" | "script" | "noscript" if !tag.starts_with('/') => {
                let end = next.to_ascii_lowercase().find(&format!("</{name}"));
                end.map_or(html.len(), |e| {
                    html[at + e..].find('>').map_or(html.len(), |g| at + e + g + 1)
                })
            }
            n if HEAD.contains(&n) => tag_end(next).map_or(html.len(), |e| at + e + 1),
            _ => break,
        };
    }
    format!("{}<body>{}", &html[..at], &html[at..])
}

/// Every page under `dir`, from the root, sorted.
fn pages(root: &Path, dir: &str, out: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(root.join(dir)) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(std::fs::DirEntry::file_name);
    for e in entries {
        let name = e.file_name().to_string_lossy().into_owned();
        let path = format!("{dir}/{name}");
        if e.path().is_dir() {
            // What the tests use, and tests of printing.
            if !["support", "reference", "references", "resources", "tools", "print"].contains(&name.as_str()) {
                pages(root, &path, out);
            }
        } else if [".html", ".htm", ".xht", ".xhtml"].iter().any(|x| name.ends_with(x)) {
            out.push(path);
        }
    }
}

/// The references `html` at `path` names.
fn references(path: &str, html: &str) -> Vec<Reference> {
    tags(html, "link")
        .filter_map(|t| {
            let rel = attr(t, "rel")?.to_ascii_lowercase();
            let matches = match rel.trim() {
                "match" => true,
                "mismatch" => false,
                _ => return None,
            };
            Some(Reference {
                path: resolve(path, &attr(t, "href")?)?,
                matches,
            })
        })
        .collect()
}

/// The tests under `css/` that `take` says yes to, and how many weren't taken, by why.
fn load(root: &Path, take: impl Fn(&str) -> bool) -> (Vec<Test>, BTreeMap<&'static str, usize>) {
    let mut found = Vec::new();
    pages(root, "css", &mut found);
    let mut left: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut tests = Vec::new();
    for path in found {
        if !take(&path) {
            continue;
        }
        let Ok((html, _)) = read(root, &path) else { continue };
        let references = references(&path, &html);
        let mut leave = |why| *left.entry(why).or_default() += 1;
        if references.is_empty() {
            leave("no reference page (a test in JavaScript, or for a person)");
            continue;
        }
        let stem = path.rsplit_once('.').map_or(path.as_str(), |(s, _)| s);
        if stem.ends_with("-print") || path.contains(".sub.") {
            leave("needs a printer or the test server");
            continue;
        }
        let flags = tags(&html, "meta")
            .filter(|t| attr(t, "name").is_some_and(|n| n == "flags"))
            .filter_map(|t| attr(t, "content"))
            .collect::<String>();
        if ["interact", "paged", "userstyle", "speech"]
            .iter()
            .any(|f| flags.contains(f))
        {
            leave("needs a person, a printer or a user's own style sheet");
            continue;
        }
        let why = needs(&html).or_else(|| {
            references
                .iter()
                .find_map(|r| read(root, &r.path).ok().and_then(|(h, _)| needs(&h)))
        });
        if let Some(why) = why {
            leave(why);
            continue;
        }
        let fuzzy = tags(&html, "meta")
            .filter(|t| attr(t, "name").is_some_and(|n| n == "fuzzy"))
            .filter_map(|t| attr(t, "content"))
            .filter_map(|c| fuzzy(&c).map(|(p, f)| (p.and_then(|p| resolve(&path, p)), f)))
            .collect();
        tests.push(Test {
            path,
            references,
            fuzzy,
        });
    }
    (tests, left)
}

/// A page as a browser's window of 800 by 600 shows it.
struct Drawn {
    image: Image,
    /// What Ruin said of it.
    said: Vec<String>,
    /// Its boxes and what draws them, when they were asked for.
    how: String,
}

/// Draws a page, and tells `how` if asked.
fn draw(root: &Path, path: &str, fonts: &Fonts, how: bool) -> Result<Drawn, String> {
    let (mut html, encoding) = read(root, path)?;
    if is_xhtml(path) {
        html = html_of_xhtml(&html);
    }
    let mut doc = Document::from_html(path, &with_root_and_body(&html));
    let file = |src: &str| -> Result<Vec<u8>, String> {
        if let Some(bytes) = in_address(src) {
            return bytes;
        }
        let at = resolve(path, &percent_decoded(src)).ok_or("not in the tests")?;
        std::fs::read(root.join(at)).map_err(|e| e.to_string())
    };
    doc.load_links_with(|href| {
        if let Some(bytes) = in_address(href) {
            return Ok((href.to_string(), encoding.decode(&bytes?).0.into_owned()));
        }
        // Every page has Ahem already.
        let css = match href.ends_with("fonts/ahem.css") {
            true => String::new(),
            false => {
                let at = resolve(path, href).ok_or("not in the tests")?;
                encoding::sheet(&root.join(at), encoding::of_link(&html, href, encoding))?
            }
        };
        Ok((href.to_string(), css))
    });
    doc.set_stylesheet_with_origin("browser", BROWSER_CSS, Origin::User);
    doc.load_images_with(file);
    fonts.add_to(&mut doc);
    doc.load_fonts_with(file);
    doc.set_scrollbar_width(15.0);
    // Its animations start, one with a negative delay part of the way.
    doc.update(VIEWPORT);
    let frame = doc.frame(VIEWPORT);
    let mut diagnostics: Vec<String> = doc
        .diagnostics()
        .iter()
        .chain(&frame.diagnostics)
        .filter(|d| matches!(d.severity, Severity::Warning | Severity::Error))
        .map(|d| format!("{}: {}", d.code, d.message))
        .collect();
    diagnostics.sort();
    diagnostics.dedup();
    let mut renderer = Renderer::new();
    renderer.set_backdrop(Color::WHITE);
    renderer.set_view((VIEWPORT.width as u32, VIEWPORT.height as u32), (0.0, 0.0));
    let list = crate::ahem::whole(&frame.display_list, doc.engine_mut());
    let image = renderer.render(&list, doc.engine_mut(), None).clone();
    let mut told = String::new();
    if how {
        told = doc.dump(&frame);
        for cmd in &list.cmds {
            let _ = write!(told, "\n{cmd:?}");
        }
    }
    Ok(Drawn {
        image,
        said: diagnostics,
        how: told,
    })
}

/// How many pixels of two pictures differ, and by how much at most.
fn differ(a: &Image, b: &Image) -> (usize, u32) {
    if (a.width, a.height) != (b.width, b.height) {
        return (usize::MAX, 255);
    }
    let mut pixels = 0;
    let mut most = 0;
    for (p, q) in (a.pixels.as_chunks::<4>().0.iter()).zip(b.pixels.as_chunks::<4>().0) {
        let d = (0..4).map(|c| u32::from(p[c].abs_diff(q[c]))).max().unwrap_or(0);
        pixels += usize::from(d > 0);
        most = most.max(d);
    }
    (pixels, most)
}

/// Where a test's pictures go, and those of which tests.
#[derive(Clone, Debug)]
struct Save {
    dir: PathBuf,
    /// Those of tests that pass, too.
    all: bool,
}

/// Runs one test: it must look like one of its `match`es, if it has any, and like none of its `mismatch`es.
fn run_test(root: &Path, test: &Test, fonts: &Fonts, save: Option<&Save>) -> Result<Run, String> {
    let drawn = draw(root, &test.path, fonts, save.is_some())?;
    let image = drawn.image;
    let mut run = Run {
        outcome: Outcome::Pass,
        pixels: 0,
        difference: 0,
        reference: String::new(),
        note: String::new(),
        diagnostics: drawn.said,
        reference_diagnostics: Vec::new(),
    };
    let mut best: Option<(bool, usize, u32, String, Drawn)> = None;
    for r in &test.references {
        let mut other = draw(root, &r.path, fonts, save.is_some())?;
        run.reference_diagnostics.append(&mut other.said);
        let (pixels, difference) = differ(&image, &other.image);
        let limit = (test.fuzzy.iter())
            .find(|(p, _)| p.as_ref() == Some(&r.path))
            .or_else(|| test.fuzzy.iter().find(|(p, _)| p.is_none()))
            .map_or(Fuzzy::default(), |(_, f)| *f);
        let same = pixels == 0 || (pixels <= limit.pixels && difference <= limit.difference);
        if !r.matches {
            if same {
                run.outcome = Outcome::Fail;
                run.reference.clone_from(&r.path);
                run.note = "looks like the page it mustn't".into();
                return Ok(run);
            }
            continue;
        }
        if best.as_ref().is_none_or(|b| (same, b.1) > (b.0, pixels)) {
            best = Some((same, pixels, difference, r.path.clone(), other));
        }
    }
    run.reference_diagnostics.sort();
    run.reference_diagnostics.dedup();
    if let Some((same, pixels, difference, path, other)) = best {
        (run.pixels, run.difference, run.reference) = (pixels, difference, path);
        if !same {
            run.outcome = if difference <= NEAR {
                Outcome::Near
            } else {
                Outcome::Fail
            };
        }
        if let Some(Save { dir, .. }) = save.filter(|s| s.all || !same) {
            let name = test.path.replace('/', "__");
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            crate::lottie::write_png(&dir.join(format!("{name}.test.png")), &image)?;
            crate::lottie::write_png(&dir.join(format!("{name}.ref.png")), &other.image)?;
            for (page, how) in [("test", &drawn.how), ("ref", &other.how)] {
                std::fs::write(dir.join(format!("{name}.{page}.txt")), how).map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(run)
}

fn failed(outcome: Outcome, note: String) -> Run {
    Run {
        outcome,
        pixels: 0,
        difference: 0,
        reference: String::new(),
        note,
        diagnostics: Vec::new(),
        reference_diagnostics: Vec::new(),
    }
}

/// Runs `tests` on every core. A test that takes longer than [`PATIENCE`] is left running, on a thread no longer waited
/// for, and another thread takes its place.
fn run_all(root: &Path, tests: &Arc<Vec<Test>>, save: Option<&Save>) -> Result<Vec<Run>, String> {
    let fonts = Arc::new(Fonts::load()?);
    let next = Arc::new(AtomicUsize::new(0));
    let under_way: Arc<Mutex<BTreeMap<usize, Instant>>> = Arc::default();
    let (send, results) = mpsc::channel::<(usize, Run)>();
    let start = || {
        let (tests, next, under_way, send, fonts) = (
            tests.clone(),
            next.clone(),
            under_way.clone(),
            send.clone(),
            fonts.clone(),
        );
        let (root, save) = (root.to_path_buf(), save.cloned());
        let work = move || {
            loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(test) = tests.get(i) else { return };
                under_way
                    .lock()
                    .expect("no thread panics holding it")
                    .insert(i, Instant::now());
                let run = panic::catch_unwind(AssertUnwindSafe(|| run_test(&root, test, &fonts, save.as_ref())))
                    .unwrap_or_else(|p| Ok(failed(Outcome::Crash, crate::panic_message(&p))))
                    .unwrap_or_else(|e| failed(Outcome::Fail, e));
                // Given up on meanwhile: another thread has taken this one's place.
                let waited = under_way
                    .lock()
                    .expect("no thread panics holding it")
                    .remove(&i)
                    .is_some();
                if !waited || send.send((i, run)).is_err() {
                    return;
                }
            }
        };
        std::thread::Builder::new().stack_size(64 << 20).spawn(work).map(drop)
    };
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    for _ in 0..threads {
        start().map_err(|e| e.to_string())?;
    }
    let mut runs: Vec<Option<Run>> = vec![None; tests.len()];
    let mut left = tests.len();
    while left > 0 {
        if let Ok((i, run)) = results.recv_timeout(Duration::from_secs(1)) {
            runs[i] = Some(run);
            left -= 1;
        }
        let mut late = Vec::new();
        under_way
            .lock()
            .expect("no thread panics holding it")
            .retain(|&i, since| {
                let wait = since.elapsed() < PATIENCE;
                if !wait {
                    late.push(i);
                }
                wait
            });
        for i in late {
            runs[i] = Some(failed(Outcome::Timeout, String::new()));
            left -= 1;
            start().map_err(|e| e.to_string())?;
        }
    }
    Ok(runs.into_iter().map(|r| r.expect("every test ran")).collect())
}

fn results_json(tests: &[Test], runs: &[Run]) -> String {
    let list = |all: &[String]| all.iter().map(|d| json::string(d)).collect::<Vec<_>>().join(",");
    let mut out = String::from("[\n");
    for (i, (t, r)) in tests.iter().zip(runs).enumerate() {
        let _ = write!(
            out,
            "{}{{\"test\":{},\"outcome\":\"{}\",\"pixels\":{},\"difference\":{},\"reference\":{},\"note\":{},\"said\":[{}],\
             \"said_of_reference\":[{}]}}",
            if i > 0 { ",\n" } else { "" },
            json::string(&t.path),
            r.outcome.name(),
            r.pixels,
            r.difference,
            json::string(&r.reference),
            json::string(&r.note),
            list(&r.diagnostics),
            list(&r.reference_diagnostics),
        );
    }
    out.push_str("\n]\n");
    out
}

/// The counts of a whole run as JSON, for the site's report and the README's badge: the tests' commit, how many there
/// are and how many pass, and the same for each part of CSS (a directory of the tests), the largest first.
fn standard_json(revision: &str, groups: &BTreeMap<&str, BTreeMap<Outcome, usize>>) -> String {
    let count = |n: &BTreeMap<Outcome, usize>| (n.values().sum::<usize>(), n.get(&Outcome::Pass).copied().unwrap_or(0));
    let (tests, pass) = groups.get(ALL).map(count).unwrap_or_default();
    let mut parts: Vec<_> = (groups.iter())
        .filter(|(g, _)| **g != ALL)
        .map(|(g, n)| (*g, count(n)))
        .collect();
    parts.sort_by_key(|&(_, (tests, _))| std::cmp::Reverse(tests));
    let parts: Vec<String> = (parts.iter())
        .map(|(g, (tests, pass))| format!("{{\"name\":{},\"tests\":{tests},\"pass\":{pass}}}", json::string(g)))
        .collect();
    format!(
        "{{\"revision\":{},\"tests\":{tests},\"pass\":{pass},\"parts\":[{}]}}\n",
        json::string(revision),
        parts.join(",")
    )
}

/// The tests that `passing.txt` lists, or none when there's no such file.
fn passing_list(home: &Path) -> BTreeSet<String> {
    let list = std::fs::read_to_string(home.join("passing.txt")).unwrap_or_default();
    let tests = list.lines().map(str::trim);
    tests
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_string)
        .collect()
}

fn write_passing_list(home: &Path, tests: &BTreeSet<&str>) -> std::io::Result<()> {
    let mut text = String::from(
        "# web-platform-tests that Ruin passes, at the commit in revision.txt; written by\n\
         # `cargo run -p ruin-conform --release -- --wpt <checkout> --bless`.\n",
    );
    for t in tests {
        text.push_str(t);
        text.push('\n');
    }
    std::fs::write(home.join("passing.txt"), text)
}

/// What to run, and what to do with the results: see [`main`].
#[derive(Default)]
struct Args {
    root: Option<PathBuf>,
    filter: Option<String>,
    list: Option<PathBuf>,
    report: Option<PathBuf>,
    summary: Option<PathBuf>,
    images: bool,
    bless: bool,
}

impl Args {
    fn read(mut args: impl Iterator<Item = String>) -> Result<Args, String> {
        let mut all = Args::default();
        while let Some(a) = args.next() {
            let mut value = || args.next().ok_or_else(|| format!("{a} needs a value"));
            match a.as_str() {
                "--filter" => all.filter = Some(value()?),
                "--list" => all.list = Some(value()?.into()),
                "--report" => all.report = Some(value()?.into()),
                "--summary" => all.summary = Some(value()?.into()),
                "--images" => all.images = true,
                "--bless" => all.bless = true,
                _ if all.root.is_none() && !a.starts_with("--") => all.root = Some(a.into()),
                _ => return Err(format!("unknown argument {a:?} (try --help)")),
            }
        }
        if all.bless && (all.filter.is_some() || all.list.is_some()) {
            return Err("--bless lists what passes of every test: leave out --filter and --list".into());
        }
        Ok(all)
    }
}

/// `ruin-conform --wpt <checkout> [--filter <text>] [--list <file>] [--report <dir>] [--images] [--summary <file>]
/// [--bless]`: runs the tests in a checkout of web-platform-tests, prints how many pass by directory, and writes
/// `wpt.json`, with each test's outcome and what Ruin said of it, to `target/wpt` or the directory `--report` names. A run
/// of every test writes `standard.json` there too, the counts that `ruin-conform --standard` puts in the site's report.
///
/// `--filter` runs the tests with a text in their path, and `--list` those a file lists, one a line. `--images` keeps
/// pictures of the tests that fail and of their references, or of every test with one of those two, each beside a text of
/// its boxes and what draws them. `--summary` appends the table, in Markdown, to a file. `--bless` writes what passes to `wpt/passing.txt`; without it, the run fails when
/// a test listed there doesn't pass.
pub fn main(args: impl Iterator<Item = String>) -> ExitCode {
    match run(args) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: impl Iterator<Item = String>) -> Result<ExitCode, String> {
    let args = Args::read(args)?;
    let revision = REVISION.trim();
    let root = args
        .root
        .ok_or_else(|| format!("--wpt needs a checkout of https://github.com/web-platform-tests/wpt at {revision}"))?;
    if !root.join("css").is_dir() {
        return Err(format!("{} has no css directory", root.display()));
    }
    let home = crate::home().join("wpt");
    let report = args.report.unwrap_or_else(|| crate::home().join("../target/wpt"));
    let list = args.list.as_ref().map(std::fs::read_to_string).transpose();
    let list = list.map_err(|e| format!("--list: {e}"))?;
    let list: Option<BTreeSet<&str>> = list.as_ref().map(|l| l.lines().map(str::trim).collect());
    let some = args.filter.is_some() || list.is_some();
    let taken = |path: &str| {
        args.filter.as_ref().is_none_or(|f| path.contains(f)) && list.as_ref().is_none_or(|l| l.contains(path))
    };
    let (tests, left) = load(&root, taken);
    println!("{} tests; not taken:", tests.len());
    for (why, n) in &left {
        println!("  {n:>6}  {why}");
    }
    let tests = Arc::new(tests);
    let hook = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));
    let start = Instant::now();
    let save = args.images.then(|| Save {
        dir: report.join("images"),
        all: some,
    });
    let runs = run_all(&root, &tests, save.as_ref());
    panic::set_hook(hook);
    let runs = runs?;

    let mut groups: BTreeMap<&str, BTreeMap<Outcome, usize>> = BTreeMap::new();
    for (t, r) in tests.iter().zip(&runs) {
        let group = t.path.split('/').nth(1).unwrap_or_default();
        for g in [group, ALL] {
            *groups.entry(g).or_default().entry(r.outcome).or_default() += 1;
        }
    }
    println!("\n{:.0}s", start.elapsed().as_secs_f64());
    let names = Outcome::ALL.map(Outcome::name);
    println!("{:<28} {}", "", names.map(|n| format!("{n:>7}")).join(" "));
    let mut table = format!("| | {} |\n|---|{}\n", names.join(" | "), "--:|".repeat(names.len()));
    for (g, n) in &groups {
        let counts = Outcome::ALL.map(|o| n.get(&o).copied().unwrap_or(0));
        println!("{g:<28} {}", counts.map(|c| format!("{c:>7}")).join(" "));
        let _ = writeln!(table, "| {g} | {} |", counts.map(|c| c.to_string()).join(" | "));
    }
    let file = report.join("wpt.json");
    std::fs::create_dir_all(&report)
        .and_then(|_| std::fs::write(&file, results_json(&tests, &runs)))
        .map_err(|e| format!("can't write {}: {e}", file.display()))?;
    if !some {
        let file = report.join("standard.json");
        std::fs::write(&file, standard_json(revision, &groups))
            .map_err(|e| format!("can't write {}: {e}", file.display()))?;
    }
    println!("\nResults: {}", file.display());

    let mut passing = BTreeSet::new();
    let mut others = BTreeSet::new();
    for (t, r) in tests.iter().zip(&runs) {
        let to = if r.outcome == Outcome::Pass {
            &mut passing
        } else {
            &mut others
        };
        to.insert(t.path.as_str());
    }
    let listed = passing_list(&home);
    let lost: Vec<&str> = if args.bless {
        write_passing_list(&home, &passing).map_err(|e| format!("can't write passing.txt: {e}"))?;
        println!("Listed {} passing tests in conform/wpt/passing.txt", passing.len());
        Vec::new()
    } else {
        // One that isn't there any more counts, when every test was asked for.
        let gone = |t: &str| !some && !passing.contains(t);
        let listed = listed.iter().map(String::as_str);
        listed.filter(|t| others.contains(t) || gone(t)).collect()
    };
    if let Some(path) = &args.summary {
        let mut md = format!(
            "## web-platform-tests\n\nRuin passes {} of the {} CSS tests that need no JavaScript, at \
             [{}](https://github.com/web-platform-tests/wpt/tree/{revision}).\n\n{table}",
            passing.len(),
            tests.len(),
            &revision[..10],
        );
        if !lost.is_empty() {
            let _ = write!(
                md,
                "\nPassed before:\n\n{}",
                lost.iter().map(|t| format!("- {t}\n")).collect::<String>()
            );
        }
        let mut file = std::fs::OpenOptions::new().create(true).append(true).open(path);
        let written = file.as_mut().map(|f| f.write_all(md.as_bytes()));
        if !matches!(written, Ok(Ok(()))) {
            return Err(format!("can't write {}", path.display()));
        }
    }
    // Threads left in a test that never ends go with the process.
    if lost.is_empty() {
        let more = passing.iter().filter(|t| !listed.contains(**t)).count();
        if more > 0 && !args.bless {
            println!("{more} more tests pass than wpt/passing.txt lists: --bless to list them");
        }
        return Ok(ExitCode::SUCCESS);
    }
    eprintln!("\n{} tests in wpt/passing.txt don't pass now:", lost.len());
    for t in lost {
        eprintln!("  {t}");
    }
    Ok(ExitCode::FAILURE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arguments_read() {
        let read = |a: &str| Args::read(a.split_whitespace().map(str::to_string));
        let all = read("wpt --filter css-color --images").unwrap();
        assert_eq!((all.root, all.filter), (Some("wpt".into()), Some("css-color".into())));
        assert!(all.images && !all.bless);
        for wrong in ["wpt --filter", "wpt more", "--what", "wpt --bless --filter css-color"] {
            assert!(read(wrong).is_err(), "{wrong}");
        }
    }

    #[test]
    fn a_tests_head_says_what_it_must_look_like() {
        let html = r#"<!-- <link rel=match href=no.html> --><link rel="help" href="x">
            <LINK REL='match' HREF='../reference/ok.html#top'><link rel=mismatch href=/css/not.html>"#;
        let found = references("css/a/b/test.html", html);
        let want = [("css/a/reference/ok.html", true), ("css/not.html", false)];
        assert_eq!(found.len(), 2);
        for (r, (path, matches)) in found.iter().zip(want) {
            assert_eq!((r.path.as_str(), r.matches), (path, matches));
        }
        assert_eq!(resolve("css/a.html", "http://www.w3.org/"), None);
    }

    #[test]
    fn a_tests_tolerance_reads_either_way() {
        let f = |difference, pixels| Fuzzy { difference, pixels };
        assert_eq!(fuzzy("0-2;0-300"), Some((None, f(2, 300))));
        assert_eq!(fuzzy("maxDifference=10;totalPixels=0-5"), Some((None, f(10, 5))));
        assert_eq!(fuzzy("totalPixels=7;maxDifference=1-3"), Some((None, f(3, 7))));
        assert_eq!(fuzzy("a-ref.html:0-1;0-9"), Some((Some("a-ref.html"), f(1, 9))));
    }

    #[test]
    fn the_tests_font_goes_a_quarter_under_its_line() {
        let mut doc = Document::from_html("t", "<div id=a>x</div><div id=b style='font-size: 20px'>x</div>");
        doc.set_stylesheet_with_origin("browser", BROWSER_CSS, Origin::User);
        Fonts::load().unwrap().add_to(&mut doc);
        let frame = doc.frame(VIEWPORT);
        for (id, height) in [("a", 19.0), ("b", 23.75)] {
            let node = doc.element_by_id(id).unwrap();
            assert_eq!(frame.layout.box_of(node).unwrap().rect.h, height);
        }
    }

    #[test]
    fn monospaced_text_is_as_wide_as_its_count_of_ch() {
        let html = "<style>div { font-family: monospace; width: 7ch } b { font-weight: 400 }</style>
            <div id=a></div><p><b id=b style='display: inline-block; font-family: monospace'>AVi. To</b></p>";
        let mut doc = Document::from_html("t", html);
        doc.set_stylesheet_with_origin("browser", BROWSER_CSS, Origin::User);
        Fonts::load().unwrap().add_to(&mut doc);
        let frame = doc.frame(VIEWPORT);
        for id in ["a", "b"] {
            let node = doc.element_by_id(id).unwrap();
            assert_eq!(frame.layout.box_of(node).unwrap().rect.w, 63.0, "{id}");
        }
    }

    #[test]
    fn a_whole_runs_counts_are_json() {
        let grid = BTreeMap::from([(Outcome::Pass, 1), (Outcome::Near, 2)]);
        let text = BTreeMap::from([(Outcome::Pass, 3), (Outcome::Fail, 4)]);
        let all = BTreeMap::from([(Outcome::Pass, 4), (Outcome::Near, 2), (Outcome::Fail, 4)]);
        let groups = BTreeMap::from([(ALL, all), ("css-grid", grid), ("css-text", text)]);
        assert_eq!(
            standard_json("abc", &groups),
            "{\"revision\":\"abc\",\"tests\":10,\"pass\":4,\"parts\":[{\"name\":\"css-text\",\"tests\":7,\"pass\":3},\
             {\"name\":\"css-grid\",\"tests\":3,\"pass\":1}]}\n"
        );
    }

    #[test]
    fn xhtml_reads_as_html() {
        let xml = "<?xml version=\"1.0\"?><style><![CDATA[a > b {}]]></style><div title=\"a>b\"/><br/><p>x</p>";
        assert_eq!(
            html_of_xhtml(xml),
            "<style>a > b {}</style><div title=\"a>b\"></div><br/><p>x</p>"
        );
        assert_eq!(
            html_of_xhtml("<svg:svg xmlns:svg=\"s\"><svg:rect x=\"0\"/></svg:svg>"),
            "<svg xmlns:svg=\"s\"><rect x=\"0\"></rect></svg>"
        );
        // The text of a sheet is an XML element's, and an HTML comment's marks in a CDATA section are the sheet's own.
        assert_eq!(
            html_of_xhtml("<style>a &gt; b { content: '&#x212a;&#65;&no' } <!-- c {} --></style>"),
            "<style>a > b { content: '\u{212a}A&no' } </style>"
        );
        let hidden = html_of_xhtml("<style><![CDATA[<!-- a {} -->\n<!--]]></style><body><p>x</p></body>");
        assert_eq!(hidden, "<style><!-- a {} -->\n<!--</style><body><p>x</p></body>");
        assert_eq!(with_body(&hidden), hidden);
        assert_eq!(
            html_of_xhtml("<p lang=\"a\" xml:lang=\"b\">"),
            "<p data-lang=\"a\" lang=\"b\">"
        );
        assert_eq!(
            html_of_xhtml("<pre>\nx</pre><pre>x</pre>"),
            "<pre>\n\nx</pre><pre>x</pre>"
        );
    }

    #[test]
    fn a_files_address_is_decoded() {
        assert_eq!(percent_decoded("%27a%20b%.png%4"), "'a b%.png%4");
        assert_eq!(in_address("data:text/css,p%7B%7D#x"), Some(Ok(b"p{}".to_vec())));
        assert_eq!(in_address("a.css"), None);
    }

    #[test]
    fn a_page_without_a_body_tag_gets_one() {
        let page = "<!DOCTYPE html>\n<!-- a > b --><title>t</title><style>p > b {}</style >\n<p>x</p>";
        assert_eq!(
            with_body(page),
            "<!DOCTYPE html>\n<!-- a > b --><title>t</title><style>p > b {}</style >\n<body><p>x</p>"
        );
        assert_eq!(with_body("<head></head>x"), "<head></head><body>x");
        let page = "<link title='w > max' rel=x><meta content=\"it's a > b\">";
        assert_eq!(with_body(&format!("{page}<p>x")), format!("{page}<body><p>x"));
        assert_eq!(with_body("<BODY class=a>x"), "<BODY class=a>x");
        assert_eq!(with_body("<meta content='a > b'>x"), "<meta content='a > b'><body>x");
        // And its root and head, after the doctype and what's said before it.
        for (page, full) in [
            (
                "<!DOCTYPE html>\n<!-- a > b --> <p>x",
                "<!DOCTYPE html>\n<!-- a > b --><html><head> </head><body><p>x",
            ),
            ("<title>t</title>x", "<html><head><title>t</title></head><body>x"),
            (
                "<!doctype html><HTML lang=en><body>x",
                "<!doctype html><HTML lang=en><head></head><body>x",
            ),
            ("<html><head></head><body>x", "<html><head></head><body>x"),
            ("", "<html><head></head><body>"),
        ] {
            assert_eq!(with_root_and_body(page), full);
        }
    }

    #[test]
    fn pages_that_need_a_browser_are_known() {
        assert_eq!(needs("<div>onload</div><!-- <script></script> -->"), None);
        assert_eq!(needs("<script src=x></script>"), Some("script"));
        assert_eq!(needs("<iframe src=x>"), Some("another page in it"));
    }
}
