//! The property table: every property Ruin knows, its syntax and milestone, and the ones it never will.

use super::*;
use crate::hash::Names;

/// A property Ruin knows.
pub struct PropSpec {
    pub name: &'static str,
    pub group: &'static str,
    /// Property-specific values, in CSS value-definition style. Every supported property also accepts
    /// `inherit`, `initial`, `unset`, `revert` (origin rollback), `revert-layer` and `revert-rule`.
    pub syntax: &'static str,
    pub inherited: bool,
    pub status: Status,
}

const fn p(name: &'static str, group: &'static str, syntax: &'static str) -> PropSpec {
    PropSpec {
        name,
        group,
        syntax,
        inherited: false,
        status: Status::Supported,
    }
}

const fn inh(name: &'static str, group: &'static str, syntax: &'static str) -> PropSpec {
    PropSpec {
        inherited: true,
        ..p(name, group, syntax)
    }
}

pub(crate) const LEN: &str = "<length> | <percentage>";
/// A corner's radius, or its two: across, then down.
pub(crate) const RADIUS: &str = "[<length> | <percentage>]{1,2}";
pub(crate) const CORNER_SHAPE: &str =
    "round | squircle | square | bevel | scoop | notch | superellipse(<number> | infinity | -infinity)";
pub(crate) const CORNER_SHAPES: &str =
    "[round | squircle | square | bevel | scoop | notch | superellipse(<number> | infinity | -infinity)]{1,4}";
pub(crate) const CORNER_SHAPE_PAIR: &str =
    "[round | squircle | square | bevel | scoop | notch | superellipse(<number> | infinity | -infinity)]{1,2}";
pub(crate) const LEN_AUTO: &str = "<length> | <percentage> | auto";
pub(crate) const PREFERRED_SIZE: &str = "<length> | <percentage> | auto | min-content | max-content | fit-content | fit-content(<length-percentage>) | stretch";
pub(crate) const SIZE: &str = "<length> | <percentage> | auto | min-content | max-content | fit-content | stretch";
pub(crate) const MAX_SIZE: &str = "<length> | <percentage> | none | min-content | max-content | fit-content | stretch";
pub(crate) const CONTENT: &str = "[safe | unsafe]? <start | end | flow-start | flow-end | flex-start | flex-end | center | left | \
     right> | stretch | space-between | space-around | space-evenly | normal";
pub(crate) const ALIGN_CONTENT: &str = "[safe | unsafe]? <start | end | flow-start | flow-end | flex-start | flex-end | \
     center> | [first | last]? baseline | stretch | space-between | space-around | space-evenly | normal";
pub(crate) const ALIGN_ITEMS: &str = "[safe | unsafe]? <start | end | self-start | self-end | flow-start | flow-end | \
     flex-start | flex-end | center> | [first | last]? baseline | stretch | normal";
pub(crate) const JUSTIFY_ITEMS: &str = "[safe | unsafe]? <start | end | self-start | self-end | flow-start | flow-end | flex-start | \
     flex-end | center | left | right> | [first | last]? baseline | stretch | normal";

/// One axis of `contain-intrinsic-size`.
pub(crate) const INTRINSIC: &str = "auto? [none | <length>]";

pub(crate) const BREAK: &str =
    "auto | avoid | avoid-column | column | always | all | avoid-page | page | left | right | recto | verso";
pub(crate) const LINE_WIDTH: &str = "thin | medium | thick | <length>";
pub(crate) const BORDER: &str = "[thin | medium | thick | <length>] || <border-style> || <color>";
pub(crate) const BORDER_STYLE: &str =
    "none | hidden | solid | dashed | dotted | double | groove | ridge | inset | outset";
pub(crate) const AUTO_TRACKS: &str = "<track-size>+ where <track-size> = <length> | <percentage> | <flex> | auto | min-content | max-content | minmax(<min>, <max>) | fit-content(<length>)";
pub(crate) const TRACKS: &str = "none | [<line-names>? <track>]+ <line-names>? where <track> = <length> | <percentage> | <flex> | auto | min-content | max-content | minmax(<min>, <max>) | fit-content(<length>) | repeat(<count> | auto-fill | auto-fit, [<line-names>? <track>]+ <line-names>?), and <line-names> = [<custom-ident>*]; or subgrid [<line-names> | repeat(<count> | auto-fill, <line-names>+)]*";
pub(crate) const LINE: &str = "auto | <integer> <custom-ident>? | <custom-ident> | span [<integer> || <custom-ident>]";

/// A list of values for the gaps of an axis, one after another.
const RULES: &str = "<rules># where <rules> = <rule> | repeat([<integer [1,∞]> | auto], <rule>#), and <rule> = [thin | medium | thick | <length>] || <border-style> || <color>";
const RULE_WIDTHS: &str = "<widths># where <widths> = <width> | repeat([<integer [1,∞]> | auto], <width>#), and <width> = thin | medium | thick | <length>";
const RULE_STYLES: &str =
    "<styles># where <styles> = <border-style> | repeat([<integer [1,∞]> | auto], <border-style>#)";
const RULE_COLORS: &str = "<colors># where <colors> = <color> | repeat([<integer [1,∞]> | auto], <color>#)";
const RULE_INSET: &str = "<length> | <percentage> | overlap-join";
const RULE_INSETS: &str = "<inset>{1,2} [/ <inset>{1,2}]? where <inset> = <length> | <percentage> | overlap-join";

/// Every property Ruin knows, supported or planned.
pub const PROPERTIES: &[PropSpec] = &[
    p(
        "all",
        "cascade",
        "initial | inherit | unset | revert | revert-layer | revert-rule",
    ),
    // Box.
    p(
        "display",
        "box",
        "none | block | flow-root | flex | grid | inline | inline-block | inline-flex | inline-grid | [block | inline]? table | inline-table | table-row | table-cell | table-row-group | table-header-group | table-footer-group | table-column | table-column-group | table-caption | ruby | ruby-text | [block | inline]? math | [block | inline]? [flow | flow-root]? list-item | -ruin-layout(<custom-ident>) | -webkit-box | -webkit-inline-box",
    ),
    p("position", "box", "static | relative | absolute | fixed"),
    p("z-index", "box", "auto | <integer>"),
    p("inset", "box", "<length-auto>{1,4}"),
    p("top", "box", LEN_AUTO),
    p("right", "box", LEN_AUTO),
    p("bottom", "box", LEN_AUTO),
    p("left", "box", LEN_AUTO),
    p("width", "box", PREFERRED_SIZE),
    p("height", "box", PREFERRED_SIZE),
    p("min-width", "box", SIZE),
    p("min-height", "box", SIZE),
    p("max-width", "box", MAX_SIZE),
    p("max-height", "box", MAX_SIZE),
    p("inline-size", "box", PREFERRED_SIZE),
    p("block-size", "box", PREFERRED_SIZE),
    p("min-inline-size", "box", SIZE),
    p("min-block-size", "box", SIZE),
    p("max-inline-size", "box", MAX_SIZE),
    p("max-block-size", "box", MAX_SIZE),
    p("inset-block", "box", "<length-auto>{1,2}"),
    p("inset-inline", "box", "<length-auto>{1,2}"),
    p("inset-block-start", "box", LEN_AUTO),
    p("inset-block-end", "box", LEN_AUTO),
    p("inset-inline-start", "box", LEN_AUTO),
    p("inset-inline-end", "box", LEN_AUTO),
    p("aspect-ratio", "box", "auto || <number [0,∞]> [/ <number [0,∞]>]?"),
    p("box-sizing", "box", "content-box | border-box"),
    p("field-sizing", "box", "fixed | content"),
    p("float", "box", "none | left | right"),
    p("clear", "box", "none | left | right | both"),
    p(
        "shape-outside",
        "box",
        "none | <basic-shape> || [margin-box | border-box | padding-box | content-box] | <gradient> | url()",
    ),
    p("shape-margin", "box", "<length-percentage [0,∞]>"),
    p("shape-image-threshold", "box", "<number> | <percentage>"),
    p(
        "contain",
        "box",
        "none | strict | content | [[size | inline-size] || layout || paint || style]",
    ),
    p("content-visibility", "box", "visible | auto | hidden"),
    p("contain-intrinsic-size", "box", "[auto? [none | <length>]]{1,2}"),
    p("contain-intrinsic-width", "box", INTRINSIC),
    p("contain-intrinsic-height", "box", INTRINSIC),
    p("contain-intrinsic-inline-size", "box", INTRINSIC),
    p("contain-intrinsic-block-size", "box", INTRINSIC),
    p("overflow-anchor", "box", "auto | none"),
    p(
        "container-type",
        "box",
        "normal | [[size | inline-size] || scroll-state]",
    ),
    p("container-name", "box", "none | <custom-ident>+"),
    p("container", "box", "<'container-name'> [ / <'container-type'> ]?"),
    p("overflow", "box", "[visible | hidden | clip | scroll | auto]{1,2}"),
    p("overflow-x", "box", "visible | hidden | clip | scroll | auto"),
    p("overflow-y", "box", "visible | hidden | clip | scroll | auto"),
    p("overflow-inline", "box", "visible | hidden | clip | scroll | auto"),
    p("overflow-block", "box", "visible | hidden | clip | scroll | auto"),
    p("scrollbar-width", "box", "auto | thin | none"),
    p("scrollbar-gutter", "box", "auto | stable && both-edges?"),
    p(
        "scroll-snap-type",
        "box",
        "none | [x | y | block | inline | both] [mandatory | proximity]?",
    ),
    p("scroll-snap-align", "box", "[none | start | end | center]{1,2}"),
    p("scroll-snap-stop", "box", "normal | always"),
    p("scroll-behavior", "box", "auto | smooth"),
    p(
        "scroll-marker-group",
        "box",
        "none | [[before | after] || [links | tabs]]",
    ),
    p("scroll-target-group", "box", "none | auto"),
    p("scroll-initial-target", "box", "none | nearest"),
    p("scroll-padding", "box", "[auto | <length-percentage>]{1,4}"),
    p("scroll-padding-top", "box", LEN_AUTO),
    p("scroll-padding-right", "box", LEN_AUTO),
    p("scroll-padding-bottom", "box", LEN_AUTO),
    p("scroll-padding-left", "box", LEN_AUTO),
    p("scroll-padding-block", "box", "[auto | <length-percentage>]{1,2}"),
    p("scroll-padding-inline", "box", "[auto | <length-percentage>]{1,2}"),
    p("scroll-padding-block-start", "box", LEN_AUTO),
    p("scroll-padding-block-end", "box", LEN_AUTO),
    p("scroll-padding-inline-start", "box", LEN_AUTO),
    p("scroll-padding-inline-end", "box", LEN_AUTO),
    p("scroll-margin", "box", "<length>{1,4}"),
    p("scroll-margin-top", "box", "<length>"),
    p("scroll-margin-right", "box", "<length>"),
    p("scroll-margin-bottom", "box", "<length>"),
    p("scroll-margin-left", "box", "<length>"),
    p("scroll-margin-block", "box", "<length>{1,2}"),
    p("scroll-margin-inline", "box", "<length>{1,2}"),
    p("scroll-margin-block-start", "box", "<length>"),
    p("scroll-margin-block-end", "box", "<length>"),
    p("scroll-margin-inline-start", "box", "<length>"),
    p("scroll-margin-inline-end", "box", "<length>"),
    p("overscroll-behavior", "box", "[contain | none | auto]{1,2}"),
    p("overscroll-behavior-x", "box", "contain | none | auto"),
    p("overscroll-behavior-y", "box", "contain | none | auto"),
    p("overscroll-behavior-inline", "box", "contain | none | auto"),
    p("overscroll-behavior-block", "box", "contain | none | auto"),
    inh("scrollbar-color", "box", "auto | <color> <color>"),
    // Spacing.
    p("margin", "spacing", "<length-auto>{1,4}"),
    p("margin-top", "spacing", LEN_AUTO),
    p("margin-right", "spacing", LEN_AUTO),
    p("margin-bottom", "spacing", LEN_AUTO),
    p("margin-left", "spacing", LEN_AUTO),
    p("padding", "spacing", "<length>{1,4}"),
    p("padding-top", "spacing", LEN),
    p("padding-right", "spacing", LEN),
    p("padding-bottom", "spacing", LEN),
    p("padding-left", "spacing", LEN),
    p("margin-block", "spacing", "<length-auto>{1,2}"),
    p("margin-inline", "spacing", "<length-auto>{1,2}"),
    p("margin-block-start", "spacing", LEN_AUTO),
    p("margin-block-end", "spacing", LEN_AUTO),
    p("margin-inline-start", "spacing", LEN_AUTO),
    p("margin-inline-end", "spacing", LEN_AUTO),
    p("padding-block", "spacing", "<length>{1,2}"),
    p("padding-inline", "spacing", "<length>{1,2}"),
    p("padding-block-start", "spacing", LEN),
    p("padding-block-end", "spacing", LEN),
    p("padding-inline-start", "spacing", LEN),
    p("padding-inline-end", "spacing", LEN),
    p("gap", "spacing", "<row-gap> <column-gap>?"),
    p("row-gap", "spacing", "normal | <length> | <percentage>"),
    p("column-gap", "spacing", "normal | <length> | <percentage>"),
    // Their names before flex boxes had them.
    p("grid-gap", "spacing", "<row-gap> <column-gap>?"),
    p("grid-row-gap", "spacing", "normal | <length> | <percentage>"),
    p("grid-column-gap", "spacing", "normal | <length> | <percentage>"),
    // Multi-column layout and breaks.
    p("columns", "multicol", "<column-width> || <column-count>"),
    p("column-count", "multicol", "auto | <integer [1,∞]>"),
    p("column-width", "multicol", "auto | <length [0,∞]>"),
    p("column-fill", "multicol", "balance | auto | balance-all"),
    p("column-span", "multicol", "none | all"),
    p("break-before", "multicol", BREAK),
    p("break-after", "multicol", BREAK),
    p("break-inside", "multicol", "auto | avoid | avoid-column | avoid-page"),
    p("page-break-before", "multicol", "auto | always | avoid | left | right"),
    p("page-break-after", "multicol", "auto | always | avoid | left | right"),
    p("page-break-inside", "multicol", "auto | avoid"),
    inh("orphans", "multicol", "<integer [1,∞]>"),
    inh("widows", "multicol", "<integer [1,∞]>"),
    // Lines in the gaps of grids, flex boxes and columns.
    p("column-rule", "gaps", RULES),
    p("column-rule-width", "gaps", RULE_WIDTHS),
    p("column-rule-style", "gaps", RULE_STYLES),
    p("column-rule-color", "gaps", RULE_COLORS),
    p("column-rule-break", "gaps", "normal | none | intersection"),
    p(
        "column-rule-visibility-items",
        "gaps",
        "normal | all | around | between",
    ),
    p("column-rule-inset", "gaps", RULE_INSETS),
    p(
        "column-rule-inset-cap",
        "gaps",
        "[<length> | <percentage> | overlap-join]{1,2}",
    ),
    p("column-rule-inset-cap-start", "gaps", RULE_INSET),
    p("column-rule-inset-cap-end", "gaps", RULE_INSET),
    p(
        "column-rule-inset-junction",
        "gaps",
        "[<length> | <percentage> | overlap-join]{1,2}",
    ),
    p("column-rule-inset-junction-start", "gaps", RULE_INSET),
    p("column-rule-inset-junction-end", "gaps", RULE_INSET),
    p("column-rule-inset-start", "gaps", RULE_INSET),
    p("column-rule-inset-end", "gaps", RULE_INSET),
    p("row-rule", "gaps", RULES),
    p("row-rule-width", "gaps", RULE_WIDTHS),
    p("row-rule-style", "gaps", RULE_STYLES),
    p("row-rule-color", "gaps", RULE_COLORS),
    p("row-rule-break", "gaps", "normal | none | intersection"),
    p("row-rule-visibility-items", "gaps", "normal | all | around | between"),
    p("row-rule-inset", "gaps", RULE_INSETS),
    p(
        "row-rule-inset-cap",
        "gaps",
        "[<length> | <percentage> | overlap-join]{1,2}",
    ),
    p("row-rule-inset-cap-start", "gaps", RULE_INSET),
    p("row-rule-inset-cap-end", "gaps", RULE_INSET),
    p(
        "row-rule-inset-junction",
        "gaps",
        "[<length> | <percentage> | overlap-join]{1,2}",
    ),
    p("row-rule-inset-junction-start", "gaps", RULE_INSET),
    p("row-rule-inset-junction-end", "gaps", RULE_INSET),
    p("row-rule-inset-start", "gaps", RULE_INSET),
    p("row-rule-inset-end", "gaps", RULE_INSET),
    p("rule", "gaps", RULES),
    p("rule-width", "gaps", RULE_WIDTHS),
    p("rule-style", "gaps", RULE_STYLES),
    p("rule-color", "gaps", RULE_COLORS),
    p("rule-break", "gaps", "normal | none | intersection"),
    p("rule-visibility-items", "gaps", "normal | all | around | between"),
    p("rule-inset", "gaps", RULE_INSETS),
    p(
        "rule-inset-cap",
        "gaps",
        "[<length> | <percentage> | overlap-join]{1,2}",
    ),
    p(
        "rule-inset-junction",
        "gaps",
        "[<length> | <percentage> | overlap-join]{1,2}",
    ),
    p("rule-inset-start", "gaps", RULE_INSET),
    p("rule-inset-end", "gaps", RULE_INSET),
    p("rule-overlap", "gaps", "row-over-column | column-over-row"),
    // Flex.
    p(
        "flex",
        "flex",
        "none | auto | initial | <grow> <shrink>? <basis>? | <basis>",
    ),
    p("flex-direction", "flex", "row | row-reverse | column | column-reverse"),
    p("flex-wrap", "flex", "nowrap | [wrap | wrap-reverse] || balance"),
    p("flex-flow", "flex", "<flex-direction> || <flex-wrap>"),
    p("flex-line-count", "flex", "<integer [1,inf]>"),
    p("flex-grow", "flex", "<number>"),
    p("flex-shrink", "flex", "<number>"),
    p("order", "flex", "<integer>"),
    p(
        "flex-basis",
        "flex",
        "content | <length> | <percentage> | auto | min-content | max-content | fit-content | fit-content(<length-percentage>) | stretch",
    ),
    p("justify-content", "flex", CONTENT),
    p("align-content", "flex", ALIGN_CONTENT),
    p("align-items", "flex", ALIGN_ITEMS),
    p(
        "align-self",
        "flex",
        "auto | normal | [safe | unsafe]? <start | end | self-start | self-end | flow-start | flow-end | flex-start | flex-end | \
         center> | [first | last]? baseline | stretch | anchor-center",
    ),
    p("place-content", "flex", "<align-content> <justify-content>?"),
    p("place-items", "flex", "<align-items> <justify-items>?"),
    p("place-self", "flex", "<align-self> <justify-self>?"),
    // Grid.
    p("grid-template-columns", "grid", TRACKS),
    p("grid-template-rows", "grid", TRACKS),
    p("grid-auto-columns", "grid", AUTO_TRACKS),
    p("grid-auto-rows", "grid", AUTO_TRACKS),
    p(
        "grid-template-areas",
        "grid",
        "none | <string>+, each a row of cells: an area's name or . for none",
    ),
    p(
        "grid-template",
        "grid",
        "none | <rows> / <columns> | [<line-names>? <string> <track-size>? <line-names>?]+ [/ <columns>]?",
    ),
    p(
        "grid",
        "grid",
        "<'grid-template'> | <rows> / [auto-flow && dense?] <'grid-auto-columns'>? | [auto-flow && dense?] \
         <'grid-auto-rows'>? / <columns>",
    ),
    p("grid-area", "grid", "<line> [/ <line>]{0,3}"),
    p("grid-column", "grid", "<line> [/ <line>]?"),
    p("grid-row", "grid", "<line> [/ <line>]?"),
    p("grid-column-start", "grid", LINE),
    p("grid-column-end", "grid", LINE),
    p("grid-row-start", "grid", LINE),
    p("grid-row-end", "grid", LINE),
    p("grid-auto-flow", "grid", "[row | column] || dense"),
    p(
        "fit-tolerance",
        "grid",
        "normal | <length [0,∞]> | <percentage [0,∞]> | infinite",
    ),
    p(
        "grid-lanes-direction",
        "grid",
        "normal | [row | column] || fill-reverse || track-reverse",
    ),
    p("grid-lanes-pack", "grid", "normal | dense"),
    p("justify-items", "grid", JUSTIFY_ITEMS),
    p(
        "justify-self",
        "grid",
        "auto | normal | [safe | unsafe]? <start | end | self-start | self-end | center | left | right> | [first | last]? \
         baseline | stretch | anchor-center",
    ),
    // Paint.
    p(
        "background",
        "paint",
        "[<gradient> || <bg-position> [/ <size>]? || <repeat> || <attachment> || <box> || <clip>]#, the last with a \
         <color> or only one | none",
    ),
    p("background-color", "paint", "<color>"),
    p(
        "background-image",
        "paint",
        "[<gradient> | url() | image-set()]# | none",
    ),
    p(
        "background-position",
        "paint",
        "<bg-position># (one to four values; edge offsets supported)",
    ),
    p(
        "background-size",
        "paint",
        "[[<length> | auto]{1,2} | cover | contain]#",
    ),
    p(
        "background-repeat",
        "paint",
        "[repeat-x | repeat-y | [repeat | no-repeat | round | space]{1,2}]#",
    ),
    p(
        "background-position-x",
        "paint",
        "[center | [left | right]? <length-percentage>?]#",
    ),
    p(
        "background-position-y",
        "paint",
        "[center | [top | bottom]? <length-percentage>?]#",
    ),
    p(
        "background-clip",
        "paint",
        "[border-box | padding-box | content-box | text]#",
    ),
    p(
        "background-origin",
        "paint",
        "[border-box | padding-box | content-box]#",
    ),
    p("background-attachment", "paint", "[scroll | fixed | local]#"),
    p(
        "background-blend-mode",
        "paint",
        "[normal | multiply | screen | overlay | darken | lighten | color-dodge | color-burn | hard-light | \
         soft-light | difference | exclusion | hue | saturation | color | luminosity]#",
    ),
    p("border", "paint", BORDER),
    p(
        "outline",
        "paint",
        "[thin | medium | thick | <length>] || <outline-style> || <color>",
    ),
    p("outline-width", "paint", LINE_WIDTH),
    p(
        "outline-style",
        "paint",
        "none | solid | dashed | dotted | double | groove | ridge | inset | outset | auto",
    ),
    p("outline-color", "paint", "<color> | auto"),
    p("outline-offset", "paint", "<length>"),
    p("border-top", "paint", BORDER),
    p("border-right", "paint", BORDER),
    p("border-bottom", "paint", BORDER),
    p("border-left", "paint", BORDER),
    p("border-width", "paint", "[thin | medium | thick | <length>]{1,4}"),
    p(
        "border-style",
        "paint",
        "[none | solid | dashed | dotted | double | groove | ridge | inset | outset]{1,4}",
    ),
    p("border-color", "paint", "<color>{1,4}"),
    p("border-top-width", "paint", LINE_WIDTH),
    p("border-right-width", "paint", LINE_WIDTH),
    p("border-bottom-width", "paint", LINE_WIDTH),
    p("border-left-width", "paint", LINE_WIDTH),
    p("border-top-style", "paint", BORDER_STYLE),
    p("border-right-style", "paint", BORDER_STYLE),
    p("border-bottom-style", "paint", BORDER_STYLE),
    p("border-left-style", "paint", BORDER_STYLE),
    p("border-top-color", "paint", "<color>"),
    p("border-right-color", "paint", "<color>"),
    p("border-bottom-color", "paint", "<color>"),
    p("border-left-color", "paint", "<color>"),
    p(
        "border-radius",
        "paint",
        "[<length> | <percentage>]{1,4} [/ [<length> | <percentage>]{1,4}]?",
    ),
    p("border-top-left-radius", "paint", RADIUS),
    p("border-top-right-radius", "paint", RADIUS),
    p("border-bottom-right-radius", "paint", RADIUS),
    p("border-bottom-left-radius", "paint", RADIUS),
    p("corner-shape", "paint", CORNER_SHAPES),
    p("corner-top-left-shape", "paint", CORNER_SHAPE),
    p("corner-top-right-shape", "paint", CORNER_SHAPE),
    p("corner-bottom-right-shape", "paint", CORNER_SHAPE),
    p("corner-bottom-left-shape", "paint", CORNER_SHAPE),
    p("corner-start-start-shape", "paint", CORNER_SHAPE),
    p("corner-start-end-shape", "paint", CORNER_SHAPE),
    p("corner-end-end-shape", "paint", CORNER_SHAPE),
    p("corner-end-start-shape", "paint", CORNER_SHAPE),
    p("corner-top-shape", "paint", CORNER_SHAPE_PAIR),
    p("corner-right-shape", "paint", CORNER_SHAPE_PAIR),
    p("corner-bottom-shape", "paint", CORNER_SHAPE_PAIR),
    p("corner-left-shape", "paint", CORNER_SHAPE_PAIR),
    p("corner-block-start-shape", "paint", CORNER_SHAPE_PAIR),
    p("corner-block-end-shape", "paint", CORNER_SHAPE_PAIR),
    p("corner-inline-start-shape", "paint", CORNER_SHAPE_PAIR),
    p("corner-inline-end-shape", "paint", CORNER_SHAPE_PAIR),
    p("border-block", "paint", BORDER),
    p("border-inline", "paint", BORDER),
    p("border-block-start", "paint", BORDER),
    p("border-block-end", "paint", BORDER),
    p("border-inline-start", "paint", BORDER),
    p("border-inline-end", "paint", BORDER),
    p("border-block-width", "paint", "[thin | medium | thick | <length>]{1,2}"),
    p(
        "border-inline-width",
        "paint",
        "[thin | medium | thick | <length>]{1,2}",
    ),
    p("border-block-start-width", "paint", LINE_WIDTH),
    p("border-block-end-width", "paint", LINE_WIDTH),
    p("border-inline-start-width", "paint", LINE_WIDTH),
    p("border-inline-end-width", "paint", LINE_WIDTH),
    p("border-block-style", "paint", "<border-style>{1,2}"),
    p("border-inline-style", "paint", "<border-style>{1,2}"),
    p("border-block-start-style", "paint", BORDER_STYLE),
    p("border-block-end-style", "paint", BORDER_STYLE),
    p("border-inline-start-style", "paint", BORDER_STYLE),
    p("border-inline-end-style", "paint", BORDER_STYLE),
    p("border-block-color", "paint", "<color>{1,2}"),
    p("border-inline-color", "paint", "<color>{1,2}"),
    p("border-block-start-color", "paint", "<color>"),
    p("border-block-end-color", "paint", "<color>"),
    p("border-inline-start-color", "paint", "<color>"),
    p("border-inline-end-color", "paint", "<color>"),
    p("border-start-start-radius", "paint", RADIUS),
    p("border-start-end-radius", "paint", RADIUS),
    p("border-end-start-radius", "paint", RADIUS),
    p("border-end-end-radius", "paint", RADIUS),
    p(
        "box-shadow",
        "paint",
        "none | [inset? <x> <y> <blur>? <spread>? <color>?]#",
    ),
    p("opacity", "paint", "<number> | <percentage>"),
    p("isolation", "paint", "auto | isolate"),
    p("anchor-name", "box", "none | <dashed-ident>#"),
    p("position-anchor", "box", "auto | none | normal | <dashed-ident>"),
    p("anchor-scope", "box", "none | all | <dashed-ident>#"),
    p(
        "position-area",
        "box",
        "none | [left | center | right | span-left | span-right | x-start | x-end | span-x-start | span-x-end | \
         inline-start | inline-end | span-inline-start | span-inline-end | span-all] || [top | center | bottom | \
         span-top | span-bottom | y-start | y-end | span-y-start | span-y-end | block-start | block-end | \
         span-block-start | span-block-end | span-all] | [start | center | end | span-start | span-end | \
         span-all]{1,2}, and the self- forms",
    ),
    p(
        "position-try-fallbacks",
        "box",
        "none | [[<dashed-ident> || [flip-block || flip-inline || flip-start || flip-x || flip-y]] | <position-area>]#",
    ),
    p(
        "position-try-order",
        "box",
        "normal | most-width | most-height | most-block-size | most-inline-size",
    ),
    p(
        "position-visibility",
        "paint",
        "always | [anchors-valid || anchors-visible || no-overflow]",
    ),
    p(
        "position-try",
        "box",
        "<'position-try-order'>? <'position-try-fallbacks'>",
    ),
    p("view-transition-name", "paint", "none | match-element | <custom-ident>"),
    p("view-transition-class", "paint", "none | <custom-ident>+"),
    p(
        "mix-blend-mode",
        "paint",
        "plus-lighter | normal | multiply | screen | overlay | darken | lighten | color-dodge | color-burn | hard-light | soft-light | difference | exclusion | hue | saturation | color | luminosity",
    ),
    p("filter", "paint", "none | <filter-function>+"),
    // Both filter lists share the Animatable registry and Filter Effects interpolation.
    p("backdrop-filter", "paint", "none | <filter-function>+"),
    p("effect", "paint", "none | <custom-ident>#"),
    p("appearance", "paint", "auto | host(<custom-ident>)"),
    // How far the panel an app shows the page on goes around its reader. The app bends it: a page in a window is flat.
    p("-ruin-host-bend", "paint", "auto | [[x | y | dome] && <angle>]"),
    p("-ruin-bend", "paint", "auto | [[x | y | dome] && <angle>]"),
    p(
        "transform",
        "paint",
        "none | [translate() | translateX() | translateY() | translateZ() | translate3d() | scale() | scaleX() | scaleY() | scaleZ() | scale3d() | rotate() | rotateX() | rotateY() | rotateZ() | rotate3d() | skew() | skewX() | skewY() | perspective() | matrix() | matrix3d()]+",
    ),
    p(
        "translate",
        "paint",
        "none | <length-percentage> [<length-percentage> <length>?]?",
    ),
    p(
        "rotate",
        "paint",
        "none | <angle> | [x | y | z | <number>{3}] && <angle>",
    ),
    p("scale", "paint", "none | [<number> | <percentage>]{1,3}"),
    p(
        "transform-origin",
        "paint",
        "[left | center | right | <length-percentage>] [top | center | bottom | <length-percentage>]?",
    ),
    p("perspective", "paint", "none | <length>"),
    p("-ruin-spatial", "paint", "none | page"),
    p(
        "perspective-origin",
        "paint",
        "[left | center | right | <length>] [top | center | bottom | <length>]?",
    ),
    p("backface-visibility", "paint", "visible | hidden"),
    p("transform-style", "paint", "flat | preserve-3d"),
    p(
        "transform-box",
        "paint",
        "content-box | border-box | fill-box | stroke-box | view-box",
    ),
    p(
        "offset-path",
        "paint",
        "none | [ray() | path() | inset() | circle() | ellipse() | polygon()] || <coord-box>",
    ),
    p("offset-distance", "paint", "<length-percentage>"),
    p("offset-rotate", "paint", "[auto | reverse] || <angle>"),
    p("offset-anchor", "paint", "auto | <position>"),
    p("offset-position", "paint", "normal | auto | <position>"),
    p(
        "offset",
        "paint",
        "[<'offset-position'>? [<'offset-path'> [<'offset-distance'> || <'offset-rotate'>]?]?]! [/ <'offset-anchor'>]?",
    ),
    p(
        "clip-path",
        "paint",
        "none | url(#id) | <basic-shape> || <geometry-box>: inset(), xywh(), rect(), circle(), ellipse(), polygon(), path() or shape(), in the margin-, border-, half-border-, padding-, content-, fill-, stroke- or view-box, or that box alone",
    ),
    p(
        "clip",
        "paint",
        "auto | rect(<top>, <right>, <bottom>, <left>): each a <length> or auto, of a box that's absolute or fixed",
    ),
    p(
        "mask",
        "paint",
        "<image> || <position> [/ <size>]? || <repeat> || <box> [<box> | no-clip]? || <composite> || <mode>, for each layer",
    ),
    p("mask-image", "paint", "[none | url(#id) of a mask | <image>]#"),
    p("mask-type", "paint", "luminance | alpha"),
    p("mask-position", "paint", "<bg-position>#"),
    p("mask-size", "paint", "[[<length> | auto]{1,2} | cover | contain]#"),
    p(
        "mask-repeat",
        "paint",
        "[repeat-x | repeat-y | [repeat | no-repeat | round | space]{1,2}]#",
    ),
    p(
        "mask-origin",
        "paint",
        "[border-box | padding-box | content-box | fill-box | stroke-box | view-box]#",
    ),
    p(
        "mask-clip",
        "paint",
        "[border-box | padding-box | content-box | fill-box | stroke-box | view-box | no-clip]#",
    ),
    p("mask-mode", "paint", "[match-source | alpha | luminance]#"),
    p("mask-composite", "paint", "[add | subtract | intersect | exclude]#"),
    // Text.
    inh("color", "text", "<color>"),
    inh(
        "font-family",
        "text",
        "[<family-name> | sans-serif | serif | monospace | system-ui]#",
    ),
    inh(
        "font-size",
        "text",
        "<length> | <percentage> | xx-small | x-small | small | medium | large | x-large | xx-large | smaller | larger | math",
    ),
    inh(
        "font-weight",
        "text",
        "normal | bold | bolder | lighter | <number 1-1000>",
    ),
    inh(
        "font-style",
        "text",
        "normal | italic | oblique <angle [-90deg,90deg]>?",
    ),
    inh(
        "font-width",
        "text",
        "normal | <percentage [0,∞]> | ultra-condensed | extra-condensed | condensed | semi-condensed | semi-expanded | expanded | extra-expanded | ultra-expanded",
    ),
    inh("font-stretch", "text", "<'font-width'>"),
    inh(
        "font-size-adjust",
        "text",
        "none | [ex-height | cap-height | ch-width | ic-width | ic-height]? [from-font | <number [0,∞]>]",
    ),
    inh("font-optical-sizing", "text", "auto | none"),
    inh(
        "font-palette",
        "text",
        "normal | light | dark | <dashed-ident> | palette-mix([in <color space> [<hue> hue]?,]? [<'font-palette'> && <percentage [0,100]>?]#)",
    ),
    inh(
        "font-variation-settings",
        "text",
        "normal | [<string (4 printable ASCII characters)> <number>]#",
    ),
    inh(
        "font-synthesis",
        "text",
        "none | [weight || [style | oblique-only] || small-caps || position]",
    ),
    inh("font-synthesis-weight", "text", "auto | none"),
    inh("font-synthesis-style", "text", "auto | none | oblique-only"),
    inh("font-synthesis-small-caps", "text", "auto | none"),
    inh("font-synthesis-position", "text", "auto | none"),
    inh(
        "font",
        "text",
        "[<font-style> || <font-weight> || small-caps || <font-width keyword> || normal]? <font-size>[/<line-height>]? <font-family>",
    ),
    inh("line-height", "text", "normal | <number> | <length> | <percentage>"),
    inh(
        "text-align",
        "text",
        "start | end | left | right | center | justify | -webkit-left | -webkit-right | -webkit-center",
    ),
    inh(
        "text-align-last",
        "text",
        "auto | start | end | left | right | center | justify",
    ),
    inh("text-justify", "text", "auto | none | inter-word | inter-character"),
    inh("direction", "text", "ltr | rtl"),
    p(
        "unicode-bidi",
        "text",
        "normal | embed | isolate | bidi-override | isolate-override | plaintext",
    ),
    inh(
        "writing-mode",
        "text",
        "horizontal-tb | vertical-rl | vertical-lr | sideways-rl | sideways-lr",
    ),
    inh("text-orientation", "text", "mixed | upright | sideways"),
    inh("text-combine-upright", "text", "none | all"),
    inh(
        "white-space",
        "text",
        "normal | pre | pre-wrap | pre-line | <'white-space-collapse'> || <'text-wrap-mode'>",
    ),
    inh(
        "white-space-collapse",
        "text",
        "collapse | discard | preserve | preserve-breaks | preserve-spaces | break-spaces",
    ),
    inh("text-wrap", "text", "<'text-wrap-mode'> || <'text-wrap-style'>"),
    inh("text-wrap-mode", "text", "wrap | nowrap"),
    // `stable` is `auto`'s breaks, which don't move with later edits already.
    inh("text-wrap-style", "text", "auto | balance | pretty | stable"),
    inh("tab-size", "text", "<number [0,∞]> | <length [0,∞]>"),
    // Percentages aren't: a leaf's runs are built before its block's width is known.
    inh("text-indent", "text", "<length-percentage> && each-line?"),
    // `auto` is `manual`: there are no hyphenation dictionaries.
    inh("hyphens", "text", "none | manual | auto"),
    inh("hyphenate-character", "text", "auto | <string>"),
    inh("hyphenate-limit-chars", "text", "[ auto | <integer [1,∞]> ]{1,3}"),
    inh("line-break", "text", "auto | loose | normal | strict | anywhere"),
    inh("overflow-wrap", "text", "normal | break-word | anywhere"),
    inh("word-wrap", "text", "normal | break-word | anywhere"),
    inh(
        "word-break",
        "text",
        "normal | keep-all | break-all | break-word | manual",
    ),
    inh("text-shadow", "text", "none | [<color>? <x> <y> <blur>?]#"),
    p("text-overflow", "text", "clip | ellipsis"),
    p(
        "line-clamp",
        "text",
        "none | [<'max-lines'> || <'block-ellipsis'>] -webkit-legacy?",
    ),
    p("max-lines", "text", "<integer [1,∞]> || auto"),
    inh("block-ellipsis", "text", "no-ellipsis | ellipsis | <string>"),
    p("continue", "text", "normal | collapse | -webkit-legacy"),
    p("-webkit-line-clamp", "text", "none | <integer [1,∞]>"),
    p(
        "-webkit-box-orient",
        "flex",
        "horizontal | vertical | inline-axis | block-axis",
    ),
    inh(
        "text-fit",
        "text",
        "[ none | grow | shrink ] [ consistent | per-line | per-line-all | box ]? <percentage>?",
    ),
    inh("letter-spacing", "text", "normal | <length>"),
    inh("word-spacing", "text", "normal | <length>"),
    p(
        "vertical-align",
        "text",
        "[first | last] || <baseline | sub | super | text-top | text-bottom | middle | top | bottom | <length> | \
         <percentage>>",
    ),
    p("baseline-source", "text", "auto | first | last"),
    inh(
        "text-transform",
        "text",
        "none | uppercase | lowercase | capitalize | math-auto",
    ),
    inh(
        "font-feature-settings",
        "text",
        "normal | [<string (4 printable ASCII characters)> [on | off | <integer [0,∞]>]?]#",
    ),
    inh("font-language-override", "text", "normal | <string>"),
    inh("font-kerning", "text", "auto | normal | none"),
    inh(
        "font-variant-ligatures",
        "text",
        "normal | none | [[common-ligatures | no-common-ligatures] || [discretionary-ligatures | no-discretionary-ligatures] || [historical-ligatures | no-historical-ligatures] || [contextual | no-contextual]]",
    ),
    inh(
        "font-variant-caps",
        "text",
        "normal | small-caps | all-small-caps | petite-caps | all-petite-caps | unicase | titling-caps",
    ),
    inh("font-variant-position", "text", "normal | sub | super"),
    inh(
        "font-variant-east-asian",
        "text",
        "normal | [[jis78 | jis83 | jis90 | jis04 | simplified | traditional] || [full-width | proportional-width] || ruby]",
    ),
    inh(
        "font-variant-alternates",
        "text",
        "normal | [historical-forms || stylistic(<name>) || styleset(<name>#) || character-variant(<name>#) || swash(<name>) || ornaments(<name>) || annotation(<name>)]",
    ),
    inh(
        "font-variant",
        "text",
        "normal | none | [[common-ligatures | no-common-ligatures] || [discretionary-ligatures | no-discretionary-ligatures] || [historical-ligatures | no-historical-ligatures] || [contextual | no-contextual] || [small-caps | all-small-caps | petite-caps | all-petite-caps | unicase | titling-caps] || [sub | super] || [lining-nums | oldstyle-nums] || [proportional-nums | tabular-nums] || [diagonal-fractions | stacked-fractions] || ordinal || slashed-zero || [jis78 | jis83 | jis90 | jis04 | simplified | traditional] || [full-width | proportional-width] || ruby || historical-forms || stylistic(<name>) || styleset(<name>#) || character-variant(<name>#) || swash(<name>) || ornaments(<name>) || annotation(<name>)]",
    ),
    inh(
        "font-variant-numeric",
        "text",
        "normal | [lining-nums | oldstyle-nums] || [proportional-nums | tabular-nums] || [diagonal-fractions | stacked-fractions] || ordinal || slashed-zero",
    ),
    p(
        "content",
        "text",
        "normal | none | [<string> | attr(<name>) | <image> | open-quote | close-quote | no-open-quote | no-close-quote | counter(<name> [, <style>]?) | counters(<name>, <string> [, <style>]?)]+ [/ [<string> | attr(<name>)]+]?",
    ),
    p(
        "counter-reset",
        "text",
        "none | [[<counter-name> | reversed(<counter-name>)] <integer>?]+",
    ),
    p("counter-increment", "text", "none | [<counter-name> <integer>?]+"),
    p("counter-set", "text", "none | [<counter-name> <integer>?]+"),
    inh(
        "list-style-type",
        "lists",
        "none | <counter-style-name> | <string> | symbols([cyclic | numeric | alphabetic | symbolic | fixed]? <string>+)",
    ),
    inh("list-style-position", "lists", "inside | outside"),
    inh("list-style-image", "lists", "none | <url> | <gradient> | image-set()"),
    inh(
        "list-style",
        "lists",
        "<list-style-position> || <list-style-image> || <list-style-type>",
    ),
    inh("quotes", "text", "auto | none | [<string> <string>]+"),
    // Ruby.
    inh(
        "ruby-position",
        "ruby",
        "[alternate || [over | under]] | inter-character",
    ),
    inh("ruby-align", "ruby", "start | center | space-between | space-around"),
    inh("ruby-merge", "ruby", "separate | merge | auto"),
    // Tables.
    p("table-layout", "tables", "auto | fixed"),
    inh("border-collapse", "tables", "separate | collapse"),
    inh("border-spacing", "tables", "<length [0,∞]>{1,2}"),
    inh("caption-side", "tables", "top | bottom"),
    inh("empty-cells", "tables", "show | hide"),
    // Math.
    inh("math-style", "math", "normal | compact"),
    inh("math-shift", "math", "normal | compact"),
    inh("math-depth", "math", "auto-add | add(<integer>) | <integer>"),
    // Inline layout: trimming a block's first and last lines to its text's edges. `ink` is Ruin's own: the
    // edges of the glyphs drawn.
    p("text-box", "text", "normal | <'text-box-trim'> || <'text-box-edge'>"),
    p("text-box-trim", "text", "none | trim-start | trim-end | trim-both"),
    inh(
        "text-box-edge",
        "text",
        "auto | text | ideographic | ideographic-ink | ink | [text | cap | ex | ideographic | ideographic-ink | ink] [text | alphabetic | ideographic | ideographic-ink | ink]",
    ),
    p(
        "text-decoration",
        "text",
        "<text-decoration-line> || <text-decoration-style> || <color> || <text-decoration-thickness>",
    ),
    p(
        "text-decoration-line",
        "text",
        "none | [underline || overline || line-through]",
    ),
    p("text-decoration-color", "text", "<color>"),
    p(
        "text-decoration-thickness",
        "text",
        "auto | from-font | <length-percentage> | thin | medium | thick",
    ),
    p(
        "text-decoration-style",
        "text",
        "solid | double | dotted | dashed | wavy",
    ),
    inh("text-underline-offset", "text", "auto | <length-percentage>"),
    inh(
        "text-underline-position",
        "text",
        "auto | [from-font | under] || [left | right]",
    ),
    inh("text-decoration-skip-ink", "text", "auto | none | all"),
    inh(
        "text-emphasis-style",
        "text",
        "none | [[filled | open] || [dot | circle | double-circle | triangle | sesame]] | <string>",
    ),
    inh("text-emphasis-color", "text", "<color>"),
    inh("text-emphasis-position", "text", "[over | under] && [right | left]?"),
    inh(
        "text-emphasis",
        "text",
        "<text-emphasis-style> || <text-emphasis-color>",
    ),
    // Images.
    p("object-fit", "paint", "fill | contain | cover | none | scale-down"),
    p("object-position", "paint", "<position>"),
    inh(
        "image-rendering",
        "paint",
        "auto | smooth | high-quality | pixelated | crisp-edges",
    ),
    inh("image-orientation", "paint", "from-image | none"),
    inh("-ruin-box-rendering", "paint", "auto | crisp-edges"),
    p("image-tint", "paint", "none | <color>"),
    inh(
        "color-scheme",
        "paint",
        "normal | [light | dark | <custom-ident>]+ && only?",
    ),
    inh("accent-color", "paint", "auto | <color>"),
    inh("print-color-adjust", "paint", "economy | exact"),
    inh("forced-color-adjust", "paint", "auto | none | preserve-parent-color"),
    p(
        "border-image",
        "paint",
        "<'border-image-source'> || <'border-image-slice'> [/ <'border-image-width'> | / <'border-image-width'>? / <'border-image-outset'>]? || <'border-image-repeat'>",
    ),
    p(
        "border-image-source",
        "paint",
        "none | <url> | <gradient> | image-set()",
    ),
    p("border-image-slice", "paint", "[<number> | <percentage>]{1,4} && fill?"),
    p(
        "border-image-width",
        "paint",
        "[<length> | <percentage> | <number> | auto]{1,4}",
    ),
    p("border-image-outset", "paint", "[<length> | <number>]{1,4}"),
    p(
        "border-image-repeat",
        "paint",
        "[stretch | repeat | round | space]{1,2}",
    ),
    // Interaction.
    inh("visibility", "interaction", "visible | hidden | collapse"),
    inh(
        "cursor",
        "interaction",
        "auto | default | pointer | text | move | grab | not-allowed | ...",
    ),
    inh("pointer-events", "interaction", "auto | none"),
    inh("user-select", "interaction", "auto | none | text"),
    inh("window-drag", "interaction", "none | move"),
    p(
        "will-change",
        "paint",
        "auto | [scroll-position | contents | <custom-ident>]#",
    ),
    inh("app-region", "interaction", "none | drag | no-drag"),
    inh("-webkit-app-region", "interaction", "none | drag | no-drag"),
    inh("caret-color", "interaction", "auto | <color>"),
    p(
        "touch-action",
        "interaction",
        "auto | none | [pan-x || pan-y || pinch-zoom] | manipulation",
    ),
    // Svg: also presentation attributes of svg elements.
    inh("fill", "svg", "none | <color> | url(#id) [none | <color>]?"),
    inh("fill-rule", "svg", "nonzero | evenodd"),
    inh("clip-rule", "svg", "nonzero | evenodd"),
    inh("fill-opacity", "svg", "<number> | <percentage>"),
    inh("stroke", "svg", "none | <color>"),
    inh("stroke-width", "svg", "<number> | <length> | <percentage>"),
    inh("stroke-linecap", "svg", "butt | round | square"),
    inh("stroke-linejoin", "svg", "miter | round | bevel"),
    inh("stroke-miterlimit", "svg", "<number>"),
    inh("stop-color", "svg", "<color>"),
    inh("stop-opacity", "svg", "<number> | <percentage>"),
    inh(
        "stroke-dasharray",
        "svg",
        "none | [<length> | <percentage> | <number>]#",
    ),
    inh("stroke-dashoffset", "svg", "<length> | <percentage> | <number>"),
    inh("stroke-opacity", "svg", "<number> | <percentage>"),
    p("vector-effect", "svg", "none | non-scaling-stroke"),
    p("cx", "svg", "<length> | <percentage>"),
    p("cy", "svg", "<length> | <percentage>"),
    p("r", "svg", "<length> | <percentage>"),
    p("rx", "svg", "<length> | <percentage> | auto"),
    p("ry", "svg", "<length> | <percentage> | auto"),
    p("x", "svg", "<length> | <percentage>"),
    p("y", "svg", "<length> | <percentage>"),
    inh("paint-order", "svg", "normal | [fill || stroke || markers]"),
    inh("marker", "svg", "none | <url>"),
    inh("marker-start", "svg", "none | <url>"),
    inh("marker-mid", "svg", "none | <url>"),
    inh("marker-end", "svg", "none | <url>"),
    inh("text-anchor", "svg", "start | middle | end"),
    inh(
        "dominant-baseline",
        "svg",
        "auto | alphabetic | middle | central | hanging | text-top | text-bottom | ...",
    ),
    p(
        "transition",
        "motion",
        "none | [<property>? || <duration> || <easing> || <delay> || [normal | allow-discrete]]#",
    ),
    p("transition-property", "motion", "none | [all | <property>]#"),
    p("transition-duration", "motion", "<time>#"),
    p("transition-delay", "motion", "<time>#"),
    p(
        "transition-timing-function",
        "motion",
        "[linear | ease | ease-in | ease-out | ease-in-out | step-start | step-end | cubic-bezier() | steps() | linear()]#",
    ),
    p("transition-behavior", "motion", "[normal | allow-discrete]#"),
    p(
        "animation",
        "motion",
        "[<name> || <duration> || <easing> || <delay> || <count> || <direction> || <fill-mode> || <play-state>]#",
    ),
    p("animation-name", "motion", "[none | <name>]#"),
    p("animation-duration", "motion", "[auto | <time>]#"),
    p(
        "animation-timing-function",
        "motion",
        "[linear | ease | ease-in | ease-out | ease-in-out | step-start | step-end | cubic-bezier() | steps() | linear()]#",
    ),
    p("animation-delay", "motion", "<time>#"),
    p("animation-iteration-count", "motion", "[infinite | <number>]#"),
    p(
        "animation-direction",
        "motion",
        "[normal | reverse | alternate | alternate-reverse]#",
    ),
    p("animation-fill-mode", "motion", "[none | forwards | backwards | both]#"),
    p("animation-play-state", "motion", "[running | paused]#"),
    p(
        "animation-timeline",
        "motion",
        "[auto | none | <dashed-ident> | scroll([root | nearest | self] || [block | inline | x | y]) | view([block | inline | x | y] || [auto | <length-percentage>]{1,2})]#",
    ),
    p(
        "animation-range",
        "motion",
        "[<'animation-range-start'> <'animation-range-end'>?]#",
    ),
    p(
        "animation-range-start",
        "motion",
        "[normal | <length-percentage> | <timeline-range-name> <length-percentage>?]#",
    ),
    p(
        "animation-range-end",
        "motion",
        "[normal | <length-percentage> | <timeline-range-name> <length-percentage>?]#",
    ),
    p("animation-composition", "motion", "[replace | add | accumulate]#"),
    p(
        "scroll-timeline",
        "motion",
        "[<'scroll-timeline-name'> <'scroll-timeline-axis'>?]#",
    ),
    p("scroll-timeline-name", "motion", "[none | <dashed-ident>]#"),
    p("scroll-timeline-axis", "motion", "[block | inline | x | y]#"),
    p(
        "view-timeline",
        "motion",
        "[<'view-timeline-name'> [<'view-timeline-axis'> || <'view-timeline-inset'>]?]#",
    ),
    p("view-timeline-name", "motion", "[none | <dashed-ident>]#"),
    p("view-timeline-axis", "motion", "[block | inline | x | y]#"),
    p("view-timeline-inset", "motion", "[[auto | <length-percentage>]{1,2}]#"),
    p("timeline-scope", "motion", "none | all | <dashed-ident>#"),
    p(
        "animation-trigger",
        "motion",
        "[none | [<dashed-ident> <animation-action>+]+]# where <animation-action> = none | play | play-once | play-forwards | play-backwards | pause | reset | replay",
    ),
    p(
        "timeline-trigger",
        "motion",
        "none | [<'timeline-trigger-name'> <'timeline-trigger-source'> [<'timeline-trigger-activation-range'> [/ <'timeline-trigger-active-range'>]?]?]#",
    ),
    p("timeline-trigger-name", "motion", "[none | <dashed-ident>]#"),
    p(
        "timeline-trigger-source",
        "motion",
        "[auto | none | <dashed-ident> | scroll([<scroller> || <axis>]?) | view([<axis> || <'view-timeline-inset'>]?)]#",
    ),
    p(
        "timeline-trigger-activation-range",
        "motion",
        "[<'timeline-trigger-activation-range-start'> <'timeline-trigger-activation-range-end'>?]#",
    ),
    p(
        "timeline-trigger-activation-range-start",
        "motion",
        "[normal | <length-percentage> | <timeline-range-name> <length-percentage>?]#",
    ),
    p(
        "timeline-trigger-activation-range-end",
        "motion",
        "[normal | <length-percentage> | <timeline-range-name> <length-percentage>?]#",
    ),
    p(
        "timeline-trigger-active-range",
        "motion",
        "[<'timeline-trigger-active-range-start'> <'timeline-trigger-active-range-end'>?]#",
    ),
    p(
        "timeline-trigger-active-range-start",
        "motion",
        "[auto | normal | <length-percentage> | <timeline-range-name> <length-percentage>?]#",
    ),
    p(
        "timeline-trigger-active-range-end",
        "motion",
        "[auto | normal | <length-percentage> | <timeline-range-name> <length-percentage>?]#",
    ),
    p(
        "timeline-trigger-range",
        "motion",
        "[<'timeline-trigger-activation-range'> [/ <'timeline-trigger-active-range'>]?]#",
    ),
    p(
        "event-trigger",
        "motion",
        "none | [<'event-trigger-name'> <'event-trigger-source'>]#",
    ),
    p("event-trigger-name", "motion", "[none | <dashed-ident>]#"),
    p(
        "event-trigger-source",
        "motion",
        "[none | [click() | dblclick() | pointerenter() | pointerleave() | pointerdown() | pointerup() | keypress(<string>?) | focusin() | focusout() | input() | change()]+ [/ <event>+]?]#",
    ),
    p("trigger-scope", "motion", "none | all | <dashed-ident>#"),
    p("nav-up", "interaction", "auto | <id> [current | root | <target-name>]?"),
    p(
        "nav-right",
        "interaction",
        "auto | <id> [current | root | <target-name>]?",
    ),
    p(
        "nav-down",
        "interaction",
        "auto | <id> [current | root | <target-name>]?",
    ),
    p(
        "nav-left",
        "interaction",
        "auto | <id> [current | root | <target-name>]?",
    ),
    p("-ruin-spatial-navigation-contain", "interaction", "auto | contain"),
    inh("-webkit-text-fill-color", "text", "<color>"),
    inh("-webkit-text-stroke", "text", "<line-width> || <color>"),
    inh("-webkit-text-stroke-width", "text", "<line-width>"),
    inh("-webkit-text-stroke-color", "text", "<color>"),
];

/// Properties Ruin deliberately leaves out, and what to use instead.
pub const UNSUPPORTED: &[(&str, &str)] = &[(
    "box-decoration-break",
    "an inline element's lines are sliced, each fragment drawing its background in its own box; clone \
         would need line layout to give every fragment its own border and padding",
)];

pub fn spec(name: &str) -> Option<&'static PropSpec> {
    const NAMES: [&str; PROPERTIES.len()] = {
        let mut names = [""; PROPERTIES.len()];
        let mut i = 0;
        while i < names.len() {
            names[i] = PROPERTIES[i].name;
            i += 1;
        }
        names
    };
    static INDEX: Names<2048> = Names::new(&NAMES);
    INDEX.find(name, |i| PROPERTIES[i].name).map(|i| &PROPERTIES[i])
}

/// Checks a property name: its spec, or why it can't be used.
pub fn lookup(name: &str) -> Result<&'static PropSpec, DeclError> {
    if let Some(s) = spec(name) {
        return match s.status {
            Status::Supported => Ok(s),
            Status::Planned(m) => Err(DeclError::Planned { milestone: m }),
        };
    }
    if let Some((_, reason)) = UNSUPPORTED
        .iter()
        .find(|(n, _)| *n == name || name.starts_with(&format!("{n}-")))
    {
        return Err(DeclError::Unsupported { reason });
    }
    if name.starts_with('-') {
        return Err(DeclError::Unsupported {
            reason: "this vendor-prefixed property is not supported; `ruin spec` lists supported and planned names",
        });
    }
    if name.starts_with("animation") || name.starts_with("transform-") {
        return Err(DeclError::Planned { milestone: "M3" });
    }
    if name.starts_with("background-") {
        return Err(DeclError::Planned { milestone: "M1" });
    }
    // Only proposed for CSS, and Ruin has it with its prefix.
    let ours = |p: &&PropSpec| p.name.strip_prefix("-ruin-") == Some(name);
    if let Some(p) = PROPERTIES.iter().find(ours) {
        return Err(DeclError::Unknown {
            suggestion: Some(p.name),
        });
    }
    Err(DeclError::Unknown {
        // A real property isn't a typo of another.
        suggestion: (!not_yet(name))
            .then(|| crate::dom::diag::suggest(name, PROPERTIES.iter().map(|p| p.name)))
            .flatten(),
    })
}
