//! The markup parser: HTML-shaped, but strict.
//!
//! Tags and attribute names are lowercase, every element that isn't void is closed, attribute values are quoted.
//! Where HTML would repair a mistake into a different tree, Ruin reports it at the place it happened and keeps
//! going with the most likely reading, so one typo yields one diagnostic.

use std::borrow::Cow;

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

pub struct ElementSpec {
    pub name: &'static str,
    pub meaning: &'static str,
    pub status: Status,
}

const fn el(name: &'static str, meaning: &'static str) -> ElementSpec {
    ElementSpec {
        name,
        meaning,
        status: Status::Supported,
    }
}

const fn planned(name: &'static str, meaning: &'static str, milestone: &'static str) -> ElementSpec {
    ElementSpec {
        name,
        meaning,
        status: Status::Planned(milestone),
    }
}

/// Every element Ruin knows.
pub const ELEMENTS: &[ElementSpec] = &[
    el("html", "Document element"),
    el("head", "Metadata; not rendered"),
    el("body", "The page's content"),
    el("title", "Document title; not rendered"),
    el("meta", "Metadata; ignored"),
    el("link", "`rel=\"stylesheet\" href=\"...\"` loads a style sheet"),
    el("style", "An embedded style sheet"),
    el("div", "Block container"),
    el("section", "Block container"),
    el("header", "Block container"),
    el("footer", "Block container"),
    el("nav", "Block container"),
    el("main", "Block container"),
    el("aside", "Block container"),
    el("article", "Block container"),
    el("form", "Block container"),
    el("address", "Block container, italic"),
    el("blockquote", "Block container, indented 40px each side"),
    el("figure", "Block container, indented 40px each side"),
    el("figcaption", "Block container"),
    el(
        "slot",
        "In a defined element's template (`Document::define_element`), where the element's own children go, in its place",
    ),
    el("dl", "Block container: a list of terms (`dt`) and descriptions (`dd`)"),
    el("dt", "Block container: a term"),
    el("dd", "Block container: a description, indented 40px"),
    el("ul", "Unordered list with native markers"),
    el("ol", "Ordered list with native counter numbering"),
    el("li", "Block container"),
    el("p", "Paragraph"),
    el(
        "pre",
        "Preformatted block: preserves whitespace and line breaks, in monospace",
    ),
    el("h1", "Heading"),
    el("h2", "Heading"),
    el("h3", "Heading"),
    el("h4", "Heading"),
    el("h5", "Heading"),
    el("h6", "Heading"),
    el("span", "Inline text run"),
    el("q", "Inline quotation with language-aware generated quote marks"),
    el(
        "a",
        "Inline text run; with an `href` it's focusable and Enter activates it; your app follows the link",
    ),
    el("b", "Inline text run, bold"),
    el("strong", "Inline text run, bold"),
    el("i", "Inline text run, italic"),
    el("em", "Inline text run, italic"),
    el("small", "Inline text run, smaller"),
    el("sub", "Inline text run, smaller and lowered (subscript)"),
    el("sup", "Inline text run, smaller and raised (superscript)"),
    el("code", "Inline text run, monospace"),
    el("kbd", "Inline text run, monospace: keys to press"),
    el("samp", "Inline text run, monospace: a program's output"),
    el("var", "Inline text run, italic"),
    el("cite", "Inline text run, italic"),
    el("dfn", "Inline text run, italic"),
    el("mark", "Inline text run, highlighted"),
    el("s", "Inline text run, struck through"),
    el("del", "Inline text run, struck through"),
    el("u", "Inline text run, underlined"),
    el("ins", "Inline text run, underlined"),
    el("abbr", "Inline text run; with a `title`, underlined with dots"),
    el(
        "ruby",
        "Ruby: an inline box of bases, each the text before an `rt`, with that annotation over (or under) it",
    ),
    el("rt", "Ruby annotation: half-size text over the base before it"),
    el("rp", "Ruby fallback parenthesis, for readers without ruby: not shown"),
    el("rb", "Ruby base: inline text, part of the base its `rt` annotates"),
    el("time", "Inline text run"),
    el("label", "Inline text run"),
    el("br", "Line break"),
    el("hr", "Horizontal rule"),
    el(
        "button",
        "A clickable container that shrinks to its content; focusable, and Enter or Space activates it",
    ),
    el(
        "canvas",
        "A box the host draws into between Ruin's own drawing (a game view, a 3D model, video); its children are fallback content and aren't rendered",
    ),
    el(
        "svg",
        "Vector drawing, sized like an image (`width`, `height`, `viewBox`); its shapes draw in its content box",
    ),
    el(
        "g",
        "Groups shapes in an svg, passing them its presentation attributes and `transform`",
    ),
    el("path", "An svg shape drawn from path data (`d`)"),
    el("rect", "An svg rectangle (`x`, `y`, `width`, `height`, `rx`, `ry`)"),
    el("circle", "An svg circle (`cx`, `cy`, `r`)"),
    el("ellipse", "An svg ellipse (`cx`, `cy`, `rx`, `ry`)"),
    el("line", "An svg line (`x1`, `y1`, `x2`, `y2`)"),
    el("polyline", "An svg polyline (`points`)"),
    el("polygon", "An svg polygon (`points`)"),
    el(
        "defs",
        "Holds svg definitions (gradients, clip paths, masks, symbols) that aren't drawn themselves",
    ),
    el(
        "clippath",
        "An svg clip path: what its shapes cover, for `clip-path=\"url(#id)\"` (`clipPathUnits`, `transform`)",
    ),
    el(
        "mask",
        "An svg mask: what it draws shows what names it with `mask=\"url(#id)\"`, by luminance or alpha (`mask-type`), in a region (`maskUnits`, `x`, `y`, `width`, `height`, `maskContentUnits`)",
    ),
    el(
        "text",
        "Svg text at `x`, `y` (moved by `dx`, `dy`), in its font properties, set by `text-anchor` and `dominant-baseline`, painted like a shape",
    ),
    el(
        "tspan",
        "A run of svg text in its own paint and font; `x`, `y`, `dx` or `dy` start it somewhere else",
    ),
    el(
        "symbol",
        "An svg drawing drawn only where a `use` names it, in a viewport of the use's size (`viewBox`)",
    ),
    el(
        "marker",
        "An svg drawing put on a path's vertices by `marker-start`, `marker-mid` and `marker-end`, in a viewport (`markerWidth`, `markerHeight`, `viewBox`) whose `refX`, `refY` sits on the vertex, turned by `orient`",
    ),
    el(
        "use",
        "Draws the svg element its `href` names, moved by `x` and `y`, inheriting the use's paint",
    ),
    el(
        "lineargradient",
        "An svg gradient along a line (`x1`, `y1`, `x2`, `y2`), painted with `fill=\"url(#id)\"`",
    ),
    el(
        "radialgradient",
        "An svg gradient out from a center (`cx`, `cy`, `r`, `fx`, `fy`), painted with `fill=\"url(#id)\"`",
    ),
    el(
        "stop",
        "A color of an svg gradient (`offset`, `stop-color`, `stop-opacity`)",
    ),
    el(
        "lottie",
        "A Lottie (Bodymovin) animation from a JSON file (`src`), sized like an svg (`width`, `height`) and fitted into its content box; `loop` repeats it; its children are fallback content",
    ),
    el(
        "img",
        "An image from a file (`src`): PNG, JPEG, GIF, WebP, ICO, QOI, BMP, TGA, or DDS or KTX2 with or without compressed blocks; sized by its `width` and `height`, then by the image; placed in its content box by `object-fit` and `object-position`. It sits in its line of text unless its `display` says otherwise",
    ),
    el(
        "input",
        "Single-line text entry, edited by each user apart with their own caret and selection, from a physical keyboard or a built-in on-screen one (`value`, `placeholder`, `maxlength`, `type=\"password\"`); or a checkbox, radio button or slider (`type=\"checkbox\"`, `\"radio\"`, `\"range\"`, with `checked`, `name`, `min`, `max`, `step`)",
    ),
    el(
        "select",
        "A drop-down list of its `option`s, showing the chosen one; a click, Space or Enter opens it (`:open`), the arrow keys choose and typed text searches labels; `multiple` or `size` over 1 shows a list box (`disabled` turns it off)",
    ),
    el(
        "option",
        "A choice in a `select`, which shows its `label` or text and reports its `value` (or text); `selected` chooses it, and the chosen one matches `:checked`",
    ),
    el(
        "optgroup",
        "A group of a `select`'s options under a heading (`label`); `disabled` turns them all off",
    ),
    el(
        "textarea",
        "Text entry over several lines, wrapped and scrolled: its text is the starting value (tags in it are text too), and it shows `placeholder` while empty",
    ),
    el(
        "math",
        "A formula (MathML): in the line of text it's in, or `display=\"block\"` for a line of its own",
    ),
    el("mrow", "Parts of a formula in a row"),
    el(
        "mi",
        "A variable or a function's name; one letter is set in math italics (`mathvariant=\"normal\"` for upright)",
    ),
    el("mn", "A number"),
    el(
        "mo",
        "An operator, bracket or accent: spaced, and stretched to what it's beside, by the operator it is (`form`, `stretchy`, `lspace`...)",
    ),
    el("ms", "A string in a formula"),
    el("mtext", "Words in a formula"),
    el("mspace", "Space in a formula, or a strut (`width`, `height`, `depth`)"),
    el(
        "mfrac",
        "A fraction: its numerator, then its denominator (`linethickness=\"0\"` for a binomial)",
    ),
    el("msqrt", "A square root over its children"),
    el("mroot", "A root: what's under it, then its index"),
    el("mstyle", "A row with another style (`displaystyle`, `scriptlevel`)"),
    el("merror", "A row marked as a mistake"),
    el(
        "mpadded",
        "A row given another size, or moved in it (`width`, `height`, `depth`, `lspace`, `voffset`)",
    ),
    el("mphantom", "A row that takes its room but isn't drawn"),
    el("msub", "A base and its subscript"),
    el("msup", "A base and its superscript"),
    el("msubsup", "A base, its subscript and its superscript"),
    el(
        "munder",
        "A base and what goes under it: a limit, a brace, or an accent (`accentunder`)",
    ),
    el(
        "mover",
        "A base and what goes over it: a limit, an arrow, or an accent (`accent`)",
    ),
    el("munderover", "A base, what goes under it and what goes over it"),
    el(
        "mmultiscripts",
        "A base with pairs of sub- and superscripts after it, and after an `mprescripts` before it",
    ),
    el(
        "mprescripts",
        "Splits an `mmultiscripts`' scripts into those after its base and those before",
    ),
    el("mtable", "A matrix, or other parts of a formula in rows and columns"),
    el("mtr", "A row of an `mtable`"),
    el("mtd", "A cell of an `mtr` (`columnspan`, `rowspan`)"),
    el("maction", "Shows its first child"),
    el("semantics", "A formula and its annotations: shows its first child"),
    el("annotation", "A formula in another notation, as its TeX: not shown"),
    el("annotation-xml", "A formula in another markup: not shown"),
    el(
        "table",
        "Rows of cells in columns as wide as what's in them (`display: table`). A `tr` right in a `table` stays there: no `tbody` is added around it",
    ),
    el("caption", "A `table`'s title, over it or under it (`caption-side`)"),
    el(
        "colgroup",
        "A group of a `table`'s columns, for their widths, borders and backgrounds (`span`)",
    ),
    el(
        "col",
        "A `table`'s column, or `span` of them, for its width, borders and background",
    ),
    el("thead", "A `table`'s header rows, first wherever they're written"),
    el("tbody", "A `table`'s rows"),
    el("tfoot", "A `table`'s footer rows, last wherever they're written"),
    el("tr", "A row of a `table`"),
    el("th", "A header cell: a `td`, bold and centered"),
    el("td", "A cell of a `tr` (`colspan`, `rowspan`)"),
    planned("scene", "A Speedline .pvs scene (`src`)", "M5"),
    el(
        "script",
        "Code in the language its `type` names, run by a runtime the host registers (`ruin::script`) and reloaded live; data types such as `application/json` are read by `id`, never run",
    ),
];

/// HTML and SVG elements Ruin doesn't support that are spelled like ones it does: not typos of them.
const NOT_TYPOS: &[&str] = &["dir", "filter", "mpath", "noscript", "tt", "wbr"];

/// Elements without content or an end tag.
const VOID: &[&str] = &["br", "col", "hr", "img", "input", "link", "meta"];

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
            matches!(start, "caption" | "colgroup" | "thead" | "tbody" | "tfoot" | "tr")
                || (open, start) == ("caption", "col")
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
mod built;
mod cooked;

pub use attributes::{ARIA_ROLES, ATTRIBUTES, PLANNED_ARIA};
#[doc(hidden)]
pub use built::BUILT;

/// SVG's mixed-case names, accepted as written and kept lowercase.
const SVG_CASE: &[&str] = &[
    "viewBox",
    "preserveAspectRatio",
    "linearGradient",
    "radialGradient",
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
            let known = ATTRIBUTES.iter().any(|(n, _)| *n == name)
                || PLANNED_ARIA.contains(&name)
                || name.starts_with("data-")
                || name.starts_with("on");
            self.attributes[atom.index()] = if known { Known::Yes(0) } else { Known::No };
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
                let end = self.text[self.pos..]
                    .find('<')
                    .map_or(self.bytes.len(), |i| self.pos + i);
                self.text_run(end);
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
        match self.spec(tag, &name) {
            None if is_custom_element_name(&name) => {}
            None => {
                let typo = (!NOT_TYPOS.contains(&&*name))
                    .then(|| suggest(&name, ELEMENTS.iter().map(|e| e.name)))
                    .flatten();
                let help = typo.map_or_else(
                    || "it renders as an inline text run; `ruin spec` lists the elements Ruin knows".to_string(),
                    |s| format!("did you mean `<{s}>`?"),
                );
                self.warn(
                    "unknown-element",
                    name_span,
                    format!("`<{name}>` isn't an element Ruin knows"),
                )
                .help = Some(help);
            }
            Some(ElementSpec {
                status: Status::Planned(m),
                ..
            }) => {
                let m = *m;
                self.warn("planned-element", name_span, format!("`<{name}>` is planned for {m}"))
                    .help = Some("it's kept in the tree but renders nothing yet".into());
            }
            Some(_) => {}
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
        if name == "link" {
            self.link(node, span);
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

    fn link(&mut self, node: NodeId, span: Span) {
        let rel = self.atoms.intern("rel");
        let href = self.atoms.intern("href");
        let element = self.tree.element(node).expect("link element");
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
        let name = self.lowercase_name(start, end, "attribute name");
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
        if !self.known_attribute(atom, &name) && !is_custom_element_name(tag) {
            let help = suggest(&name, ATTRIBUTES.iter().map(|(n, _)| *n)).map_or_else(
                || "use a `data-` attribute for your own data".to_string(),
                |s| format!("did you mean `{s}`?"),
            );
            self.warn(
                "unknown-attribute",
                name_span,
                format!("`{name}` isn't an attribute Ruin knows on `<{tag}>`"),
            )
            .help = Some(help);
        }
        if PLANNED_ARIA.contains(&&*name) {
            self.warn(
                "planned-attribute",
                name_span,
                format!("`{name}` isn't in Ruin's accessibility tree yet"),
            )
            .help = Some("assistive technology reads the element without it for now".into());
        }
        if &*name == "role" {
            for token in value.split_ascii_whitespace() {
                if !ARIA_ROLES.iter().any(|r| r.eq_ignore_ascii_case(token)) {
                    let help = suggest(token, ARIA_ROLES.iter().copied()).map_or_else(
                        || "use one of ARIA's roles".to_string(),
                        |s| format!("did you mean `{s}`?"),
                    );
                    self.warn("unknown-role", value_span, format!("`{token}` isn't a role Ruin knows"))
                        .help = Some(help);
                }
            }
        }
        if element.attr(atom).is_some() {
            self.warn("duplicate-attribute", name_span, format!("`{name}` is given twice"))
                .help = Some("the first one counts".into());
            return true;
        }
        if &*name == "dir" && value.eq_ignore_ascii_case("auto") {
            self.warn(
                "planned-attribute-value",
                value_span,
                "automatic paragraph direction (`dir=\"auto\"`) is not implemented",
            )
            .help = Some("set `dir=\"ltr\"` or `dir=\"rtl\"` explicitly".into());
        }
        match &*name {
            "id" => element.id = Some(self.atoms.intern(value.trim())),
            "class" => element.classes = value.split_ascii_whitespace().map(|c| self.atoms.intern(c)).collect(),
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
mod tests {
    use super::*;

    fn parse_str(s: &str) -> (Markup, Atoms) {
        let mut atoms = Atoms::default();
        let m = parse(SourceId(0), s, &mut atoms);
        (m, atoms)
    }

    /// The tree as `tag(children)` and quoted text, for compact assertions.
    fn shape(m: &Markup, atoms: &Atoms) -> String {
        fn walk(t: &Tree, atoms: &Atoms, id: NodeId, out: &mut String) {
            match &t.node(id).kind {
                NodeKind::Document => {}
                NodeKind::Text(s) => {
                    out.push_str(&format!("{s:?}"));
                    return;
                }
                NodeKind::Element(e) => out.push_str(atoms.name(e.tag)),
            }
            let kids: Vec<_> = t.children(id).collect();
            if !kids.is_empty() {
                out.push('(');
                for (i, k) in kids.into_iter().enumerate() {
                    if i > 0 {
                        out.push(' ');
                    }
                    walk(t, atoms, k, out);
                }
                out.push(')');
            }
        }
        let mut s = String::new();
        walk(&m.tree, atoms, m.tree.root(), &mut s);
        s
    }

    fn codes(m: &Markup) -> Vec<&'static str> {
        m.diagnostics.iter().map(|d| d.code).collect()
    }

    /// Text after a tag that never closed is read as its attributes, and may be in any script.
    #[test]
    fn a_character_out_of_place_in_a_tag_is_told_of_whole() {
        let html = "<p — naïve 日本</p>";
        let (m, _) = parse_str(html);
        let bad = m.diagnostics.iter().find(|d| d.code == "bad-attribute").unwrap();
        assert_eq!(&html[bad.span.start as usize..bad.span.end as usize], "—");
        for d in &m.diagnostics {
            assert!(html.get(d.span.start as usize..d.span.end as usize).is_some(), "{d:?}");
        }
    }

    #[test]
    fn pre_ignores_just_the_immediate_first_newline_and_keeps_markup() {
        for newline in ["\n", "\r\n", "&#10;", "&#xA;"] {
            let (m, atoms) = parse_str(&format!("<pre>{newline}\n  a <b>b</b> &lt;c&gt;</pre>"));
            assert!(m.diagnostics.is_empty());
            assert_eq!(shape(&m, &atoms), r#"(pre("\n  a " b("b") " <c>"))"#);
        }
        let (m, atoms) = parse_str("<pre>\r  a</pre>");
        assert_eq!(shape(&m, &atoms), r#"(pre("  a"))"#);
        for html in ["<pre><!--comment-->\n x</pre>", "<pre><b></b>\n x</pre>"] {
            let (m, _) = parse_str(html);
            let text = m
                .tree
                .descendants(m.tree.root())
                .filter_map(|n| m.tree.node(n).text())
                .collect::<String>();
            assert_eq!(text, "\n x");
        }
    }

    #[test]
    fn parses_elements_attributes_and_text() {
        let (m, atoms) = parse_str(
            r#"<!doctype html><div id="a" class="x  y"><p>Hi &amp; <b>bye</b></p><br><img src="i.png"/></div>"#,
        );
        assert_eq!(shape(&m, &atoms), r#"(div(p("Hi & " b("bye")) br img))"#);
        let div = m.tree.children(m.tree.root()).next().unwrap();
        let e = m.tree.element(div).unwrap();
        assert_eq!(e.id.map(|a| atoms.name(a)), Some("a"));
        assert_eq!(e.classes.iter().map(|&c| atoms.name(c)).collect::<Vec<_>>(), ["x", "y"]);
        assert!(codes(&m).is_empty(), "{:?}", codes(&m));
    }

    #[test]
    fn collects_style_blocks_and_links() {
        let src = "<head><link rel=\"StyleSheet\" href=\"a.css\" media=\"screen\"><style media=\"print\">p { color: red }</style></head>";
        let (m, atoms) = parse_str(src);
        assert_eq!(m.style_links.len(), 1);
        assert_eq!(m.style_links[0].href, "a.css");
        assert_eq!(m.style_links[0].after_blocks, 0);
        let media = atoms.get("media").unwrap();
        assert_eq!(
            m.tree
                .element(m.style_links[0].node)
                .unwrap()
                .attr(media)
                .unwrap()
                .value,
            "screen"
        );
        assert_eq!(m.style_blocks.len(), 1);
        let b = &m.style_blocks[0];
        assert_eq!(b.text, "p { color: red }");
        assert_eq!(m.tree.element(b.node).unwrap().attr(media).unwrap().value, "print");
        assert_eq!(&src[b.offset as usize..][..1], "p");
        assert!(m.diagnostics.is_empty());
    }

    #[test]
    fn reports_unclosed_and_stray_tags_where_they_are() {
        let (m, atoms) = parse_str("<div><span>a</div></p>");
        assert_eq!(shape(&m, &atoms), r#"(div(span("a")))"#);
        assert_eq!(codes(&m), ["unclosed-element", "stray-end-tag"]);
        assert_eq!(m.diagnostics[0].span, Span::new(5, 11));
        let (m, _) = parse_str("<section><p>x</p>");
        assert_eq!(codes(&m), ["unclosed-element"]);
    }

    #[test]
    fn body_closes_the_head() {
        let (m, atoms) = parse_str("<html><head><title>t</title><head/><body><p>x</p></body></html>");
        assert_eq!(shape(&m, &atoms), r#"(html(head(title("t")) body(p("x"))))"#);
        assert_eq!(codes(&m), ["duplicate-head"]);
        let (m, atoms) = parse_str("<html><head><style></style><body>y</body></html>");
        assert_eq!(shape(&m, &atoms), r#"(html(head(style) body("y")))"#);
        assert!(m.diagnostics.is_empty(), "{:?}", m.diagnostics);
    }

    #[test]
    fn suggests_known_names() {
        let (m, _) = parse_str(r#"<dvi clas="a"></dvi>"#);
        let help: Vec<_> = m.diagnostics.iter().map(|d| d.help.clone().unwrap()).collect();
        assert_eq!(codes(&m), ["unknown-element", "unknown-attribute"]);
        assert_eq!(help[0], "did you mean `<div>`?");
        assert_eq!(help[1], "did you mean `class`?");
    }

    /// A table's parts are known, and those HTML lets a page leave open are closed as it does.
    #[test]
    fn a_tables_parts_close_each_other() {
        let (m, _) = parse_str(
            "<table><caption>c</caption><colgroup><col></colgroup><thead><tr><th>a</th></tr></thead><tbody><tr><td \
             colspan=\"2\" rowspan=\"0\">b</td></tr></tbody></table>",
        );
        assert_eq!(codes(&m), [""; 0], "{:?}", m.diagnostics);
        let (m, atoms) = parse_str("<table><thead><tr><th>a<th>b<tbody><tr><td>c<tr><td>d</table>");
        assert_eq!(codes(&m), ["implied-end-tag"; 9], "{:?}", m.diagnostics);
        let tag = |n| m.tree.element(n).map(|e| atoms.name(e.tag).to_string());
        let table = m.tree.children(m.tree.root()).next().unwrap();
        let groups: Vec<_> = m.tree.children(table).collect();
        assert_eq!(
            groups.iter().map(|&g| tag(g).unwrap()).collect::<Vec<_>>(),
            ["thead", "tbody"]
        );
        assert_eq!(m.tree.children(groups[1]).count(), 2);
    }

    /// No element of HTML's that Ruin doesn't know is taken for another's typo.
    #[test]
    fn html_isnt_a_typo() {
        for name in [
            "audio", "base", "bdi", "bdo", "data", "datalist", "desc", "details", "dialog", "dir", "embed", "fieldset",
            "filter", "font", "hgroup", "iframe", "image", "legend", "map", "menu", "meter", "mpath", "noscript",
            "object", "output", "pattern", "picture", "progress", "search", "set", "source", "summary", "template",
            "track", "tt", "video", "view", "wbr",
        ] {
            let (m, _) = parse_str(&format!("<{name}></{name}>"));
            let help = m.diagnostics.iter().filter_map(|d| d.help.as_deref());
            assert!(
                !help.into_iter().any(|h| h.contains("did you mean")),
                "{name}: {:?}",
                m.diagnostics
            );
        }
    }

    /// A custom element's name (a hyphen in it) is the page's to give, with whatever attributes it reads.
    #[test]
    fn takes_custom_elements_and_their_attributes() {
        let (m, atoms) = parse_str(r#"<my-knob steps="5" value="2"><span>x</span></my-knob>"#);
        assert_eq!(shape(&m, &atoms), r#"(my-knob(span("x")))"#);
        assert!(m.diagnostics.is_empty(), "{:?}", m.diagnostics);
        let (m, _) = parse_str(r#"<myknob steps="5"></myknob><ruin-knob></ruin-knob>"#);
        assert_eq!(codes(&m), ["unknown-element", "unknown-attribute", "unknown-element"]);
    }

    /// Names are looked up once each, but every use of one is told about: an unknown or planned name each time it
    /// appears, the same name as a tag and as an attribute apart, and SVG's capitals kept quiet.
    #[test]
    fn tells_every_use_of_a_name() {
        let (m, atoms) = parse_str(
            r#"<dvi clas="a"></dvi><dvi clas="b" class="c"></dvi><scene style="x"></scene>
               <style></style><scene style="y"></scene><svg viewBox="0 0 1 1"></svg><div title="t" data-x="1"></div>"#,
        );
        assert_eq!(
            codes(&m),
            [
                "unknown-element",
                "unknown-attribute",
                "unknown-element",
                "unknown-attribute",
                "planned-element",
                "planned-element"
            ]
        );
        assert_eq!(m.diagnostics[2].span, Span::new(21, 24));
        let svg = m
            .tree
            .descendants(m.tree.root())
            .find(|&n| m.tree.element(n).is_some_and(|e| atoms.name(e.tag) == "svg"))
            .unwrap();
        let attrs = &m.tree.element(svg).unwrap().attrs;
        assert_eq!(atoms.name(attrs[0].name), "viewbox");
    }

    #[test]
    fn warns_but_reads_sloppy_markup() {
        let (m, atoms) = parse_str("<DIV class=a>x &foo; &amp</DIV>");
        assert_eq!(shape(&m, &atoms), r#"(div("x &foo; &amp"))"#);
        assert_eq!(
            codes(&m),
            [
                "uppercase-name",
                "unquoted-attribute",
                "bad-character-reference",
                "bad-character-reference",
                "uppercase-name"
            ]
        );
    }

    #[test]
    fn reads_left_out_end_tags_as_html_does() {
        let (m, atoms) = parse_str("<ul><li>a<li>b</ul><select><option>red<option>green</select>");
        assert_eq!(
            shape(&m, &atoms),
            r#"(ul(li("a") li("b")) select(option("red") option("green")))"#
        );
        assert!(codes(&m).iter().all(|&c| c == "implied-end-tag"), "{:?}", codes(&m));
        assert_eq!(codes(&m).len(), 4);
        let (m, atoms) = parse_str("<p>one<p>two<div>x</div><dl><dt>t<dd>d</dl>");
        assert_eq!(shape(&m, &atoms), r#"(p("one") p("two") div("x") dl(dt("t") dd("d")))"#);
        let (m, atoms) = parse_str("<table><tr><td>1<td>2<tr><td>3</table>");
        assert_eq!(shape(&m, &atoms), r#"(table(tr(td("1") td("2")) tr(td("3"))))"#);
        let (m, atoms) = parse_str("<ruby>a<rp>(<rt>x<rp>)<rb>b<rt>y</ruby>");
        assert_eq!(
            shape(&m, &atoms),
            r#"(ruby("a" rp("(") rt("x") rp(")") rb("b") rt("y")))"#
        );
        assert!(codes(&m).iter().all(|&c| c == "implied-end-tag"), "{:?}", codes(&m));
        // An item in a nested list stays in it, and other elements left open are still errors.
        let (m, atoms) = parse_str("<ul><li>a<ul><li>b</ul></li></ul><div><span>x</div>");
        assert_eq!(shape(&m, &atoms), r#"(ul(li("a" ul(li("b")))) div(span("x")))"#);
        assert_eq!(codes(&m), ["implied-end-tag", "unclosed-element"]);
    }

    #[test]
    fn decodes_every_named_and_numeric_reference() {
        let (m, atoms) =
            parse_str("<p>a&ZeroWidthSpace;b &NotEqualTilde; &bsol;&quot; &#x41;&#66; &#128; &#0; &#xD800;</p>");
        assert_eq!(shape(&m, &atoms), r#"(p("a\u{200b}b ≂\u{338} \\\" AB € � �"))"#);
        assert!(codes(&m).is_empty());
        // Names are matched exactly, case and all.
        let (m, _) = parse_str("<p>&zerowidthspace; &#; &#x;</p>");
        assert_eq!(codes(&m), ["bad-character-reference"; 3]);
    }

    #[test]
    fn aria_is_read_and_what_isnt_is_said() {
        let (m, _) = parse_str(
            r#"<div role="dialog" aria-label="Settings" aria-modal="true"><p role="status" aria-live="polite">ok</p></div>"#,
        );
        assert!(codes(&m).is_empty(), "{:?}", m.diagnostics);
        let (m, _) = parse_str(r#"<div role="dialgo" aria-flowto="x"><span role="button presentation">a</span></div>"#);
        assert_eq!(codes(&m), ["unknown-role", "planned-attribute"]);
        assert!(m.diagnostics[0].message.contains("dialgo"));
    }

    #[test]
    fn recognizes_explicit_direction_and_reports_automatic_direction() {
        let (m, _) = parse_str(r#"<div dir="ltr"><p dir="rtl">123!</p><p dir="auto">text</p></div>"#);
        assert_eq!(codes(&m), ["planned-attribute-value"]);
        assert!(m.diagnostics[0].message.contains("automatic paragraph direction"));
    }

    #[test]
    fn svg_identity_and_html_integration_points_are_kept_on_elements() {
        let (m, atoms) =
            parse_str("<div><svg><g/><title><span>x</span></title><desc><b>y</b></desc></svg><span>z</span></div>");
        let namespaces: Vec<_> = m
            .tree
            .descendants(m.tree.root())
            .filter_map(|n| {
                let e = m.tree.element(n)?;
                Some((atoms.name(e.tag), e.namespace))
            })
            .collect();
        use Namespace::{Html, Svg};
        assert_eq!(
            namespaces,
            [
                ("div", Html),
                ("svg", Svg),
                ("g", Svg),
                ("title", Svg),
                ("span", Html),
                ("desc", Svg),
                ("b", Html),
                ("span", Html)
            ]
        );
        let mut atoms = Atoms::default();
        let fragment = parse_in(SourceId(0), "<g><circle/></g>", &mut atoms, Svg);
        assert!(
            fragment
                .tree
                .descendants(fragment.tree.root())
                .all(|n| fragment.tree.element(n).is_none_or(|e| e.namespace == Svg))
        );
    }
}

#[cfg(test)]
#[path = "markup/whitespace_tests.rs"]
mod whitespace_tests;
