//! The attributes Ruin knows, and what each does: for diagnostics and the guide.

/// What to do instead of sending a form.
pub(super) const SENDS_NO_FORMS: &str =
    "Ruin doesn't send forms: read the fields in your code when the button is activated";

/// What to do instead of one of HTML's own form attributes, which Ruin leaves to the app.
pub(super) fn instead(name: &str) -> Option<&'static str> {
    Some(match name {
        "pattern" => "Ruin doesn't check a field against a pattern: check its value in your code",
        "action" | "enctype" | "formaction" | "formenctype" => SENDS_NO_FORMS,
        "autocomplete" => "there's no browser to fill the field in: set its value in your code to suggest one",
        _ => return None,
    })
}

/// Attributes Ruin knows, besides `data-*` and `on*`.
pub const ATTRIBUTES: &[(&str, &str)] = &[
    (
        "id",
        "Unique name, for `#id` selectors, scripts and live-reload matching",
    ),
    ("class", "Space-separated classes, for `.class` selectors"),
    ("slot", "The named slot this child fills in a bound component"),
    ("style", "Declarations for this element alone"),
    ("src", "Resource of a lottie, img or scene"),
    ("loop", "Repeats a lottie's animation instead of holding its last frame"),
    ("alt", "Text alternative of an img"),
    (
        "href",
        "Target of a link, style sheet or component file, the svg element a use draws, or the gradient one starts from",
    ),
    (
        "start",
        "First ordinal of an ordered list; author CSS can override the counter reset",
    ),
    (
        "reversed",
        "An ordered list counts downward; without start it counts its list items",
    ),
    ("rel", "Relation of a link element (`stylesheet` or `components`)"),
    (
        "media",
        "Media query list controlling a style element or stylesheet link",
    ),
    (
        "value",
        "Value of an input or option; setting it replaces what was typed, or moves a range input. A checkbox's or radio button's is only text, `on` when it's left out; an option's is its text when it's left out",
    ),
    (
        "selected",
        "Chooses an option of a select; when several have it, the last does, unless the select is `multiple`",
    ),
    (
        "multiple",
        "Makes a select a list box that can choose any number of options: Ctrl or Shift with a click or an arrow key",
    ),
    (
        "size",
        "How many rows of options a select shows; over 1, it's a list box (4 rows when `multiple` leaves it out)",
    ),
    (
        "label",
        "What an option shows in place of its text; an optgroup's heading",
    ),
    (
        "checked",
        "Checks a checkbox or radio button; it then matches `:checked`, and in a radio group the others uncheck",
    ),
    (
        "required",
        "A control needs a value: an input, select or textarea matches `:required`, and `:invalid` while it's empty (a checkbox unchecked, a radio group with none checked)",
    ),
    (
        "readonly",
        "A text field or textarea the user can't change (`:read-only`); it's left out of validation",
    ),
    (
        "minlength",
        "Fewest characters a text field's value needs once the user edits it, or it's `:invalid` (an empty value is left to `required`)",
    ),
    (
        "min",
        "Lowest value of a range input (0 when left out), or of a number field (`:out-of-range` below it)",
    ),
    (
        "max",
        "Highest value of a range input (100 when left out, and never below `min`), or of a number field (`:out-of-range` above it)",
    ),
    (
        "step",
        "What a range input's value moves by, from `min` (1 when left out); `any` takes every value. A number field off its steps is `:invalid`",
    ),
    (
        "for",
        "The `id` of the checkbox or radio button a label activates; without it, the first one it holds",
    ),
    (
        "placeholder",
        "Hint text of an empty input; it then matches `:placeholder-shown`",
    ),
    ("maxlength", "Most characters an input takes"),
    (
        "inputmode",
        "The keyboard a text field wants: none, text, decimal, numeric, tel, search, email or url",
    ),
    (
        "enterkeyhint",
        "What a text field's Enter key says and does: enter, done, go, next, previous, search or send",
    ),
    (
        "autocapitalize",
        "When Shift turns on by itself: none, sentences, words or characters (a field's or form's)",
    ),
    (
        "autocorrect",
        "`on` or `off`: whether the keyboard corrects and suggests words (a field's or form's)",
    ),
    (
        "spellcheck",
        "`true` or `false`: whether a text field's words are checked; `autocorrect` when it's left out",
    ),
    (
        "disabled",
        "Disables a control; matches `:disabled`, and can't be focused",
    ),
    (
        "autofocus",
        "The element in a `dialog` or popover that takes the focus as it opens, in place of the first that can",
    ),
    (
        "open",
        "Shows a `dialog`, without keeping the user in it (`Document::show_dialog`); matches `:open`",
    ),
    (
        "closedby",
        "What closes a `dialog` besides the app: `any` (Escape, or a press outside it), `closerequest` (Escape: what a modal one has) or `none`",
    ),
    (
        "popover",
        "Makes the element a popover, hidden until it's shown over everything (`:popover-open`): `auto` (Escape, a press outside and another popover close it), `hint` (it leaves `auto` ones open) or `manual` (only the app and its buttons close it)",
    ),
    ("popovertarget", "The `id` of the popover a button shows and hides"),
    (
        "popovertargetaction",
        "What a `popovertarget` button does: `toggle`, `show` or `hide`",
    ),
    (
        "commandfor",
        "The `id` of the dialog or popover a button's `command` is for",
    ),
    (
        "command",
        "What a `commandfor` button does: `show-modal`, `close`, `request-close`, `show-popover`, `hide-popover`, `toggle-popover`, or a name of the app's own that starts with `--`",
    ),
    (
        "method",
        "`dialog` makes a form's submit buttons close the `dialog` it's in; Ruin sends no forms",
    ),
    ("formmethod", "A submit button's own `method`, in place of its form's"),
    (
        "novalidate",
        "Lets a form's buttons close its `dialog` though a control in it is `:invalid`",
    ),
    ("formnovalidate", "`novalidate`, for one submit button"),
    (
        "tabindex",
        "Makes an element focusable; 0 or more puts it in the Tab order too, positive values first in their order",
    ),
    ("hidden", "Removes the element from rendering, like `display: none`"),
    (
        "draggable",
        "`true` lets the pointer drag the element onto a `dropzone`; it follows the pointer and matches `:-ruin-drag`",
    ),
    (
        "drag-type",
        "What a `draggable` element carries, for a `dropzone`'s list to name: `element` when it's left out",
    ),
    (
        "drag-value",
        "What a `draggable` element carries for the app to read on the drop: its `id` when it's left out",
    ),
    (
        "drag-image",
        "`none` keeps a `draggable` element in place while it's dragged",
    ),
    (
        "dropzone",
        "Makes the element a drop target for what its list names: `files`, `text`, `url`, a MIME type, `.ext`, or a          `drag-type`; empty takes anything. Matches `:-ruin-drop`, and `:-ruin-drop(active)` under the drag",
    ),
    (
        "drop-action",
        "`move` moves a page element dropped on this `dropzone` into it, placed where it was let go among the draggable children",
    ),
    (
        "accesskey",
        "The keys and gamepad buttons that press the element wherever the focus is, separated by spaces: a character (`m`), `pad:key/Tab` for a key that types nothing, `pad:select` for a gamepad's button",
    ),
    (
        "navkeys",
        "`app` keeps arrows, Home/End and PageUp/PageDown inside the element for the app: they don't move focus or scroll, and come as key events; native fields and controls handle their own keys first; `dpad` leaves a slider, closed select, radio button or one-line field Left and Right, turns a checkbox off and on with Left and Right, moves the focus on Up and Down, and toggles checks on Enter",
    ),
    (
        "navscope",
        "Arrow keys, the d-pad and the stick never move the focus out of the element, nor scroll what's around it: at its edge they're blocked (`:nav-blocked`). Tab still leaves",
    ),
    (
        "player",
        "The player (1 to 8) the element and everything in it belongs to, as a split-screen game's view does: the host chooses what other players' input may do there (`Document::set_player_input`)",
    ),
    (
        "touch-control",
        "Makes the element a game's control for fingers, by what it does: a stick (`left-stick`, `right-stick`), `dpad`, `look` (a camera's drag), `gestures` (taps, long presses, swipes, pinches), and any of the gamepad's buttons (`south`, `right-trigger`) or `button`, one of the game's own. Matches `:active` while it's held",
    ),
    (
        "touch-origin",
        "Where a stick's middle is: `fixed` (the element's), `floating` (where the finger goes down) or `follow` (that, pulled along past its edge)",
    ),
    (
        "touch-dead-zone",
        "How far from its middle a stick starts, from 0 to 0.9 of its way; `0.1` when it's left out",
    ),
    (
        "touch-curve",
        "What how far a stick is out is raised to, from 1 (as far as the thumb is) to 4: `2` moves finer near its middle",
    ),
    (
        "touch-lock",
        "A stick let go of far over its top stays there, straight up, until it's touched again: a run that needs no thumb",
    ),
    ("touch-axis", "`x` or `y`: a stick that goes one way only"),
    ("touch-ways", "`4`: a d-pad without diagonals; `8` when it's left out"),
    (
        "touch-toggle",
        "A tap holds the control's button down, and the next lets go",
    ),
    (
        "touch-slide",
        "A finger slides between the touch buttons in the element without lifting, and holds two when it's between them",
    ),
    ("title", "Tooltip text"),
    (
        "type",
        "Kind of an input (`text`, `search`, `email`, `url`, `tel`, `number`, and `password`, shown as dots; `checkbox`, `radio` and `range`) or button",
    ),
    (
        "name",
        "Name of a control, meta element, component template or slot. Radio buttons with one name in one form are a group",
    ),
    ("lang", "Language of the content"),
    (
        "translate",
        "`no` for text that's the same in every language, such as a name, and `yes` for what's to translate in it: `ruin check --pseudo` leaves the first out",
    ),
    (
        "cite",
        "Source URL metadata for a quotation; does not fetch or navigate",
    ),
    (
        "dir",
        "Base direction: `ltr` or `rtl`; automatic direction and inline isolation remain incomplete",
    ),
    ("charset", "Encoding of a meta element (always UTF-8)"),
    ("content", "Value of a meta element"),
    (
        "http-equiv",
        "What a meta element's `content` is: `content-language`, the language of a page without a `lang`, is used",
    ),
    ("xmlns", "XML namespace of an svg or math; ignored"),
    ("version", "SVG version; ignored"),
    (
        "viewbox",
        "`viewBox`: the svg coordinates its content box shows (min-x min-y width height)",
    ),
    (
        "preserveaspectratio",
        "`preserveAspectRatio`: how a viewBox of another shape fits (`none`, or an alignment like `xMidYMid` and `meet` or `slice`)",
    ),
    (
        "width",
        "Width of an svg or lottie (when CSS leaves it auto), a table, a cell or a column, an svg rect, a nested svg, a use's symbol viewport, a mask's region, an `mspace` or an `mpadded`",
    ),
    (
        "height",
        "Height of an svg or lottie (when CSS leaves it auto), a table, a row or a cell, an svg rect, a nested svg, a use's symbol viewport, a mask's region, or how far an `mspace` or `mpadded` reaches above its line",
    ),
    (
        "fill",
        "Paint inside an svg shape: a color, `currentColor` or `none`; inherited",
    ),
    ("fill-rule", "`nonzero` or `evenodd`; inherited"),
    (
        "clip-rule",
        "How a clip path's shape decides what's inside: `nonzero` or `evenodd`; inherited",
    ),
    (
        "clip-path",
        "Clips an svg element: `url(#id)` of a `clipPath`, or a basic shape",
    ),
    ("mask", "Masks an svg element: `url(#id)` of a `mask`"),
    (
        "mask-type",
        "Whether a `mask` masks by `luminance` (the default) or `alpha`",
    ),
    (
        "maskunits",
        "`objectBoundingBox` (the default: fractions of the masked element's bounds) or `userSpaceOnUse`: a mask's region",
    ),
    (
        "maskcontentunits",
        "`userSpaceOnUse` (the default) or `objectBoundingBox`: the coordinates of what a mask draws",
    ),
    (
        "clippathunits",
        "`userSpaceOnUse` (the default) or `objectBoundingBox`: a clip path's coordinates",
    ),
    ("fill-opacity", "Opacity of the fill; inherited"),
    (
        "stroke",
        "Paint of an svg shape's outline: a color, `currentColor` or `none`; inherited",
    ),
    ("stroke-width", "Width of the outline, in user units; inherited"),
    ("stroke-linecap", "`butt`, `round` or `square`; inherited"),
    ("stroke-linejoin", "`miter`, `round` or `bevel`; inherited"),
    (
        "stroke-miterlimit",
        "Longest miter, over the stroke width, before it's beveled; inherited",
    ),
    ("stroke-opacity", "Opacity of the outline; inherited"),
    ("opacity", "Opacity of an svg shape or group"),
    (
        "transform",
        "Transform of an svg shape or group (`translate`, `scale`, `rotate`, `skewX`, `skewY`, `matrix`)",
    ),
    (
        "transform-origin",
        "Pivot of an svg transform in user units, lengths, percentages or keywords",
    ),
    ("d", "Path data of an svg path"),
    (
        "pathlength",
        "`pathLength`: the length an svg shape's dashes are measured along it by, in place of its own",
    ),
    ("dx", "How far svg text or a tspan moves right from where it would be"),
    ("dy", "How far svg text or a tspan moves down from where it would be"),
    (
        "text-anchor",
        "Where svg text sits on its `x`: `start`, `middle` or `end`; inherited",
    ),
    (
        "dominant-baseline",
        "Which line of svg text sits on its `y`: `auto`, `middle`, `central`, `hanging`, `text-top` or `text-bottom`; inherited",
    ),
    ("font-family", "Font of svg text; inherited"),
    ("font-size", "Size of svg text, in user units; inherited"),
    ("font-weight", "Weight of svg text; inherited"),
    ("font-style", "`normal` or `italic` svg text; inherited"),
    (
        "x",
        "Left of an svg rect, a nested svg or a mask's region, or how far a use moves right",
    ),
    (
        "y",
        "Top of an svg rect, a nested svg or a mask's region, or how far a use moves down",
    ),
    ("rx", "Horizontal radius of an svg ellipse or rect corner"),
    ("ry", "Vertical radius of an svg ellipse or rect corner"),
    ("cx", "Center x of an svg circle or ellipse"),
    ("cy", "Center y of an svg circle or ellipse"),
    ("r", "Radius of an svg circle"),
    ("x1", "Start x of an svg line"),
    ("y1", "Start y of an svg line"),
    ("x2", "End x of an svg line"),
    ("y2", "End y of an svg line"),
    ("points", "Points of an svg polyline or polygon (x,y pairs)"),
    (
        "stroke-dasharray",
        "Dash and gap lengths of an svg outline, or `none`; inherited",
    ),
    (
        "stroke-dashoffset",
        "How far into the dash pattern an outline starts; inherited",
    ),
    (
        "vector-effect",
        "`non-scaling-stroke`: an outline as wide as it says on the page, however the drawing is scaled",
    ),
    (
        "marker-start",
        "The `marker` drawn at a path's first vertex: `none` or `url(#id)`; inherited",
    ),
    (
        "marker-mid",
        "The `marker` drawn at a path's vertices between its first and last: `none` or `url(#id)`; inherited",
    ),
    (
        "marker-end",
        "The `marker` drawn at a path's last vertex: `none` or `url(#id)`; inherited",
    ),
    (
        "markerwidth",
        "`markerWidth`: a marker's viewport width (3 by default), in its `markerUnits`",
    ),
    (
        "markerheight",
        "`markerHeight`: a marker's viewport height (3 by default), in its `markerUnits`",
    ),
    (
        "markerunits",
        "`strokeWidth` (the default: a marker scales with the stroke's width) or `userSpaceOnUse`",
    ),
    ("refx", "`refX`: the x in a marker's drawing put on the vertex"),
    ("refy", "`refY`: the y in a marker's drawing put on the vertex"),
    (
        "orient",
        "How a marker turns: an angle (0 by default), `auto` (along the path) or `auto-start-reverse` (and the start marker backward)",
    ),
    (
        "paint-order",
        "`normal`, or `fill`, `stroke` and `markers` in the order they're drawn; inherited",
    ),
    ("fx", "Focal point x of an svg radial gradient"),
    ("fy", "Focal point y of an svg radial gradient"),
    ("offset", "Where a gradient stop falls, 0 to 1 or a percentage"),
    ("stop-color", "Color of a gradient stop"),
    ("stop-opacity", "Opacity of a gradient stop"),
    (
        "patternunits",
        "Units of an SVG pattern's tile: objectBoundingBox (default) or userSpaceOnUse",
    ),
    (
        "patterncontentunits",
        "Units of a pattern's children without a viewBox: userSpaceOnUse (default) or objectBoundingBox",
    ),
    (
        "patterntransform",
        "SVG transform applied to the pattern grid and its contents",
    ),
    (
        "gradientunits",
        "`objectBoundingBox` (the default: fractions of the shape's bounds) or `userSpaceOnUse`",
    ),
    ("gradienttransform", "Transform of an svg gradient"),
    (
        "spreadmethod",
        "`pad`, `reflect` or `repeat`: how a gradient goes on past its ends",
    ),
    (
        "xlink:href",
        "An svg gradient whose stops and attributes this one starts from",
    ),
    (
        "display",
        "`block` sets a `math` on a line of its own, in display style; `inline`, as when it's left out, in its line of text",
    ),
    (
        "alttext",
        "What a `math` is read as by a screen reader, in place of its content",
    ),
    (
        "mathvariant",
        "`normal` keeps an `mi` of one letter upright; other letter styles are characters of their own (𝐱, 𝔸)",
    ),
    (
        "mathsize",
        "Size of a formula's element: a length, or a percentage of its parent's",
    ),
    ("mathcolor", "Color of a formula's element"),
    ("mathbackground", "Color behind a formula's element"),
    (
        "displaystyle",
        "`true` sets a formula's element as on a line of its own (big sums, limits over and under), `false` as in text",
    ),
    (
        "scriptlevel",
        "How deep in scripts a formula's element is, which sizes it: a number, or with a sign that much deeper",
    ),
    (
        "linethickness",
        "Thickness of an `mfrac`'s bar: a length, or a percentage of the font's; `0` for none",
    ),
    (
        "form",
        "Where an `mo` stands: `prefix`, `infix` or `postfix`; its place in its row says when it's left out",
    ),
    (
        "stretchy",
        "`true` or `false`: whether an `mo` grows to what it's beside, over or under",
    ),
    (
        "symmetric",
        "`true` or `false`: whether an `mo` that grows is centered on the line fractions' bars are on",
    ),
    (
        "largeop",
        "`true` or `false`: whether an `mo` is drawn bigger in display style, as a sum is",
    ),
    (
        "movablelimits",
        "`true` or `false`: whether what's under and over an `mo` goes beside it in text, as a sum's limits do",
    ),
    ("fence", "Marks an `mo` as a bracket: for readers, it changes nothing"),
    (
        "separator",
        "Marks an `mo` as a separator: for readers, it changes nothing",
    ),
    (
        "lspace",
        "Space before an `mo`, or how far right an `mpadded`'s content starts",
    ),
    ("rspace", "Space after an `mo`"),
    (
        "minsize",
        "Least size of an `mo` that grows: a length, or a percentage of its own",
    ),
    (
        "maxsize",
        "Greatest size of an `mo` that grows: a length, or a percentage of its own",
    ),
    (
        "accent",
        "`true`: what's over a `mover`'s base is an accent, set close and full size",
    ),
    (
        "accentunder",
        "`true`: what's under a `munder`'s base is an accent, set close and full size",
    ),
    ("depth", "How far an `mspace` or `mpadded` reaches below its line"),
    ("voffset", "How far an `mpadded`'s content is raised"),
    ("columnspan", "How many columns an `mtd` covers"),
    (
        "rowspan",
        "How many rows an `mtd`, `td` or `th` covers; `0` in a table for the rest of its row group",
    ),
    ("colspan", "How many columns a `td` or `th` covers"),
    (
        "cellpadding",
        "The padding of a table's cells, in pixels: `padding` on them says it in CSS",
    ),
    (
        "cellspacing",
        "The space between a table's cells, in pixels: `border-spacing` says it in CSS",
    ),
    (
        "border",
        "How wide a table's border is, in pixels, with a thin one around each cell: `border` says it in CSS",
    ),
    (
        "align",
        "Where a table goes, or the text of its parts: `margin`, `float` and `text-align` say it in CSS",
    ),
    (
        "valign",
        "Where a cell's content goes in a taller row: `vertical-align` says it in CSS",
    ),
    (
        "bgcolor",
        "The background of `body`, a table or a part of one: `background-color` says it in CSS",
    ),
    ("text", "The color of `body`'s text: `color` says it in CSS"),
    (
        "clear",
        "Which floats what's after a `br` goes under, `left`, `right` or `all`: `clear` says it in CSS",
    ),
    (
        "nowrap",
        "Keeps a cell's text on one line: `white-space: nowrap` says it in CSS",
    ),
    ("span", "How many columns a `col` or an empty `colgroup` stands for"),
    ("encoding", "Language of an `annotation`; ignored"),
    (
        "intent",
        "What a formula's element means, for readers that say it; ignored",
    ),
    ("arg", "Name a formula's element has in an `intent`; ignored"),
    (
        "actiontype",
        "Kind of a `maction`; ignored, as its first child is shown",
    ),
    (
        "selection",
        "Which child a `maction` shows; ignored, as its first child is shown",
    ),
    (
        "role",
        "What the element is to assistive technology (`button`, `dialog`, `tab`...): the first token Ruin knows wins, `none` or `presentation` leaves only its content; see `Document::access_tree`",
    ),
    (
        "aria-label",
        "The element's accessible name, read in place of its content",
    ),
    ("aria-labelledby", "The `id`s of the elements whose text names this one"),
    (
        "aria-describedby",
        "The `id`s of the elements whose text describes this one",
    ),
    ("aria-description", "The element's accessible description"),
    (
        "aria-hidden",
        "`true` hides the element and what's in it from assistive technology",
    ),
    (
        "aria-disabled",
        "`true` marks the element and what's in it disabled, for assistive technology; it still takes input",
    ),
    (
        "aria-checked",
        "A custom checkbox's, switch's or radio button's state: `true`, `false` or `mixed`",
    ),
    ("aria-pressed", "A toggle button's state: `true`, `false` or `mixed`"),
    (
        "aria-expanded",
        "Whether what the element controls is shown: `true` or `false`",
    ),
    (
        "aria-selected",
        "Whether a tab, option, row or cell is chosen: `true` or `false`",
    ),
    ("aria-required", "`true`: the control needs a value"),
    (
        "aria-invalid",
        "The control's value is wrong: `true`, `grammar` or `spelling`; `false` when it isn't",
    ),
    ("aria-readonly", "`true`: the control's value can't be changed"),
    (
        "aria-multiselectable",
        "`true`: a list box, grid or tree can choose any number of its items",
    ),
    ("aria-modal", "`true`: a dialog keeps the user in it"),
    (
        "aria-busy",
        "`true`: the element's content is changing, to be read once it's done",
    ),
    (
        "aria-live",
        "How changes to the element's content are announced: `polite`, `assertive` or `off`",
    ),
    (
        "aria-atomic",
        "`true`: a change in a live region is announced with the rest of the element, not on its own",
    ),
    (
        "aria-relevant",
        "Which changes in a live region are announced: `additions`, `removals`, `text` or `all`",
    ),
    (
        "aria-owns",
        "The `id`s of elements that belong in this one, though they're elsewhere on the page",
    ),
    ("aria-level", "A heading's level, or a tree item's depth"),
    (
        "aria-valuenow",
        "A custom slider's, spin button's or progress bar's number",
    ),
    ("aria-valuemin", "The lowest `aria-valuenow`"),
    ("aria-valuemax", "The highest `aria-valuenow`"),
    ("aria-valuetext", "What the value is read as, in place of the number"),
    (
        "aria-roledescription",
        "What the element is called in place of its role's name",
    ),
    (
        "aria-keyshortcuts",
        "The keys that activate or focus the element, as `Control+S`",
    ),
    ("aria-placeholder", "A custom text field's hint while it's empty"),
    (
        "aria-current",
        "Which of a set is the current one: `page`, `step`, `location`, `date`, `time` or `true`",
    ),
    (
        "aria-haspopup",
        "What the element opens: `menu`, `listbox`, `tree`, `grid`, `dialog` or `true`",
    ),
    (
        "aria-orientation",
        "Which way a slider, scrollbar, separator, tab list or toolbar runs: `horizontal` or `vertical`",
    ),
    (
        "aria-posinset",
        "The element's place in its set, counting from 1, when not all of it is on the page",
    ),
    (
        "aria-setsize",
        "How many items its set has, when not all of it is on the page",
    ),
    (
        "aria-rowcount",
        "How many rows a table or grid has, when not all are on the page (`-1` for not known)",
    ),
    (
        "aria-colcount",
        "How many columns a table or grid has, when not all are on the page (`-1` for not known)",
    ),
    (
        "aria-rowindex",
        "The row this is, counting from 1; the rows after it count on",
    ),
    (
        "aria-colindex",
        "The column this is, counting from 1; the cells after it count on",
    ),
    ("aria-rowspan", "How many rows a cell that isn't a `td` or `th` covers"),
    (
        "aria-colspan",
        "How many columns a cell that isn't a `td` or `th` covers",
    ),
    ("aria-controls", "The `id`s of the elements this one changes"),
    (
        "aria-activedescendant",
        "The `id` of the item a composite widget's focus is on, while the widget keeps the focus itself",
    ),
];

/// ARIA attributes Ruin knows of but its accessibility tree doesn't carry yet: each is a `planned-attribute`
/// warning.
pub const PLANNED_ARIA: &[&str] = &[
    "aria-flowto",
    "aria-details",
    "aria-errormessage",
    "aria-colindextext",
    "aria-rowindextext",
    "aria-sort",
    "aria-autocomplete",
    "aria-multiline",
    "aria-braillelabel",
    "aria-brailleroledescription",
    "aria-dropeffect",
    "aria-grabbed",
];

/// The `role` tokens Ruin knows: ARIA's roles, and `none` and `presentation`.
pub const ARIA_ROLES: &[&str] = &[
    "document",
    "generic",
    "paragraph",
    "heading",
    "link",
    "button",
    "checkbox",
    "switch",
    "radio",
    "radiogroup",
    "slider",
    "spinbutton",
    "textbox",
    "searchbox",
    "combobox",
    "listbox",
    "option",
    "img",
    "image",
    "list",
    "listitem",
    "table",
    "row",
    "cell",
    "columnheader",
    "rowheader",
    "grid",
    "gridcell",
    "dialog",
    "alertdialog",
    "alert",
    "status",
    "log",
    "marquee",
    "timer",
    "tooltip",
    "navigation",
    "main",
    "banner",
    "contentinfo",
    "complementary",
    "region",
    "form",
    "search",
    "article",
    "group",
    "separator",
    "progressbar",
    "meter",
    "scrollbar",
    "tab",
    "tablist",
    "tabpanel",
    "menu",
    "menubar",
    "menuitem",
    "menuitemcheckbox",
    "menuitemradio",
    "toolbar",
    "tree",
    "treeitem",
    "treegrid",
    "figure",
    "code",
    "blockquote",
    "emphasis",
    "strong",
    "note",
    "term",
    "definition",
    "feed",
    "math",
    "application",
    "none",
    "presentation",
];
