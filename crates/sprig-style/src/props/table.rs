//! The property table: every property Sprig knows, its syntax and milestone, and the ones it never will.

use super::*;

/// A property Sprig knows.
pub struct PropSpec {
    pub name: &'static str,
    pub group: &'static str,
    /// Property-specific values, in CSS value-definition style. Every supported property also accepts
    /// `inherit`, `initial`, `unset`, `revert` (origin rollback) and `revert-layer`.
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
pub(crate) const LEN_AUTO: &str = "<length> | <percentage> | auto";
pub(crate) const SIZE: &str = "<length> | <percentage> | auto | min-content | max-content | fit-content | stretch";
pub(crate) const MAX_SIZE: &str = "<length> | <percentage> | none | min-content | max-content | fit-content | stretch";
pub(crate) const CONTENT: &str = "[safe | unsafe]? <start | end | flex-start | flex-end | center | left | right> | stretch | \
     space-between | space-around | space-evenly | normal";
pub(crate) const ITEMS: &str = "[safe | unsafe]? <start | end | self-start | self-end | flex-start | flex-end | center | left | \
     right> | baseline | stretch | normal";

pub(crate) const BORDER_STYLE: &str = "none | solid | dashed | dotted | double | groove | ridge | inset | outset";
pub(crate) const AUTO_TRACKS: &str = "<track-size>+ where <track-size> = <length> | <percentage> | <flex> | auto | min-content | max-content | minmax(<min>, <max>) | fit-content(<length>)";
pub(crate) const TRACKS: &str = "none | [<line-names>? <track>]+ <line-names>? where <track> = <length> | <percentage> | <flex> | auto | min-content | max-content | minmax(<min>, <max>) | fit-content(<length>) | repeat(<count> | auto-fill | auto-fit, [<line-names>? <track>]+ <line-names>?), and <line-names> = [<custom-ident>*]";
pub(crate) const LINE: &str = "auto | <integer> <custom-ident>? | <custom-ident> | span [<integer> || <custom-ident>]";

/// Every property Sprig knows, supported or planned.
pub const PROPERTIES: &[PropSpec] = &[
    p("all", "cascade", "initial | inherit | unset | revert | revert-layer"),
    // Box.
    p(
        "display",
        "box",
        "none | block | flow-root | flex | grid | inline | inline-block | inline-flex | inline-grid | ruby | ruby-text | [block | inline]? [flow | flow-root]? list-item",
    ),
    p("position", "box", "static | relative | absolute | fixed"),
    p("z-index", "box", "auto | <integer>"),
    p("inset", "box", "<length-auto>{1,4}"),
    p("top", "box", LEN_AUTO),
    p("right", "box", LEN_AUTO),
    p("bottom", "box", LEN_AUTO),
    p("left", "box", LEN_AUTO),
    p("width", "box", SIZE),
    p("height", "box", SIZE),
    p("min-width", "box", SIZE),
    p("min-height", "box", SIZE),
    p("max-width", "box", MAX_SIZE),
    p("max-height", "box", MAX_SIZE),
    p("inline-size", "box", SIZE),
    p("block-size", "box", SIZE),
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
    p("aspect-ratio", "box", "auto | <number> | <number> / <number>"),
    p("box-sizing", "box", "content-box | border-box"),
    p("float", "box", "none | left | right"),
    p("clear", "box", "none | left | right | both"),
    p(
        "contain",
        "box",
        "none | strict | content | [[size | inline-size] || layout || paint || style]",
    ),
    p("container-type", "box", "normal | size | inline-size"),
    p("container-name", "box", "none | <custom-ident>+"),
    p("container", "box", "<'container-name'> [ / <'container-type'> ]?"),
    p("overflow", "box", "[visible | hidden | clip | scroll | auto]{1,2}"),
    p("overflow-x", "box", "visible | hidden | clip | scroll | auto"),
    p("overflow-y", "box", "visible | hidden | clip | scroll | auto"),
    p("scrollbar-width", "box", "auto | thin | none"),
    p(
        "scroll-snap-type",
        "box",
        "none | [x | y | block | inline | both] [mandatory | proximity]?",
    ),
    p("scroll-snap-align", "box", "[none | start | end | center]{1,2}"),
    p("scroll-snap-stop", "box", "normal | always"),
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
    p("row-gap", "spacing", LEN),
    p("column-gap", "spacing", LEN),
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
        "content | <length> | <percentage> | auto | min-content | max-content | fit-content | stretch",
    ),
    p("justify-content", "flex", CONTENT),
    p("align-content", "flex", CONTENT),
    p("align-items", "flex", ITEMS),
    p(
        "align-self",
        "flex",
        "auto | [safe | unsafe]? <start | end | self-start | self-end | flex-start | flex-end | center> | baseline | \
         stretch | anchor-center",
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
    p("grid-area", "grid", "<line> [/ <line>]{0,3}"),
    p("grid-column", "grid", "<line> [/ <line>]?"),
    p("grid-row", "grid", "<line> [/ <line>]?"),
    p("grid-column-start", "grid", LINE),
    p("grid-column-end", "grid", LINE),
    p("grid-row-start", "grid", LINE),
    p("grid-row-end", "grid", LINE),
    p("grid-auto-flow", "grid", "row | column | row dense | column dense"),
    p("justify-items", "grid", ITEMS),
    p(
        "justify-self",
        "grid",
        "auto | [safe | unsafe]? <start | end | self-start | self-end | center | left | right> | baseline | stretch \
         | anchor-center",
    ),
    // Paint.
    p(
        "background",
        "paint",
        "[<gradient> || <bg-position> [/ <size>]? || <repeat>]#, the last with a <color> or only one | none",
    ),
    p("background-color", "paint", "<color>"),
    p("background-image", "paint", "[<gradient> | url()]# | none"),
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
    p("border", "paint", "<length> || <border-style> || <color>"),
    p("outline", "paint", "<length> || <outline-style> || <color>"),
    p("outline-width", "paint", "<length>"),
    p(
        "outline-style",
        "paint",
        "none | solid | dashed | dotted | double | groove | ridge | inset | outset | auto",
    ),
    p("outline-color", "paint", "<color> | auto"),
    p("outline-offset", "paint", "<length>"),
    p("border-top", "paint", "<length> || <border-style> || <color>"),
    p("border-right", "paint", "<length> || <border-style> || <color>"),
    p("border-bottom", "paint", "<length> || <border-style> || <color>"),
    p("border-left", "paint", "<length> || <border-style> || <color>"),
    p("border-width", "paint", "<length>{1,4}"),
    p(
        "border-style",
        "paint",
        "[none | solid | dashed | dotted | double | groove | ridge | inset | outset]{1,4}",
    ),
    p("border-color", "paint", "<color>{1,4}"),
    p("border-top-width", "paint", "<length>"),
    p("border-right-width", "paint", "<length>"),
    p("border-bottom-width", "paint", "<length>"),
    p("border-left-width", "paint", "<length>"),
    p("border-top-style", "paint", BORDER_STYLE),
    p("border-right-style", "paint", BORDER_STYLE),
    p("border-bottom-style", "paint", BORDER_STYLE),
    p("border-left-style", "paint", BORDER_STYLE),
    p("border-top-color", "paint", "<color>"),
    p("border-right-color", "paint", "<color>"),
    p("border-bottom-color", "paint", "<color>"),
    p("border-left-color", "paint", "<color>"),
    p("border-radius", "paint", "[<length> | <percentage>]{1,4}"),
    p("border-top-left-radius", "paint", LEN),
    p("border-top-right-radius", "paint", LEN),
    p("border-bottom-right-radius", "paint", LEN),
    p("border-bottom-left-radius", "paint", LEN),
    p("border-block", "paint", "<length> || <border-style> || <color>"),
    p("border-inline", "paint", "<length> || <border-style> || <color>"),
    p("border-block-start", "paint", "<length> || <border-style> || <color>"),
    p("border-block-end", "paint", "<length> || <border-style> || <color>"),
    p("border-inline-start", "paint", "<length> || <border-style> || <color>"),
    p("border-inline-end", "paint", "<length> || <border-style> || <color>"),
    p("border-block-width", "paint", "<length>{1,2}"),
    p("border-inline-width", "paint", "<length>{1,2}"),
    p("border-block-start-width", "paint", "<length>"),
    p("border-block-end-width", "paint", "<length>"),
    p("border-inline-start-width", "paint", "<length>"),
    p("border-inline-end-width", "paint", "<length>"),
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
    p("border-start-start-radius", "paint", LEN),
    p("border-start-end-radius", "paint", LEN),
    p("border-end-start-radius", "paint", LEN),
    p("border-end-end-radius", "paint", LEN),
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
    p(
        "mix-blend-mode",
        "paint",
        "normal | multiply | screen | overlay | darken | lighten | color-dodge | color-burn | hard-light | soft-light | difference | exclusion | hue | saturation | color | luminosity",
    ),
    p("filter", "paint", "none | <filter-function>+"),
    // Both filter lists share the Animatable registry and Filter Effects interpolation.
    p("backdrop-filter", "paint", "none | <filter-function>+"),
    p("effect", "paint", "none | <custom-ident>#"),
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
        "[left | center | right | <length>] [top | center | bottom | <length>]?",
    ),
    p("perspective", "paint", "none | <length>"),
    p(
        "perspective-origin",
        "paint",
        "[left | center | right | <length>] [top | center | bottom | <length>]?",
    ),
    p("backface-visibility", "paint", "visible | hidden"),
    p("transform-style", "paint", "flat | preserve-3d"),
    p(
        "clip-path",
        "paint",
        "none | url(#id) | inset() | circle() | ellipse() | polygon() | path()",
    ),
    p("mask", "paint", "none | url(#id) | <gradient>"),
    p("mask-image", "paint", "none | url(#id) | <gradient>"),
    p("mask-type", "paint", "luminance | alpha"),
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
        "<length> | <percentage> | xx-small | x-small | small | medium | large | x-large | xx-large | smaller | larger",
    ),
    inh(
        "font-weight",
        "text",
        "normal | bold | bolder | lighter | <number 1-1000>",
    ),
    inh("font-style", "text", "normal | italic | oblique"),
    inh(
        "font",
        "text",
        "[<font-style> || <font-weight> || small-caps || normal]? <font-size>[/<line-height>]? <font-family>",
    ),
    inh("line-height", "text", "normal | <number> | <length> | <percentage>"),
    inh(
        "text-align",
        "text",
        "start | end | left | right | center | -webkit-left | -webkit-right | -webkit-center",
    ),
    inh("direction", "text", "ltr | rtl"),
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
        "normal | nowrap | pre | pre-wrap | pre-line | break-spaces",
    ),
    inh("overflow-wrap", "text", "normal | break-word | anywhere"),
    inh("word-wrap", "text", "normal | break-word | anywhere"),
    inh("word-break", "text", "normal | keep-all | break-all | break-word"),
    inh("text-shadow", "text", "none | [<color>? <x> <y> <blur>?]#"),
    p("text-overflow", "text", "clip | ellipsis"),
    p("line-clamp", "text", "none | <integer [1,∞]>"),
    p("-webkit-line-clamp", "text", "none | <integer [1,∞]>"),
    inh(
        "text-fit",
        "text",
        "[ none | grow | shrink ] [ consistent | per-line | per-line-all | box ]? <percentage>?",
    ),
    inh("letter-spacing", "text", "normal | <length>"),
    p(
        "vertical-align",
        "text",
        "baseline | sub | super | text-top | text-bottom | middle | top | bottom | <length> | <percentage>",
    ),
    inh("text-transform", "text", "none | uppercase | lowercase | capitalize"),
    inh(
        "font-feature-settings",
        "text",
        "normal | [<string (4 printable ASCII characters)> [on | off | <integer [0,∞]>]?]#",
    ),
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
    inh("font-variant-alternates", "text", "normal | historical-forms"),
    inh(
        "font-variant",
        "text",
        "normal | none | [[common-ligatures | no-common-ligatures] || [discretionary-ligatures | no-discretionary-ligatures] || [historical-ligatures | no-historical-ligatures] || [contextual | no-contextual] || [small-caps | all-small-caps | petite-caps | all-petite-caps | unicase | titling-caps] || [sub | super] || [lining-nums | oldstyle-nums] || [proportional-nums | tabular-nums] || [diagonal-fractions | stacked-fractions] || ordinal || slashed-zero || [jis78 | jis83 | jis90 | jis04 | simplified | traditional] || [full-width | proportional-width] || ruby || historical-forms]",
    ),
    inh(
        "font-variant-numeric",
        "text",
        "normal | [lining-nums | oldstyle-nums] || [proportional-nums | tabular-nums] || [diagonal-fractions | stacked-fractions] || ordinal || slashed-zero",
    ),
    p(
        "content",
        "text",
        "normal | none | [<string> | attr(<name>) | open-quote | close-quote | no-open-quote | no-close-quote | counter(<name> [, <style>]?) | counters(<name>, <string> [, <style>]?)]+",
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
    inh("list-style-image", "lists", "none | <url> | <gradient>"),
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
    // Images.
    p("object-fit", "paint", "fill | contain | cover | none | scale-down"),
    p("object-position", "paint", "<position>"),
    inh(
        "image-rendering",
        "paint",
        "auto | smooth | high-quality | pixelated | crisp-edges",
    ),
    inh("image-orientation", "paint", "from-image | none"),
    p("image-tint", "paint", "none | <color>"),
    p(
        "border-image",
        "paint",
        "<'border-image-source'> || <'border-image-slice'> [/ <'border-image-width'> | / <'border-image-width'>? / <'border-image-outset'>]? || <'border-image-repeat'>",
    ),
    p("border-image-source", "paint", "none | <url> | <gradient>"),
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
    inh("visibility", "interaction", "visible | hidden"),
    inh(
        "cursor",
        "interaction",
        "auto | default | pointer | text | move | grab | not-allowed | ...",
    ),
    inh("pointer-events", "interaction", "auto | none"),
    inh("user-select", "interaction", "auto | none | text"),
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
    inh("-webkit-text-fill-color", "text", "<color>"),
    inh("-webkit-text-stroke", "text", "<line-width> || <color>"),
    inh("-webkit-text-stroke-width", "text", "<line-width>"),
    inh("-webkit-text-stroke-color", "text", "<color>"),
];

/// Properties Sprig deliberately leaves out, and what to use instead.
pub const UNSUPPORTED: &[(&str, &str)] = &[
    ("table-layout", "tables aren't supported; use display: grid"),
    (
        "-webkit-box-orient",
        "legacy box layout isn't supported; line-clamp works on a block without it",
    ),
];

pub fn spec(name: &str) -> Option<&'static PropSpec> {
    // Built once: a sheet looks up every declaration's name.
    static INDEX: std::sync::OnceLock<sprig_hash::FastMap<&'static str, &'static PropSpec>> =
        std::sync::OnceLock::new();
    let index = INDEX.get_or_init(|| {
        let mut index = sprig_hash::FastMap::default();
        for p in PROPERTIES {
            // The first entry of a name wins, as a search in order would find it.
            index.entry(p.name).or_insert(p);
        }
        index
    });
    index.get(name).copied()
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
            reason: "this vendor-prefixed property is not supported; `sprig spec` lists supported and planned names",
        });
    }
    if name.starts_with("animation") || name.starts_with("transform-") {
        return Err(DeclError::Planned { milestone: "M3" });
    }
    if name.starts_with("background-") {
        return Err(DeclError::Planned { milestone: "M1" });
    }
    Err(DeclError::Unknown {
        suggestion: sprig_dom::diag::suggest(name, PROPERTIES.iter().map(|p| p.name)),
    })
}
