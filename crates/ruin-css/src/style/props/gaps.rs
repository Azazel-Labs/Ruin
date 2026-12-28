//! CSS that browsers ship and Ruin doesn't support yet: a page that uses it is right, so it's told apart from a typo.

/// Every property at least one of Chrome, Edge, Firefox and Safari ships that Ruin neither supports, plans nor leaves
/// out on purpose, in order. `ruin-conform` checks it against `conform/compatibility/baseline.json`: supporting one
/// takes it off this list.
pub const NOT_YET: &[&str] = &[
    "alignment-baseline",
    "baseline-shift",
    "baseline-source",
    "border-shape",
    "caret-shape",
    "clip",
    "color-adjust",
    "color-interpolation",
    "color-interpolation-filters",
    "column-height",
    "column-wrap",
    "contain-intrinsic-block-size",
    "contain-intrinsic-height",
    "contain-intrinsic-inline-size",
    "contain-intrinsic-size",
    "contain-intrinsic-width",
    "content-visibility",
    "d",
    "dynamic-range-limit",
    "fit-tolerance",
    "flood-color",
    "flood-opacity",
    "font-language-override",
    "font-variant-emoji",
    "frame-sizing",
    "glyph-orientation-vertical",
    "hanging-punctuation",
    "initial-letter",
    "interactivity",
    "interest-delay",
    "interest-delay-end",
    "interest-delay-start",
    "interpolate-size",
    "lighting-color",
    "margin-trim",
    "mask-border",
    "mask-border-outset",
    "mask-border-repeat",
    "mask-border-slice",
    "mask-border-source",
    "mask-border-width",
    "object-view-box",
    "overflow-anchor",
    "overflow-clip-margin",
    "overlay",
    "page",
    "reading-flow",
    "reading-order",
    "resize",
    "ruby-overhang",
    "scroll-axis-lock",
    "shape-rendering",
    "speak-as",
    "stroke-color",
    "text-autospace",
    "text-decoration-inset",
    "text-rendering",
    "text-size-adjust",
    "text-spacing-trim",
    "unicode-bidi",
    "view-transition-scope",
    "zoom",
];

/// Whether `name` is a property browsers ship that Ruin doesn't support yet.
pub fn not_yet(name: &str) -> bool {
    NOT_YET.binary_search(&name).is_ok()
}

/// What to do in place of the `name`d property, one of [`NOT_YET`].
pub(crate) fn instead(name: &str) -> &'static str {
    match name {
        "clip" => "use clip-path",
        _ => "a browser reads it; `ruin spec` lists the properties Ruin supports",
    }
}
