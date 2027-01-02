//! The elements Ruin knows, which `ruin spec` prints.

use super::Status;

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
    el(
        "meta",
        "Metadata; ignored but for the page's language, `http-equiv=\"content-language\"`",
    ),
    el(
        "link",
        "`rel=\"stylesheet\"` loads a style sheet and `rel=\"components\"` loads named templates from `href`",
    ),
    el("style", "An embedded style sheet"),
    el(
        "template",
        "A named component definition, expanded when a model binds the page",
    ),
    el("div", "Block container"),
    el("section", "Block container"),
    el("header", "Block container"),
    el("footer", "Block container"),
    el("nav", "Block container"),
    el("main", "Block container"),
    el("aside", "Block container"),
    el("article", "Block container"),
    el(
        "fieldset",
        "Block container for related controls, named by its `legend`; it draws no border unless you style one",
    ),
    el("legend", "Block container for a fieldset's name, above what follows it"),
    el(
        "form",
        "Block container; `method=\"dialog\"` makes its submit buttons close the `dialog` it's in",
    ),
    el(
        "dialog",
        "A box over the page, hidden until it's opened: with `open`, a `command=\"show-modal\"` button, or `Document::show_modal`, which keeps the user in it (`:modal`) and draws its `::backdrop` over the rest",
    ),
    el("address", "Block container, italic"),
    el("blockquote", "Block container, indented 40px each side"),
    el("figure", "Block container, indented 40px each side"),
    el("figcaption", "Block container"),
    el(
        "slot",
        "A bound template's default or named insertion point with optional fallback content. In a `Document::define_element` template, inserts the element's own children",
    ),
    el("dl", "Block container: a list of terms (`dt`) and descriptions (`dd`)"),
    el("dt", "Block container: a term"),
    el("dd", "Block container: a description, indented 40px"),
    el("ul", "Unordered list with native markers"),
    el("ol", "Ordered list with native counter numbering"),
    el("menu", "Unordered list of commands, marked as `ul` is"),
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
    el(
        "bdi",
        "Inline text run that reads in its own direction, its first letter's unless `dir` says, and leaves the text around it alone",
    ),
    el(
        "bdo",
        "Inline text run every letter of which goes the way its `dir` says",
    ),
    el("time", "Inline text run"),
    el("label", "Inline text run"),
    el("br", "Line break"),
    el("wbr", "Optional line break within a word"),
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
        "pattern",
        "An SVG drawing repeated as a fill by url(#id), clipped at each tile's edges",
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
