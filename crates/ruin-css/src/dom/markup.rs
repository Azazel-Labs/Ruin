//! The markup parser: HTML-shaped, but strict.
//!
//! Tags and attribute names are lowercase, every element that isn't void is closed, attribute values are quoted.
//! Where HTML would repair a mistake into a different tree, Ruin reports it at the place it happened and keeps
//! going with the most likely reading, so one typo yields one diagnostic.

use std::borrow::Cow;
use std::sync::Arc;

use crate::dom::atom::{Atom, Atoms};
use crate::dom::diag::{Diagnostic, SourceId, Span, suggest};
use crate::dom::tree::{Attr, Element, Namespace, NodeId, NodeKind, Tree};
use crate::hash::SmallString;

/// Whether Ruin does what a name means yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Supported,
    /// Accepted and kept in the tree, but without its behavior until the named milestone.
    Planned(&'static str),
}

/// HTML and SVG elements Ruin doesn't support that are spelled like ones it does: not typos of them.
const NOT_TYPOS: &[&str] = &["dir", "filter", "mpath", "noscript", "tt"];

/// Elements without content or an end tag.
const VOID: &[&str] = &["br", "col", "hr", "img", "input", "link", "meta", "wbr"];

/// Whether elements `tag` never have content (`br`, `img`, `input` and the like), so markup gives them no end tag.
pub fn is_void(tag: &str) -> bool {
    VOID.contains(&tag)
}

/// Elements whose end tag HTML lets a page leave out: the next of their kind, or their parent's end, closes them.
/// Ruin reads them as HTML does and warns.
const OPTIONAL_END: &[&str] = &[
    "li", "option", "optgroup", "dt", "dd", "caption", "colgroup", "thead", "tbody", "tfoot", "tr", "td", "th", "p",
    "rt", "rp", "rb",
];

/// Start tags that close an open `<p>` in HTML: block-level elements, which a paragraph can't hold.
const CLOSES_P: &[&str] = &[
    "address",
    "article",
    "aside",
    "blockquote",
    "details",
    "dialog",
    "div",
    "dl",
    "fieldset",
    "figcaption",
    "figure",
    "footer",
    "form",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "header",
    "hr",
    "main",
    "menu",
    "nav",
    "ol",
    "p",
    "pre",
    "section",
    "table",
    "ul",
];

/// Whether a `<start>` tag closes `open` when that's the innermost open element, as HTML has it: `<li>a<li>b`
/// is two items, not one inside the other.
fn start_closes(open: &str, start: &str) -> bool {
    match open {
        "li" => start == "li",
        "option" => matches!(start, "option" | "optgroup"),
        "optgroup" => start == "optgroup",
        "dt" | "dd" => matches!(start, "dt" | "dd"),
        "caption" | "colgroup" => {
            matches!(
                start,
                "caption" | "colgroup" | "thead" | "tbody" | "tfoot" | "tr" | "td" | "th"
            ) || (open, start) == ("caption", "col")
        }
        "thead" | "tbody" | "tfoot" => matches!(start, "thead" | "tbody" | "tfoot"),
        "tr" => matches!(start, "tr" | "thead" | "tbody" | "tfoot"),
        "td" | "th" => matches!(start, "td" | "th" | "tr" | "thead" | "tbody" | "tfoot"),
        "p" => CLOSES_P.contains(&start),
        "rt" | "rp" | "rb" => matches!(start, "rt" | "rp" | "rb"),
        _ => false,
    }
}

#[path = "markup/attributes.rs"]
mod attributes;
mod bindings;
mod built;
mod checks;
mod components;
mod cooked;
mod elements;

pub use attributes::{ARIA_ROLES, ATTRIBUTES, PLANNED_ARIA};
#[doc(hidden)]
pub use bindings::{binding_name, find_old_braces, old_binding, old_braces};
#[doc(hidden)]
pub use built::BUILT;
pub use checks::{
    Problem, attribute_problems, duplicate_attribute, element_problem, is_known_attribute, is_known_on,
    unknown_attribute,
};
pub use elements::{ELEMENTS, ElementSpec};

/// SVG's mixed-case names, accepted as written and kept lowercase.
const SVG_CASE: &[&str] = &[
    "viewBox",
    "preserveAspectRatio",
    "linearGradient",
    "radialGradient",
    "patternUnits",
    "patternContentUnits",
    "patternTransform",
    "gradientUnits",
    "gradientTransform",
    "spreadMethod",
    "clipPath",
    "clipPathUnits",
    "maskUnits",
    "maskContentUnits",
    "pathLength",
    "markerWidth",
    "markerHeight",
    "markerUnits",
    "refX",
    "refY",
];

/// A `<style>` element's text, parsed as a style sheet by the caller.
#[derive(Clone, Debug)]
pub struct StyleBlock {
    pub node: NodeId,
    pub text: String,
    /// Byte offset of the text in the page, so the sheet's diagnostics point into the page.
    pub offset: u32,
}

/// A `<link rel="stylesheet" href="...">`.
#[derive(Clone, Debug)]
pub struct StyleLink {
    pub node: NodeId,
    pub href: String,
    pub span: Span,
    /// How many `<style>` blocks preceded it when parsed. Use `node` and current tree order after edits.
    pub after_blocks: usize,
}

/// What [`parse`] makes of a page.
#[derive(Clone, Debug)]
pub struct Markup {
    pub tree: Tree,
    pub style_blocks: Vec<StyleBlock>,
    pub style_links: Vec<StyleLink>,
    pub diagnostics: Vec<Diagnostic>,
    /// What the parser made of each tag name it read, by atom: a name it never read as a tag was never asked of.
    tags: Vec<Known>,
    /// Likewise of each attribute name.
    attributes: Vec<Known>,
}

impl Markup {
    /// Whether the page has a start tag named `tag` (though error recovery may have left that element out of the
    /// tree): a page without one needs no search for it.
    pub fn read_tag(&self, tag: Atom) -> bool {
        self.tags.get(tag.index()).is_some_and(|k| *k != Known::NotAsked)
    }

    /// Whether a start tag in the page has an attribute named `name`: a page without one needs no search for it.
    pub fn read_attribute(&self, name: Atom) -> bool {
        self.attributes.get(name.index()).is_some_and(|k| *k != Known::NotAsked)
    }
}

pub fn element_spec(name: &str) -> Option<&'static ElementSpec> {
    ELEMENTS.iter().find(|e| e.name == name)
}

/// Parses a page into a tree under a [`NodeKind::Document`] root.
pub fn parse(source: SourceId, text: &str, atoms: &mut Atoms) -> Markup {
    parse_in(source, text, atoms, Namespace::Html)
}

/// Parses a fragment using the parent's child namespace. Element/attribute names retain Ruin's lowercase
/// convention; this does not enable XML syntax or CSS namespace selectors.
pub fn parse_in(source: SourceId, text: &str, atoms: &mut Atoms, context: Namespace) -> Markup {
    let mut p = Parser {
        src: source,
        context,
        text,
        bytes: text.as_bytes(),
        pos: 0,
        atoms,
        // A page has about a node per `<`: an element's start and end tags count it and the text beside it.
        tree: Tree::with_capacity(text.bytes().filter(|&b| b == b'<').count() + 1),
        stack: Vec::new(),
        out_styles: Vec::new(),
        out_links: Vec::new(),
        diags: Vec::new(),
        specs: Vec::new(),
        attributes: Vec::new(),
    };
    p.run();
    // The guess counts end tags too: what it made room for past the page's nodes is given back.
    p.tree.shrink_to_fit();
    Markup {
        tree: p.tree,
        style_blocks: p.out_styles,
        style_links: p.out_links,
        diagnostics: p.diags,
        tags: p.specs,
        attributes: p.attributes,
    }
}

struct Open<'a> {
    node: NodeId,
    name: Cow<'a, str>,
    span: Span,
}

struct Parser<'a> {
    context: Namespace,
    src: SourceId,
    text: &'a str,
    bytes: &'a [u8],
    pos: usize,
    atoms: &'a mut Atoms,
    tree: Tree,
    stack: Vec<Open<'a>>,
    out_styles: Vec<StyleBlock>,
    out_links: Vec<StyleLink>,
    diags: Vec<Diagnostic>,
    /// What [`element_spec`] said of each tag name, by atom, once asked (see [`Parser::spec`]).
    specs: Vec<Known>,
    /// Whether each attribute name is one Ruin knows, by atom, once asked (see [`Parser::known_attribute`]).
    attributes: Vec<Known>,
}

/// What a parser found out about a name, kept by its atom so each distinct name is looked up once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Known {
    NotAsked,
    No,
    /// Yes: for a tag, its place in [`ELEMENTS`].
    Yes(u16),
}

impl<'a> Parser<'a> {
    /// [`element_spec`] of the tag name `name`, interned as `tag`.
    fn spec(&mut self, tag: Atom, name: &str) -> Option<&'static ElementSpec> {
        if self.specs.len() <= tag.index() {
            self.specs.resize(self.atoms.len(), Known::NotAsked);
        }
        let known = match self.specs[tag.index()] {
            Known::NotAsked => {
                let k = ELEMENTS
                    .iter()
                    .position(|e| e.name == name)
                    .map_or(Known::No, |i| Known::Yes(i as u16));
                self.specs[tag.index()] = k;
                k
            }
            k => k,
        };
        match known {
            Known::Yes(i) => Some(&ELEMENTS[usize::from(i)]),
            _ => None,
        }
    }

    /// Whether the attribute name `name`, interned as `atom`, is one Ruin knows (or a `data-` or `on` one).
    fn known_attribute(&mut self, atom: Atom, name: &str) -> bool {
        if self.attributes.len() <= atom.index() {
            self.attributes.resize(self.atoms.len(), Known::NotAsked);
        }
        if self.attributes[atom.index()] == Known::NotAsked {
            self.attributes[atom.index()] = if is_known_attribute(name) {
                Known::Yes(0)
            } else {
                Known::No
            };
        }
        self.attributes[atom.index()] != Known::No
    }

    fn parent(&self) -> NodeId {
        self.stack.last().map_or(self.tree.root(), |o| o.node)
    }

    fn error(&mut self, code: &'static str, span: Span, msg: impl Into<String>) -> &mut Diagnostic {
        self.diags.push(Diagnostic::error(code, self.src, span, msg));
        self.diags.last_mut().unwrap()
    }

    fn warn(&mut self, code: &'static str, span: Span, msg: impl Into<String>) -> &mut Diagnostic {
        self.diags.push(Diagnostic::warning(code, self.src, span, msg));
        self.diags.last_mut().unwrap()
    }

    fn problem(&mut self, p: Problem, name: Span, value: Span) {
        let span = if p.in_value { value } else { name };
        self.warn(p.code, span, p.message).help = Some(p.help);
    }

    fn starts_with(&self, s: &str) -> bool {
        self.bytes[self.pos..].starts_with(s.as_bytes())
    }

    fn run(&mut self) {
        while self.pos < self.bytes.len() {
            if self.bytes[self.pos] == b'<' {
                if self.starts_with("<!--") {
                    self.comment();
                } else if self.starts_with("</") {
                    self.end_tag();
                } else if self.starts_with("<!") {
                    // <!doctype html> and the like.
                    match self.text[self.pos..].find('>') {
                        Some(i) => self.pos += i + 1,
                        None => self.pos = self.bytes.len(),
                    }
                } else if self.bytes.get(self.pos + 1).is_some_and(|b| b.is_ascii_alphabetic()) {
                    self.start_tag();
                } else {
                    let span = Span::new(self.pos, self.pos + 1);
                    self.error("stray-less-than", span, "`<` that doesn't start a tag").help =
                        Some("write `&lt;` for a literal `<`".into());
                    self.text_run(self.pos + 1);
                }
            } else {
                self.text_run(self.pos + text_end(&self.text[self.pos..]));
            }
        }
        while let Some(open) = self.stack.pop() {
            let name = open.name.clone();
            let help = Some(format!("add `</{name}>` where its content ends"));
            if OPTIONAL_END.contains(&&*name) {
                self.warn(
                    "implied-end-tag",
                    open.span,
                    format!("`<{name}>` is closed by the end of the page"),
                )
                .help = help;
            } else {
                self.error("unclosed-element", open.span, format!("`<{name}>` is never closed"))
                    .help = help;
            }
        }
    }

    fn comment(&mut self) {
        let start = self.pos;
        match self.text[self.pos + 4..].find("-->") {
            Some(i) => self.pos += 4 + i + 3,
            None => {
                self.pos = self.bytes.len();
                self.error(
                    "unclosed-comment",
                    Span::new(start, start + 4),
                    "comment is never closed",
                )
                .help = Some("end it with `-->`".into());
            }
        }
    }

    /// Text from `pos` to `end`, with character references decoded.
    fn text_run(&mut self, end: usize) {
        let start = self.pos;
        let raw = &self.text[start..end];
        if let Some(i) = find_old_braces(raw) {
            let tail = &raw[i..];
            let len = tail.find("}}").map_or(2, |j| j + 2);
            self.error("old-binding", Span::new(start + i, start + i + len), old_braces(tail))
                .help = Some("run `ruin upgrade` to update the page".into());
        }
        self.pos = end;
        let mut decoded = self.decode(raw, start);
        let parent = self.parent();
        // HTML ignores one newline token immediately after <pre>, including a decoded &#10;.
        // A comment or child tag in between ends that opportunity; later text edits keep their newline.
        if self.tree.node(parent).span.end as usize == start
            && self
                .tree
                .element(parent)
                .is_some_and(|e| self.atoms.name(e.tag) == "pre")
            && decoded.starts_with('\n')
        {
            decoded = decoded[1..].into();
        }
        // Merge with a preceding text node (a stray `<` splits runs).
        if let Some(last) = self.tree.node(parent).last_child()
            && let NodeKind::Text(t) = &mut self.tree.get_mut(last).unwrap().kind
        {
            t.push_str(&decoded);
            self.tree.get_mut(last).expect("preceding text").span.end = end as u32;
            return;
        }
        let node = self.tree.create(NodeKind::Text(decoded), Span::new(start, end));
        self.tree.get_mut(node).expect("new markup node").source = Some(self.src);
        self.tree.append(parent, node);
    }

    fn decode(&mut self, raw: &str, base: usize) -> SmallString {
        if !raw.contains(['&', '\r']) {
            return raw.into();
        }
        let mut out = String::with_capacity(raw.len());
        let mut rest = raw;
        let mut off = base;
        while let Some(i) = rest.find('&') {
            append_normalized(&mut out, &rest[..i]);
            off += i;
            rest = &rest[i..];
            let end = rest[1..]
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '#'))
                .map(|e| e + 1)
                .unwrap_or(rest.len());
            let name = &rest[1..end];
            let has_semi = rest[end..].starts_with(';');
            match has_semi && decode_entity(name, &mut out) {
                true => {
                    rest = &rest[end + 1..];
                    off += end + 1;
                }
                false => {
                    if !name.is_empty() {
                        let span = Span::new(off, off + end + usize::from(has_semi));
                        let msg = if has_semi {
                            format!("unknown character reference `&{name};`")
                        } else {
                            format!("character reference `&{name}` without a `;`")
                        };
                        self.warn("bad-character-reference", span, msg).help =
                            Some("write `&amp;` for a literal `&`".into());
                    }
                    out.push('&');
                    rest = &rest[1..];
                    off += 1;
                }
            }
        }
        append_normalized(&mut out, rest);
        out.into()
    }

    fn name_at(&self, mut i: usize) -> usize {
        while i < self.bytes.len()
            && matches!(self.bytes[i], b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b':' | b'.' | b'@')
        {
            i += 1;
        }
        i
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn lowercase_name(&mut self, start: usize, end: usize, what: &str) -> Cow<'a, str> {
        let text = self.text;
        let raw = &text[start..end];
        // Every SVG name has a capital.
        if !raw.bytes().any(|b| b.is_ascii_uppercase()) {
            return Cow::Borrowed(raw);
        }
        if SVG_CASE.contains(&raw) {
            return Cow::Owned(raw.to_ascii_lowercase());
        }
        {
            let lower = raw.to_ascii_lowercase();
            self.warn(
                "uppercase-name",
                Span::new(start, end),
                format!("{what} `{raw}` isn't lowercase"),
            )
            .help = Some(format!("write `{lower}`"));
            Cow::Owned(lower)
        }
    }

    fn start_tag(&mut self) {
        let tag_start = self.pos;
        let name_end = self.name_at(self.pos + 1);
        let name = self.lowercase_name(self.pos + 1, name_end, "tag name");
        let name_span = Span::new(self.pos + 1, name_end);
        self.pos = name_end;

        let tag = self.atoms.intern(&name);
        let spec = self.spec(tag, &name);
        if let Some(p) = checks::element_problem_of(&name, spec) {
            self.problem(p, name_span, name_span);
        }

        let mut element = Element::new(tag);
        let mut self_closing = false;
        loop {
            self.skip_ws();
            if self.pos >= self.bytes.len() {
                self.error(
                    "unclosed-tag",
                    Span::new(tag_start, name_end),
                    format!("`<{name}` has no `>`"),
                );
                return;
            }
            match self.bytes[self.pos] {
                b'>' => {
                    self.pos += 1;
                    break;
                }
                b'/' if self.bytes.get(self.pos + 1) == Some(&b'>') => {
                    self.pos += 2;
                    self_closing = true;
                    break;
                }
                _ => {}
            }
            if !self.attribute(&name, &mut element) {
                // Not an attribute: skip a character so we always make progress.
                let c = self.text[self.pos..].chars().next().unwrap();
                let span = Span::new(self.pos, self.pos + c.len_utf8());
                self.error("bad-attribute", span, format!("unexpected `{c}` in a tag"));
                self.pos += c.len_utf8();
            }
        }

        let span = Span::new(tag_start, self.pos);
        // As in HTML: a second `<head>` is left out, and `</head>` is optional, so `<body>` closes the head.
        if name == "head" && self.stack.iter().any(|o| o.name == "head") {
            self.warn("duplicate-head", span, "a page has one `<head>`; this one is left out")
                .help = Some(if self_closing {
                "`<head/>` opens a head; write `</head>` to close one".into()
            } else {
                "remove it".into()
            });
            return;
        }
        if name == "body" && self.stack.last().is_some_and(|o| o.name == "head") {
            self.stack.pop();
        }
        while let Some(open) = self.stack.last()
            && start_closes(&open.name, &name)
        {
            let open = self.stack.pop().expect("an open element");
            let msg = format!("`<{}>` is closed by the `<{name}>` after it", open.name);
            self.warn("implied-end-tag", open.span, msg).help = Some(format!("add `</{}>` before it", open.name));
        }
        let parent = self.parent();
        let context = if self.stack.is_empty() {
            self.context
        } else {
            Namespace::children_of(self.tree.element(parent), self.atoms)
        };
        element.namespace = context.element(&name);
        let node = self.tree.create(NodeKind::Element(element), span);
        self.tree.get_mut(node).expect("new markup node").source = Some(self.src);
        self.tree.append(parent, node);
        match &*name {
            "link" => self.link(node, span),
            "meta" => self.meta(node, span),
            _ => {}
        }

        if is_void(&name) || self_closing {
            return;
        }
        if name == "style" || name == "script" || name == "textarea" {
            self.raw_text(&name, node, span);
            return;
        }
        self.stack.push(Open { node, name, span });
    }

    /// The language that `<meta http-equiv="content-language">` says the page is in, which HTML has go by it where
    /// nothing has a `lang`: only one, and no list of them.
    fn meta(&mut self, node: NodeId, span: Span) {
        let (equiv, content) = (self.atoms.intern("http-equiv"), self.atoms.intern("content"));
        let element = self.tree.element(node).expect("meta element");
        let says = |a| element.attr(a).map(|a| &*a.value);
        let Some(what) = says(equiv) else { return };
        if !what.eq_ignore_ascii_case("content-language") {
            // Every page is UTF-8 here, and the other says which old browser to be.
            if !["content-type", "x-ua-compatible"]
                .iter()
                .any(|w| what.eq_ignore_ascii_case(w))
            {
                let msg = format!("`<meta http-equiv=\"{what}\">` does nothing: the page's app loads it, not Ruin");
                self.warn("unsupported-meta", span, msg);
            }
            return;
        }
        let language = says(content)
            .filter(|c| !c.contains(','))
            .and_then(|c| c.split_ascii_whitespace().next())
            .map(Arc::from);
        match language {
            Some(_) => self.tree.language = language,
            None => {
                self.warn(
                    "unsupported-meta",
                    span,
                    "a page's language is one, such as `content=\"fr\"`",
                )
                .help = Some("write one language, or say each part's with `lang`".into());
            }
        }
    }

    fn link(&mut self, node: NodeId, span: Span) {
        let rel = self.atoms.intern("rel");
        let href = self.atoms.intern("href");
        let element = self.tree.element(node).expect("link element");
        if components::linked(element, rel) {
            if element.attr(href).is_none_or(|h| h.value.trim().is_empty()) {
                self.error("component-link", span, "a component link needs an `href`")
                    .help = Some("write `<link rel=\"components\" href=\"components.html\">`".into());
            }
            return;
        }
        if element.attr(rel).is_some_and(|a| {
            a.value
                .split_ascii_whitespace()
                .any(|v| v.eq_ignore_ascii_case("stylesheet"))
        }) && let Some(h) = element.attr(href)
        {
            self.out_links.push(StyleLink {
                node,
                href: h.value.to_string(),
                span,
                after_blocks: self.out_styles.len(),
            });
        }
    }

    /// The content of `<style>`, `<script>` or `<textarea>` (`node`): text up to the end tag, unparsed. A
    /// textarea's is its text node, with character references decoded and a line break right after the start tag
    /// left out, as in HTML.
    fn raw_text(&mut self, name: &str, node: NodeId, span: Span) {
        let close = format!("</{name}");
        if name == "textarea" {
            let rest = &self.text[self.pos..];
            self.pos += if rest.starts_with("\r\n") {
                2
            } else {
                usize::from(rest.starts_with('\n'))
            };
        }
        let start = self.pos;
        let end = self.text[start..].find(&close).map_or(self.bytes.len(), |i| start + i);
        if name == "style" {
            self.out_styles.push(StyleBlock {
                node,
                text: self.text[start..end].to_string(),
                offset: start as u32,
            });
        } else if name == "textarea" && end > start {
            let text = self.text;
            let decoded = self.decode(&text[start..end], start);
            let t = self.tree.create(NodeKind::Text(decoded), Span::new(start, end));
            self.tree.get_mut(t).expect("new markup node").source = Some(self.src);
            self.tree.append(node, t);
        }
        self.pos = end;
        if end == self.bytes.len() {
            self.error("unclosed-element", span, format!("`<{name}>` is never closed"))
                .help = Some(format!("add `</{name}>`"));
            return;
        }
        match self.text[self.pos..].find('>') {
            Some(i) => self.pos += i + 1,
            None => self.pos = self.bytes.len(),
        }
    }

    /// One attribute at `pos`; false if there isn't one.
    fn attribute(&mut self, tag: &str, element: &mut Element) -> bool {
        let start = self.pos;
        let end = self.name_at(start);
        if end == start {
            return false;
        }
        // HTML has no capitals in names, so selectors, `attr()` and the program find them lowercase. A component's input
        // may be written as its template reads it (showHealth): it's matched whatever its case, so there's nothing to fix.
        let raw = &self.text[start..end];
        let input = raw.strip_prefix("bind:").unwrap_or(raw);
        let name = if raw.bytes().any(|c| c.is_ascii_uppercase())
            && is_custom_element_name(tag)
            && input.starts_with(|c: char| c.is_ascii_lowercase())
            && input.chars().all(|c| c.is_alphanumeric() || c == '_')
            && !is_known_attribute(&raw.to_ascii_lowercase())
        {
            Cow::Owned(raw.to_ascii_lowercase())
        } else {
            self.lowercase_name(start, end, "attribute name")
        };
        let name_span = Span::new(start, end);
        self.pos = end;
        self.skip_ws();
        let (value, value_span) = if self.bytes.get(self.pos) == Some(&b'=') {
            self.pos += 1;
            self.skip_ws();
            match self.bytes.get(self.pos) {
                Some(&q @ (b'"' | b'\'')) => {
                    let vstart = self.pos + 1;
                    match self.text[vstart..].find(q as char) {
                        Some(i) => {
                            self.pos = vstart + i + 1;
                            let raw = &self.text[vstart..vstart + i];
                            (self.decode(raw, vstart), Span::new(vstart, vstart + i))
                        }
                        None => {
                            self.error(
                                "unclosed-attribute",
                                Span::new(self.pos, self.pos + 1),
                                "attribute value is never closed",
                            );
                            self.pos = self.bytes.len();
                            return true;
                        }
                    }
                }
                _ => {
                    let vstart = self.pos;
                    while self.pos < self.bytes.len()
                        && !self.bytes[self.pos].is_ascii_whitespace()
                        && self.bytes[self.pos] != b'>'
                    {
                        self.pos += 1;
                    }
                    let raw = SmallString::from(&self.text[vstart..self.pos]);
                    self.warn(
                        "unquoted-attribute",
                        Span::new(vstart, self.pos),
                        "attribute value isn't quoted",
                    )
                    .help = Some(format!("write {name}=\"{raw}\""));
                    (raw, Span::new(vstart, self.pos))
                }
            }
        } else {
            (SmallString::new(), Span::new(end, end))
        };

        let atom = self.atoms.intern(&name);
        // Asked for every tag's, which notes that the page has it (see [`Markup::read_attribute`]).
        if !self.known_attribute(atom, &name) && !is_known_on(&name, tag) && !is_custom_element_name(tag) {
            self.problem(unknown_attribute(&name, tag), name_span, value_span);
        }
        if element.attr(atom).is_some() {
            self.problem(duplicate_attribute(&name), name_span, value_span);
            return true;
        }
        // As it's written, which nearly all are: a short one of its own is checked each time it's read as text.
        let written = &self.text[value_span.start as usize..value_span.end as usize];
        let given = if value == *written { written } else { value.as_str() };
        if let Some(why) = old_binding(tag, &name, given) {
            self.error("old-binding", name_span, why).help = Some("run `ruin upgrade` to update the page".into());
        } else if let Some(i) = find_old_braces(given) {
            self.error("braces-in-attribute", value_span, old_braces(&given[i..]))
                .help = Some(format!(
                "write `{name}=\"{}\"`",
                given.replace("{{", "{").replace("}}", "}")
            ));
        }
        let bound = given.contains('{') && given.contains('}');
        attribute_problems(&name, given, tag, |p| {
            if !bound || !p.in_value {
                self.problem(p, name_span, value_span);
            }
        });
        match &*name {
            "id" => element.id = Some(self.atoms.intern(given.trim())),
            "class" => element.classes = given.split_ascii_whitespace().map(|c| self.atoms.intern(c)).collect(),
            _ => {}
        }
        element.attrs.push(Attr {
            name: atom,
            value,
            value_span,
        });
        true
    }

    fn end_tag(&mut self) {
        let start = self.pos;
        let name_end = self.name_at(self.pos + 2);
        let name = self.lowercase_name(self.pos + 2, name_end, "tag name");
        self.pos = name_end;
        self.skip_ws();
        if self.bytes.get(self.pos) == Some(&b'>') {
            self.pos += 1;
        } else {
            self.error(
                "unclosed-tag",
                Span::new(start, name_end),
                format!("`</{name}` has no `>`"),
            );
        }
        let span = Span::new(start, self.pos);
        if is_void(&name) {
            self.warn("void-end-tag", span, format!("`<{name}>` has no end tag"))
                .help = Some(format!("remove `</{name}>`"));
            return;
        }
        let Some(depth) = self.stack.iter().rposition(|o| o.name == name) else {
            self.error("stray-end-tag", span, format!("`</{name}>` doesn't close anything"))
                .help = Some("remove it, or add the start tag it was meant to close".into());
            return;
        };
        // Elements opened after the one this closes were left open.
        while self.stack.len() > depth + 1 {
            let open = self.stack.pop().unwrap();
            let help = format!("add `</{}>` before `</{name}>`", open.name);
            if OPTIONAL_END.contains(&&*open.name) {
                let msg = format!("`<{}>` is closed by `</{name}>`", open.name);
                self.warn("implied-end-tag", open.span, msg).help = Some(help);
            } else {
                let msg = format!("`<{}>` is never closed before `</{name}>`", open.name);
                self.error("unclosed-element", open.span, msg).help = Some(help);
            }
        }
        self.stack.pop();
    }
}

/// HTML source CRLF/CR become LF before entity decoding; an escaped CR stays a CR.
fn append_normalized(out: &mut String, raw: &str) {
    if !raw.contains('\r') {
        out.push_str(raw);
        return;
    }
    let mut chars = raw.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\r' {
            out.push('\n');
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
        } else {
            out.push(c);
        }
    }
}

/// Appends what the character reference `&name;` stands for to `out`, or returns false when HTML has no such
/// reference. A number HTML can't use as a character (zero, a surrogate, past the last code point) stands for
/// U+FFFD, and one in 0x80 to 0x9F for the Windows-1252 character there, as browsers read them.
fn decode_entity(name: &str, out: &mut String) -> bool {
    if let Some(num) = name.strip_prefix('#') {
        let code = match num.strip_prefix(['x', 'X']) {
            Some(hex) if !hex.is_empty() && hex.bytes().all(|b| b.is_ascii_hexdigit()) => {
                u32::from_str_radix(hex, 16).unwrap_or(u32::MAX)
            }
            None if !num.is_empty() && num.bytes().all(|b| b.is_ascii_digit()) => num.parse().unwrap_or(u32::MAX),
            _ => return false,
        };
        let c = match code {
            0x80..=0x9f => WINDOWS_1252[code as usize - 0x80],
            _ => char::from_u32(code).filter(|&c| c != '\0').unwrap_or('\u{fffd}'),
        };
        out.push(c);
        return true;
    }
    match crate::dom::entities::ENTITIES.binary_search_by(|(n, _)| n.as_bytes().cmp(name.as_bytes())) {
        Ok(i) => {
            out.push_str(crate::dom::entities::ENTITIES[i].1);
            true
        }
        Err(_) => false,
    }
}

/// What a numeric character reference from 0x80 to 0x9F stands for: Windows-1252's character at that byte, or
/// the C1 control itself where it has none.
const WINDOWS_1252: [char; 32] = [
    '\u{20ac}', '\u{81}', '\u{201a}', '\u{192}', '\u{201e}', '\u{2026}', '\u{2020}', '\u{2021}', '\u{2c6}', '\u{2030}',
    '\u{160}', '\u{2039}', '\u{152}', '\u{8d}', '\u{17d}', '\u{8f}', '\u{90}', '\u{2018}', '\u{2019}', '\u{201c}',
    '\u{201d}', '\u{2022}', '\u{2013}', '\u{2014}', '\u{2dc}', '\u{2122}', '\u{161}', '\u{203a}', '\u{153}', '\u{9d}',
    '\u{17e}', '\u{178}',
];

/// Keep comparisons such as `{if hp < 10}` in one text run. Outside a brace
/// expression the HTML parser still diagnoses a stray less-than sign.
#[doc(hidden)]
pub fn text_end(text: &str) -> usize {
    let mut start = 0;
    while let Some(i) = text[start..].find('<') {
        let lt = start + i;
        let prefix = &text[start..lt];
        if let Some((_, body)) = prefix.rsplit_once('{')
            && !body.contains('}')
            && !body.trim().is_empty()
            && let Some(end) = text[lt..].find(['}', '{'])
            && text.as_bytes()[lt + end] == b'}'
            && !text[lt..lt + end].contains("</")
            && (!text.as_bytes()[lt + 1].is_ascii_alphabetic() || !text[lt..lt + end].contains('>'))
        {
            start = lt + end + 1;
        } else {
            return lt;
        }
    }
    text.len()
}

/// Whether `name` is a valid custom element name (HTML's): a lowercase letter first, a hyphen in it, and not one
/// of the names SVG and MathML had first. Ruin's own `ruin-` boxes aren't. The markup takes such an element, and
/// any attribute on it, without a diagnostic: what it means is the page's, or a definition's.
pub fn is_custom_element_name(name: &str) -> bool {
    const RESERVED: &[&str] = &[
        "annotation-xml",
        "color-profile",
        "font-face",
        "font-face-src",
        "font-face-uri",
        "font-face-format",
        "font-face-name",
        "missing-glyph",
    ];
    name.starts_with(|c: char| c.is_ascii_lowercase())
        && name.contains('-')
        && !name.starts_with("ruin-")
        && !name.bytes().any(|b| b.is_ascii_uppercase())
        && !RESERVED.contains(&name)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
#[path = "markup/whitespace_tests.rs"]
mod whitespace_tests;
