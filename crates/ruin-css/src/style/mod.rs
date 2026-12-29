//! Ruin's CSS subset: tokenizer, style sheets, selectors, the cascade and computed styles.
//!
//! The subset is the part of CSS Ruin can compute, lay out and paint without a slow path. Everything outside it is
//! reported with a reason, through the same diagnostics as a typo. [`props::PROPERTIES`] is the list; `ruin spec`
//! prints it.

#[doc(hidden)]
pub mod address;
pub mod anchor;
pub mod animation;
pub mod bend;
pub mod border_image;
mod calc;
pub mod cascade;
pub mod cells;
pub mod computed;
pub mod container;
pub mod corner;
pub mod counters;
pub mod font_face;
pub mod font_rules;
pub mod function;
mod layers;
pub mod lists;
#[doc(hidden)]
pub mod math;
pub mod media;
pub mod navigation;
#[doc(hidden)]
pub mod path;
mod position;
pub mod property;
pub mod props;
pub mod quotes;
mod recolor;
pub mod scope;
pub mod selector;
pub mod shape;
pub mod sheet;
pub mod shown;
#[doc(hidden)]
pub mod table_hints;
pub mod token;
#[doc(hidden)]
pub mod told;
pub mod transform3d;
pub mod transition;
pub mod values;
pub mod view_transition;

pub use bend::Bend;
#[doc(hidden)]
pub use cascade::Player;
pub use cascade::{
    CascadeInput, Feature, HighlightKind, HighlightStyle, RestyleRoot, RuleIndex, StyleChange, Styles, compute,
    compute_sampled, environment_differs, exit_style, highlight_styles, restyle, restyle_into,
};
pub use computed::ComputedStyle;
pub use recolor::only_colors_differ;
pub use sheet::{
    Import, Moment, Origin, Place, SharedSheet, StyleSheet, parse_inline, parse_sheet, parse_sheet_in,
    parse_sheet_shared,
};
#[doc(hidden)]
pub use sheet::{MOST_IMPORTS, MOST_NUMBERS, NumberValue, ReadStyle, read_sheet_in, with_declaration};

use crate::dom::Status;
use crate::dom::json;
use crate::dom::markup::{ATTRIBUTES, ELEMENTS};

/// The defaults every page starts from, before its own sheets.
pub const USER_AGENT_CSS: &str = r#"
head, title, meta, link, style, script, [hidden] { display: none }
[dir="rtl"] { direction: rtl }
[dir="ltr"] { direction: ltr }
:-ruin-drag { position: relative; z-index: 2147483647 }
html, body, div, section, header, footer, nav, main, aside, article, form, fieldset, legend,
address, blockquote, figure, figcaption, dl, dt, dd, dialog,
ul, ol, li, p, pre, h1, h2, h3, h4, h5, h6, hr { display: block }
body { margin: 8px }
html { view-transition-name: root }
q::before { content: open-quote }
q::after { content: close-quote }
html, button, input, select, textarea { user-select: none }
dialog {
  position: absolute; inset-inline: 0; width: fit-content; height: fit-content; margin: auto; padding: 1em;
  border: 1px solid #767676; border-radius: 4px; background-color: #fff; color: #000;
}
dialog:not([open]) { display: none }
dialog:modal {
  position: fixed; inset-block: 0; max-width: calc(100% - 38px); max-height: calc(100% - 38px); overflow: auto;
  overlay: auto;
}
dialog::backdrop, [popover]::backdrop { position: fixed; inset: 0 }
dialog::backdrop { background-color: rgba(0, 0, 0, 0.1) }
[popover] {
  position: fixed; inset: 0; width: fit-content; height: fit-content; margin: auto; padding: 0.25em;
  border: 1px solid #767676; overflow: auto; background-color: #fff; color: #000;
}
[popover]:not(:popover-open, dialog[open]) { display: none }
[popover]:popover-open { overlay: auto }
[popover]:popover-open::backdrop { pointer-events: none; background-color: transparent }
p, pre, h1, h2, h3, h4, h5, h6, li, label { user-select: text }
p, pre, ul, ol { margin: 1em 0 }
pre { white-space: pre }
ul, ol { padding-inline-start: 40px; counter-reset: list-item }
li { display: list-item }
ol { list-style-type: decimal }
ul { list-style-type: disc }
:is(ul,ol) ul { list-style-type: circle }
:is(ul,ol) :is(ul,ol) ul { list-style-type: square }
::marker, ::before::marker, ::after::marker { white-space: pre; text-transform: none }
h1 { font-size: 2em; margin: 0.67em 0; font-weight: bold }
h2 { font-size: 1.5em; margin: 0.83em 0; font-weight: bold }
h3 { font-size: 1.17em; margin: 1em 0; font-weight: bold }
h4 { margin: 1.33em 0; font-weight: bold }
h5 { font-size: 0.83em; margin: 1.67em 0; font-weight: bold }
h6 { font-size: 0.67em; margin: 2.33em 0; font-weight: bold }
b, strong { font-weight: bold }
i, em { font-style: italic }
small { font-size: smaller }
sub { vertical-align: sub; font-size: smaller }
sup { vertical-align: super; font-size: smaller }
code, kbd, samp, pre { font-family: monospace }
var, cite, dfn, address { font-style: italic }
mark { background-color: yellow; color: black }
s, del { text-decoration: line-through }
u, ins { text-decoration: underline }
abbr[title] { text-decoration: underline dotted }
ruby { display: ruby }
rt { display: ruby-text; font-size: 50%; line-height: normal }
rp { display: none }
blockquote, figure { margin: 1em 40px }
dl { margin: 1em 0 }
fieldset {
  display: block; min-width: min-content; margin: 0 2px; padding: 0.35em 0.75em 0.625em; border: 2px groove #c0c0c0;
}
legend { display: block; padding: 0 2px }
fieldset > legend { width: fit-content }
dd { margin-inline-start: 40px }
table {
  display: table; box-sizing: border-box; border-spacing: 2px; border-collapse: separate; text-indent: 0;
}
caption { display: table-caption; text-align: center }
colgroup { display: table-column-group }
col { display: table-column }
thead { display: table-header-group }
tbody { display: table-row-group }
tfoot { display: table-footer-group }
tr { display: table-row; vertical-align: inherit }
td, th { display: table-cell; padding: 1px; vertical-align: inherit }
th { font-weight: bold; text-align: -ruin-heading }
thead, tbody, tfoot, table > tr { vertical-align: middle }
thead, tbody, tfoot, tr { border-color: inherit }
hr { margin: 0.5em 0; border-top: 1px solid #c0c0c0 }
svg, lottie { overflow: hidden }
img[src^="pad:"] { height: 1.5em; vertical-align: middle }
button {
  display: inline-flex; box-sizing: border-box; align-items: center; justify-content: center;
  padding: 1px 6px; border: 1px solid #767676; border-radius: 3px; background-color: #efefef;
  color: #000; font-size: 13.333px; cursor: default;
}
button:disabled { color: #6d6d6d; background-color: #f6f6f6; border-color: #c4c4c4 }
a[href] { color: #0000ee; text-decoration: underline }
a:focus-visible, button:focus-visible { outline: 2px solid #2f6fdf; outline-offset: 1px }
::scroll-button(*) {
  display: inline-flex; box-sizing: border-box; align-items: center; justify-content: center;
  padding: 1px 6px; border: 1px solid #767676; border-radius: 3px; background-color: #efefef;
  color: #000; font-size: 13.333px; cursor: default; user-select: none;
}
::scroll-button(*):disabled { color: #6d6d6d; background-color: #f6f6f6; border-color: #c4c4c4 }
::scroll-marker { color: #0000ee; text-decoration: underline; cursor: pointer; user-select: none }
::scroll-button(*):focus-visible, ::scroll-marker:focus-visible { outline: 2px solid #2f6fdf; outline-offset: 1px }
input {
  display: inline-block; overflow: hidden; padding: 2px 3px; border: 1px solid #767676; border-radius: 2px;
  background-color: #fff; color: #000; font-size: 13.333px; line-height: 1.2; cursor: text;
  resize: none !important;
}
input:disabled { color: #6d6d6d; background-color: #f6f6f6; border-color: #c4c4c4 }
input:focus { outline: 2px solid #2f6fdf; outline-offset: 0 }
input[type="hidden"] { display: none !important }
input[type="submit"], input[type="reset"], input[type="button"], input[type="color"], ruin-file-button {
  display: inline-flex; box-sizing: border-box; align-items: center; justify-content: center; padding: 1px 6px;
  border: 1px solid #767676; border-radius: 3px; background-color: #efefef; line-height: normal; white-space: pre;
  cursor: default;
}
input[type="file"], input[type="image"] {
  display: inline-flex; align-items: center; padding: 0; border: none; background-color: transparent; cursor: default;
}
input[type="color"] { width: 50px; height: 27px; padding: 4px }
ruin-swatch { display: block; flex: 1; align-self: stretch; box-shadow: inset 0 0 0 1px rgba(0, 0, 0, 0.3) }
ruin-file-button { flex: none; color: #000 }
ruin-file-name { flex: 0 1 auto; margin-inline-start: 4px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap }
input[type="submit"]:disabled, input[type="reset"]:disabled, input[type="button"]:disabled, input[type="color"]:disabled,
input:disabled > ruin-file-button { color: #6d6d6d; background-color: #f6f6f6; border-color: #c4c4c4 }
input[type="file"]:disabled, input[type="image"]:disabled { background-color: transparent }
textarea {
  display: inline-block; height: -ruin-two-rows; overflow-x: hidden; overflow-y: auto; padding: 2px 3px;
  border: 1px solid #767676; border-radius: 2px; background-color: #fff; color: #000; font-size: 13.333px;
  line-height: 1.2; cursor: text;
}
textarea:disabled { color: #6d6d6d; background-color: #f6f6f6; border-color: #c4c4c4 }
textarea:focus { outline: 2px solid #2f6fdf; outline-offset: 0 }
textarea:placeholder-shown ruin-text { color: #757575 }
textarea > ruin-text { white-space: pre-wrap; overflow-wrap: break-word }
textarea ruin-caret, textarea ruin-selection { bottom: auto; height: 1.2em }
ruin-default { display: none }
input:placeholder-shown ruin-text { color: #757575 }
input[type="checkbox"], input[type="radio"] {
  display: inline-flex; align-items: center; justify-content: center; box-sizing: border-box; width: 13px; height: 13px;
  margin: 3px 3px 3px 4px; padding: 0 !important; cursor: default; overflow: visible;
}
input[type="radio"] { border-radius: 50% }
input[type="checkbox"]:checked, input[type="radio"]:checked, input[type="checkbox"]:indeterminate {
  background-color: -ruin-accent-color; border-color: -ruin-accent-color;
}
input[type="checkbox"]:disabled:checked, input[type="radio"]:disabled:checked,
input[type="checkbox"]:disabled:indeterminate {
  background-color: #a0a0a0; border-color: #a0a0a0;
}
ruin-check { display: block; flex: none; visibility: hidden; pointer-events: none }
input:checked > ruin-check { visibility: visible }
input[type="checkbox"] > ruin-check {
  width: 28%; height: 60%; margin-top: -15%; border: solid; border-width: 0 2px 2px 0; transform: rotate(45deg);
  border-color: -ruin-accent-contrast;
}
input[type="radio"] > ruin-check {
  width: 42%; height: 42%; border-radius: 50%; background-color: -ruin-accent-contrast;
}
input[type="checkbox"]:indeterminate > ruin-check {
  visibility: visible; width: 60%; height: 0; margin-top: 0; border-width: 0 0 2px 0; transform: none;
}
input[type="range"] {
  display: inline-flex; align-items: center; box-sizing: border-box; height: 16px; margin: 2px;
  padding: 0 7px; border: none; background-color: transparent; cursor: default; overflow: visible;
}
ruin-track {
  display: flex; align-items: center; flex: 1; height: 4px; border-radius: 2px; background-color: #c4c4c4;
  pointer-events: none;
}
ruin-fill {
  display: block; flex: none; width: 50%; height: 100%; border-radius: 2px; background-color: -ruin-accent-color;
}
ruin-thumb {
  display: block; flex: none; box-sizing: border-box; width: 14px; height: 14px; margin: 0 -7px; border-radius: 50%;
  border: 2px solid #fff; background-color: -ruin-accent-color; box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.3);
}
input[type="range"]:disabled ruin-fill, input[type="range"]:disabled ruin-thumb { background-color: #a0a0a0 }
input[type="checkbox"]:focus, input[type="radio"]:focus, input[type="range"]:focus,
input[type="submit"]:focus, input[type="reset"]:focus, input[type="button"]:focus,
input[type="file"]:focus, input[type="image"]:focus, input[type="color"]:focus { outline: none }
input[type="checkbox"]:focus-visible, input[type="radio"]:focus-visible, input[type="range"]:focus-visible,
input[type="submit"]:focus-visible, input[type="reset"]:focus-visible, input[type="button"]:focus-visible,
input[type="file"]:focus-visible, input[type="image"]:focus-visible, input[type="color"]:focus-visible {
  outline: 2px solid #2f6fdf; outline-offset: 1px;
}
select {
  display: inline-flex; box-sizing: border-box; min-width: 4em; align-items: center;
  padding: 1px 6px; border: 1px solid #767676; border-radius: 3px; background-color: #fff; color: #000;
  font-size: 13.333px; line-height: 1.2; cursor: default;
}
select:disabled { color: #6d6d6d; background-color: #f6f6f6; border-color: #c4c4c4 }
select:focus { outline: none }
select:focus-visible { outline: 2px solid #2f6fdf; outline-offset: 0 }
select > option, select > optgroup { display: none }
ruin-shown { display: block; flex: 1; overflow: hidden; white-space: pre; min-height: 1.2em; pointer-events: none }
ruin-arrow {
  display: block; flex: none; box-sizing: border-box; width: 6px; height: 6px; margin: -3px 1px 0 8px;
  border: solid; border-width: 0 1.5px 1.5px 0; transform: rotate(45deg); pointer-events: none;
}
ruin-picker {
  display: block; position: fixed; left: 0; top: 0; overlay: auto; z-index: 2; box-sizing: border-box;
  max-height: 300px;
  overflow-y: auto; padding: 2px 0; border: 1px solid #767676; border-radius: 3px; background-color: #fff;
  color: #000; box-shadow: 0 2px 8px rgba(0, 0, 0, 0.25); white-space: pre;
}
ruin-option, ruin-group { display: block; padding: 1px 6px; min-height: 1.2em }
ruin-group { font-weight: bold }
ruin-option.grouped { padding-left: 18px }
ruin-option:hover { background-color: #dbe6fb }
ruin-picker > ruin-option.active { background-color: #2f6fdf; color: #fff }
ruin-option[disabled] { color: #a0a0a0; background-color: transparent }
ruin-chooser {
  display: none; position: fixed; position-anchor: auto; position-area: block-end span-inline-end;
  position-try-fallbacks: flip-block, flip-inline, flip-block flip-inline; padding: 8px; border: 1px solid #767676;
  border-radius: 3px; background-color: #fff; color: #000; box-shadow: 0 2px 8px rgba(0, 0, 0, 0.25);
  font-weight: normal; text-align: start; white-space: normal; cursor: default;
}
ruin-chooser:popover-open { display: block; overlay: auto }
ruin-calendar-head { display: flex; align-items: center; margin-bottom: 4px }
ruin-calendar-title { flex: 1; font-weight: bold; text-align: center }
ruin-calendar-step { display: flex; align-items: center; justify-content: center; width: 28px; height: 24px; border-radius: 3px }
ruin-calendar-step::before {
  content: ""; display: block; box-sizing: border-box; width: 7px; height: 7px; border: solid; border-width: 0 0 1.5px 1.5px;
  transform: rotate(45deg);
}
ruin-calendar-step[data-by="1"]::before { transform: rotate(-135deg) }
ruin-calendar-days { display: grid; grid-template-columns: repeat(7, 28px) }
ruin-calendar-days.months { grid-template-columns: repeat(3, 64px) }
ruin-weekday { display: block; padding: 4px 0; text-align: center; opacity: 0.6 }
ruin-day { display: block; padding: 3px 0; border: 2px solid transparent; border-radius: 4px; text-align: center }
ruin-day.out { opacity: 0.45 }
ruin-day.today { text-decoration: underline }
ruin-day:hover, ruin-calendar-step:hover { background-color: rgba(128, 128, 128, 0.25) }
ruin-day:checked { border-color: -ruin-accent-color; font-weight: bold }
ruin-day.off { opacity: 0.25; background-color: transparent }
ruin-day:focus-visible, ruin-calendar-step:focus-visible, ruin-slider:focus-visible {
  outline: 2px solid #2f6fdf; outline-offset: -1px;
}
ruin-slider {
  display: flex; align-items: center; box-sizing: border-box; width: 200px; height: 20px; padding: 0 7px; margin-bottom: 4px;
}
/* Whatever a page's own sliders look like, these show the colors. */
ruin-slider > ruin-track {
  height: 10px !important; margin: 0 !important; border-radius: 5px !important;
  box-shadow: inset 0 0 0 1px rgba(0, 0, 0, 0.2) !important;
}
ruin-slider ruin-fill { background: transparent !important }
ruin-slider.hue > ruin-track { background: linear-gradient(90deg, #f00, #ff0, #0f0, #0ff, #00f, #f0f, #f00) !important }
ruin-slider.saturation > ruin-track { background: linear-gradient(90deg, var(--ruin-gray), var(--ruin-pure)) !important }
ruin-slider.value > ruin-track { background: linear-gradient(90deg, #000, var(--ruin-bright)) !important }
ruin-field {
  display: block; box-sizing: border-box; width: 200px; padding: 3px 5px; overflow: hidden; border: 1px solid #767676;
  border-radius: 2px; line-height: 1.2; cursor: text;
}
ruin-field:focus { outline: 2px solid #2f6fdf; outline-offset: 0 }
input:is([type="date"], [type="month"], [type="week"], [type="datetime-local"]) {
  position: relative; padding-inline-end: 22px;
}
ruin-picker-icon {
  display: block; position: absolute; inset-inline-end: 5px; top: calc(50% - 6px); box-sizing: border-box; width: 12px;
  height: 12px; border: 1.5px solid; border-top-width: 4px; border-radius: 2px; cursor: default;
}
ruin-list {
  display: block; flex: 1; align-self: stretch; margin: -1px -6px; padding: 1px 0; overflow-y: auto; white-space: pre;
}
ruin-list > ruin-option:checked { background-color: #2f6fdf; color: #fff }
ruin-list > ruin-option { padding-right: 16px }
select:focus-visible ruin-list > ruin-option.active { outline: 1px dotted currentColor; outline-offset: -1px }
ruin-view { display: block; position: fixed; left: 0; top: 0; width: 100%; height: 100%; z-index: 2147483647; pointer-events: none }
ruin-view-group, ruin-view-pair, ruin-view-old, ruin-view-new, ruin-view-picture { display: block; position: absolute; left: 0; top: 0 }
ruin-view-group {
  animation-name: -ua-view-transition-group-anim; animation-duration: 0.25s; animation-fill-mode: both;
}
ruin-view-pair { width: 100%; height: 100% }
ruin-view-old, ruin-view-new { width: 100%; animation-name: -ua-view-transition-fade-out }
ruin-view-new { animation-name: -ua-view-transition-fade-in }
ruin-view-pair[data-both] { isolation: isolate }
ruin-view-pair[data-both] > ruin-view-old, ruin-view-pair[data-both] > ruin-view-new { mix-blend-mode: plus-lighter }
ruin-view-pair, ruin-view-old, ruin-view-new {
  animation-duration: inherit; animation-fill-mode: inherit; animation-delay: inherit;
  animation-timing-function: inherit; animation-iteration-count: inherit; animation-direction: inherit;
  animation-play-state: inherit;
}
ruin-view-picture { width: 100%; height: 100%; transform-origin: 0 0 }
@keyframes -ua-view-transition-group-anim { }
@keyframes -ua-view-transition-fade-out { to { opacity: 0 } }
@keyframes -ua-view-transition-fade-in { from { opacity: 0 } }
ruin-text { display: block; position: relative; white-space: pre; min-height: 1.2em }
ruin-caret, ruin-selection, ruin-preedit {
  position: absolute; left: 0; top: 0; bottom: 0; visibility: hidden; pointer-events: none;
}
ruin-preedit { top: auto; width: 0; height: 1px; background-color: currentColor }
ruin-preedit.on { visibility: visible }
ruin-caret { width: 1px; background-color: currentColor }
ruin-selection { width: 0; background-color: rgba(47, 111, 223, 0.35) }
ruin-caret.on, ruin-selection.on { visibility: visible }
ruin-caret.on { animation: ruin-caret-blink 1s step-end infinite }
@keyframes ruin-caret-blink { 50% { background-color: transparent } }
ruin-caret[data-user="2"] { background-color: #d93a3a } ruin-selection[data-user="2"] { background-color: rgba(217, 58, 58, 0.35) }
ruin-caret[data-user="3"] { background-color: #2e9e4f } ruin-selection[data-user="3"] { background-color: rgba(46, 158, 79, 0.35) }
ruin-caret[data-user="4"] { background-color: #d9a400 } ruin-selection[data-user="4"] { background-color: rgba(217, 164, 0, 0.35) }
ruin-caret[data-user="5"] { background-color: #9b4dd6 } ruin-selection[data-user="5"] { background-color: rgba(155, 77, 214, 0.35) }
ruin-caret[data-user="6"] { background-color: #e06a1b } ruin-selection[data-user="6"] { background-color: rgba(224, 106, 27, 0.35) }
ruin-caret[data-user="7"] { background-color: #1aa3b3 } ruin-selection[data-user="7"] { background-color: rgba(26, 163, 179, 0.35) }
ruin-caret[data-user="8"] { background-color: #d6458f } ruin-selection[data-user="8"] { background-color: rgba(214, 69, 143, 0.35) }
ruin-handle {
  display: block; position: absolute; left: 0; top: 0; overlay: auto; z-index: 1; width: 40px; height: 36px;
  --ruin-line: 1.2em; margin-top: var(--ruin-line); color: #2f6fdf; cursor: default; visibility: hidden;
}
ruin-handle[data-end="start"] { margin-left: -34px }
ruin-handle[data-end="end"] { margin-left: -6px }
ruin-handle.on { visibility: visible }
ruin-handle::before {
  content: ""; position: absolute; left: 6px; top: 0; width: 22px; height: 22px; border-radius: 0 50% 50% 50%;
  background-color: currentColor;
}
ruin-handle[data-end="start"]::before { left: 12px; border-radius: 50% 0 50% 50% }
ruin-handle[data-user="2"] { color: #d93a3a }
ruin-handle[data-user="3"] { color: #2e9e4f }
ruin-handle[data-user="4"] { color: #d9a400 }
ruin-handle[data-user="5"] { color: #9b4dd6 }
ruin-handle[data-user="6"] { color: #e06a1b }
ruin-handle[data-user="7"] { color: #1aa3b3 }
ruin-handle[data-user="8"] { color: #d6458f }
[touch-control] {
  touch-action: none; user-select: none; --touch-x: 0; --touch-y: 0; --touch-origin-x: 0px; --touch-origin-y: 0px;
  --touch-scale: 1;
}
[touch-control]:state(moved) { translate: var(--touch-move-x) var(--touch-move-y); scale: var(--touch-scale) }
ruin-edit-menu {
  display: flex; position: absolute; left: 0; top: 0; overlay: auto; z-index: 2; box-sizing: border-box; padding: 4px;
  border-radius: 8px; background-color: #26282c; color: #fff; font-size: 14px; line-height: 20px; white-space: nowrap;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.35); cursor: default; visibility: hidden;
}
ruin-edit-menu.on { visibility: visible }
ruin-edit-item { display: block; padding: 10px 12px; border-radius: 5px }
ruin-edit-item[hidden] { display: none }
ruin-edit-item:active { background-color: #44474d }
ruin-keyboard {
  display: flex; flex-direction: column; gap: 4px; position: absolute; left: 0; top: 0; overlay: auto; z-index: 2;
  box-sizing: border-box; max-width: 100%; padding: 6px; border-radius: 6px; background-color: #26282c; color: #fff;
  font-size: 14px; line-height: 1.2; visibility: hidden;
}
ruin-keyboard.open { visibility: visible }
ruin-keyrow { display: flex; gap: 4px; justify-content: center }
ruin-key {
  display: flex; align-items: center; justify-content: center; width: 30px; min-width: 0; height: 32px;
  padding: 0 6px; border-radius: 4px; background-color: #44474d; cursor: default;
}
ruin-key:is([data-key="shift"], [data-key="symbols"], [data-key="backspace"], [data-key="enter"], [data-key=".com"]) {
  width: auto; min-width: 30px;
}
ruin-key[data-key="space"] { width: 150px }
ruin-keyboard[data-mode="email"] ruin-key[data-key="space"] { width: 80px }
ruin-keyboard[data-mode="numeric"] ruin-key, ruin-keyboard[data-mode="decimal"] ruin-key,
ruin-keyboard[data-mode="number"] ruin-key, ruin-keyboard[data-mode="tel"] ruin-key { width: 44px }
ruin-keyboard[data-layout="abc"] ruin-key, ruin-keyboard[data-layout="dpad"] ruin-key { width: 34px }
ruin-keyboard[data-layout="abc"] ruin-key[data-key="space"],
ruin-keyboard[data-layout="abc"] ruin-key[data-key="backspace"] { width: 110px }
ruin-keyboard[data-layout="dpad"] ruin-key[data-key="space"] { width: 34px }
ruin-keyboard[data-layout="abc"] ruin-key:is([data-key="shift"], [data-key="symbols"], [data-key="enter"], [data-key=".com"]),
ruin-keyboard[data-layout="dpad"] ruin-key:is([data-key="shift"], [data-key="symbols"], [data-key="enter"], [data-key=".com"]) { width: auto }
ruin-key.on { background-color: #5b6270 }
ruin-key.locked { background-color: #7a8396 }
ruin-key:focus { background-color: #2f6fdf }
"#;

/// What [`USER_AGENT_CSS`] has besides on a character grid, a terminal: a sheet of its own, so that only the pages on
/// one parse it and keep its rules.
#[doc(hidden)]
pub const GRID_CSS: &str = r#"
@media (grid) {
  body { margin: 0 }
  h1, h2, h3, h4, h5, h6 { margin: 1em 0 }
  ul, ol, dd, blockquote, figure { margin-inline-start: 0; padding-inline-start: 2em }
  a:focus-visible { outline: none; background-color: #2f6fdf; color: #fff }
  button, select, input, textarea { border: none; border-radius: 0; padding: 0 0.5em }
  input, textarea, select { min-width: 4em }
  button:focus-visible, select:focus-visible { outline: none; background-color: #2f6fdf; color: #fff }
  ruin-file-button { border: none; border-radius: 0; padding: 0 1ch }
  ruin-file-name { margin-inline-start: 1ch }
  input[type="file"], input[type="image"] { padding: 0 }
  input:focus, textarea:focus { outline: none; background-color: #dbe6fb }
  input[type="checkbox"]:focus, input[type="radio"]:focus, input[type="range"]:focus {
    background-color: transparent;
  }
  input[type="submit"]:focus, input[type="reset"]:focus, input[type="button"]:focus { background-color: #efefef }
  input[type="submit"]:focus-visible, input[type="reset"]:focus-visible, input[type="button"]:focus-visible,
  input[type="file"]:focus-visible > ruin-file-button {
    outline: none; background-color: #2f6fdf; color: #fff;
  }
  input[type="file"]:focus { background-color: transparent }
  ruin-caret { background-color: transparent }
  ruin-caret.on { animation: none }
  ruin-shown, ruin-text, ruin-option, ruin-group { min-height: 1em }
  ruin-option, ruin-group { padding: 0 0.5em }
  ruin-list { margin: 0 -0.5em; padding: 0 }
  ruin-arrow { width: 0.5em; height: 1em; margin: 0 0 0 0.5em; border: none; transform: none }
  ruin-arrow::before { content: "▾" }
  input[type="checkbox"], input[type="radio"] {
    width: 1.5em; min-width: 0; height: 1em; margin: 0 0.5em 0 0; padding: 0; background-color: transparent; color: inherit;
  }
  input[type="checkbox"]:checked, input[type="radio"]:checked, input[type="checkbox"]:indeterminate,
  input[type="checkbox"]:disabled, input[type="radio"]:disabled { background-color: transparent }
  input[type="checkbox"]::before { content: "[" }
  input[type="checkbox"]::after { content: "]" }
  input[type="radio"]::before { content: "(" }
  input[type="radio"]::after { content: ")" }
  input[type="checkbox"] > ruin-check, input[type="radio"] > ruin-check,
  input[type="checkbox"]:indeterminate > ruin-check {
    width: 0.5em; height: 1em; margin: 0; border: none; transform: none; background-color: transparent;
  }
  input[type="checkbox"] > ruin-check::before { content: "x" }
  input[type="checkbox"]:indeterminate > ruin-check::before { content: "-" }
  input[type="radio"] > ruin-check::before { content: "•" }
  input[type="checkbox"]:focus-visible, input[type="radio"]:focus-visible {
    outline: none; background-color: #2f6fdf; color: #fff;
  }
  input[type="range"] { height: 1em; margin: 0; padding: 0 0.5em; min-width: 6em; color: inherit }
  input[type="range"]:focus-visible { outline: none; background-color: #2f6fdf }
  ruin-track { height: 1em; border-radius: 0; background-color: rgba(128, 128, 128, 0.35) }
  ruin-fill { border-radius: 0 }
  ruin-thumb {
    width: 0.5em; height: 1em; margin: 0 -0.5em 0 0; border: none; border-radius: 0; background-color: currentColor;
    box-shadow: none;
  }
  ruin-handle, ruin-keyboard { display: none }
}
"#;

fn status_json(s: Status) -> String {
    match s {
        Status::Supported => "\"supported\"".into(),
        Status::Planned(m) => format!("\"planned {m}\""),
    }
}

/// The supported subset as JSON: elements, attributes, selectors, properties and values, each with its status.
pub fn spec_json() -> String {
    let mut out = String::from("{\n  \"elements\": [");
    for (i, e) in ELEMENTS.iter().enumerate() {
        out += if i == 0 { "\n" } else { ",\n" };
        out += &format!(
            "    {{\"name\":{},\"meaning\":{},\"status\":{}}}",
            json::string(e.name),
            json::string(e.meaning),
            status_json(e.status)
        );
    }
    out += "\n  ],\n  \"attributes\": [";
    for (i, (n, m)) in ATTRIBUTES.iter().enumerate() {
        out += if i == 0 { "\n" } else { ",\n" };
        out += &format!("    {{\"name\":{},\"meaning\":{}}}", json::string(n), json::string(m));
    }
    out += ",\n    {\"name\":\"data-*\",\"meaning\":\"Your own data, for scripts and attribute selectors\"}";
    out += ",\n    {\"name\":\"on*\",\"meaning\":\"Kept on the element, but runs nothing; `data-on-EVENT` calls a handler of your app's\"}";
    out += "\n  ],\n  \"roles\": [";
    for (i, r) in crate::dom::markup::ARIA_ROLES.iter().enumerate() {
        out += if i == 0 { "" } else { ", " };
        out += &json::string(r);
    }
    out += "\n  ],\n  \"selectors\": {\n    \"simple\": [\"type\", \"*\", \".class\", \"#id\", \"[attr]\", \"[attr=value]\", \"[attr~=value]\", \"[attr|=value]\", \"[attr^=value]\", \"[attr$=value]\", \"[attr*=value]\", \"[attr=value i]\", \"[attr=value s]\"],\n    \"combinators\": [\"descendant (space)\", \"child (>)\", \"next sibling (+)\", \"subsequent sibling (~)\"],\n    \"pseudo_classes\": [";
    for (i, p) in selector::pseudo_classes().enumerate() {
        if i > 0 {
            out += ", ";
        }
        out += &json::string(&format!(":{p}"));
    }
    out += "]\n  },\n  \"properties\": [";
    for (i, p) in props::PROPERTIES.iter().enumerate() {
        out += if i == 0 { "\n" } else { ",\n" };
        out += &format!(
            "    {{\"name\":{},\"group\":{},\"values\":{},\"inherited\":{},\"status\":{}}}",
            json::string(p.name),
            json::string(p.group),
            json::string(&if p.status == Status::Supported {
                format!("{} | inherit | initial | unset | revert", p.syntax)
            } else {
                p.syntax.to_owned()
            }),
            p.inherited,
            status_json(p.status)
        );
    }
    out += "\n  ],\n  \"left_out\": [";
    for (i, (name, instead)) in props::UNSUPPORTED.iter().enumerate() {
        out += if i == 0 { "\n" } else { ",\n" };
        out += &format!(
            "    {{\"name\":{},\"instead\":{}}}",
            json::string(name),
            json::string(instead)
        );
    }
    out += "\n  ],\n  \"not_yet\": [";
    for (i, name) in props::NOT_YET.iter().enumerate() {
        out += if i == 0 { "" } else { ", " };
        out += &json::string(name);
    }
    out += "],\n  \"units\": [";
    for (i, unit) in values::UNITS.iter().enumerate() {
        out += if i == 0 { "" } else { ", " };
        out += &json::string(unit);
    }
    out += "],\n";
    out += "  \"colors\": [\"#rgb\", \"#rgba\", \"#rrggbb\", \"#rrggbbaa\", \"rgb()\", \"rgba()\", \"hsl()\", \"hsla()\", \"hwb()\", \"lab()\", \"lch()\", \"oklab()\", \"oklch()\", \"color()\", \"color-mix()\", \"light-dark()\", \"contrast-color()\", \"alpha()\", \"relative colors (rgb(from c r g b))\", \"named colors\", \"transparent\", \"currentColor\"],\n";
    out += "  \"custom_properties\": \"--name: value; read with var(--name, fallback)\",\n";
    out += &format!(
        "  \"registered_properties\": {},\n",
        json::string(&format!(
            "@property --name {{ syntax: '<length>'; inherits: false; initial-value: 0px }}: {}; registered values are computed and transition and animate",
            property::SUPPORTED
        ))
    );
    out += "  \"substitutions\": [\"var(--name, fallback)\", \"env()\", \"light-dark()\", \"inherit(--name, fallback)\", \"if(style(--name: value): a; media(...): b; supports(...): c; else: d)\", \"--function(arguments)\", \"attr(name type?, fallback)\", \"random(key?, min, max, step?)\", \"random-item(key, item, ...)\", \"sibling-index()\", \"sibling-count()\"],\n";
    out += "  \"at_rules\": [\"@media\", \"@supports\", \"@layer\", \"@scope\", \"@function\", \"@container\", \"@keyframes\", \"@starting-style\", \"@-ruin-exit-style\", \"@position-try\", \"@counter-style\", \"@property\", \"@font-face\", \"@font-palette-values\", \"@font-feature-values\"]\n}\n";
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dom::{Atoms, SourceId};

    /// Every element has a computed style, and every restyle copies and compares them, so its size is what each
    /// new property costs. A new property goes in an `Option<Arc<..>>` group of rare ones (as `border_image`
    /// is) unless most elements set it; raise this bound only on purpose, and check the bench's restyle scenes.
    #[test]
    fn computed_styles_stay_small() {
        let size = size_of::<ComputedStyle>();
        assert!(
            size <= SIZE_BOUND,
            "ComputedStyle grew to {size} bytes, past {SIZE_BOUND}"
        );
    }

    // 1376: CSS Anchor Positioning's properties, all in one group.
    // 1384: svg shapes' geometry properties, all in one group.
    // 1392: the scroll snap properties, all in one group.
    // 1416: inherited font features add 24 bytes: an optional shared slice and compact keyword sets.
    // The initial style and ordinary text allocate no feature storage.
    // 1424: seven one-byte keywords together (`writing-mode`, `text-orientation`, `text-combine-upright`,
    // `image-orientation` and the three ruby properties) take one more 8-byte step.
    // 1432: CSS Scroll-driven Animations' named timelines and `timeline-scope`, all in one group.
    // 1440: `background-clip`, `-origin`, `-attachment` and `-blend-mode`, all in one group.
    // 1448: CSS Motion Path's `offset-*` properties and `transform-box`, all in one group.
    // 1456: underline placement, skip-ink, emphasis marks and `caret-color`, all in one inherited group.
    // 1464: the multi-column layout and break properties, all in one group.
    // 1472: `color-scheme`, `accent-color`, `print-color-adjust` and `forced-color-adjust`, all in one group.
    // 1480: the text spacing, justification, wrapping style and hyphenation properties, all in one group.
    // 1488: the mask longhands, all in one group.
    // 1496: `display: -ruin-layout(<name>)`'s layout and the layout its parent is, in one group.
    // 1504: `appearance: host(<name>)`'s look.
    // 1512: corners' radii down, apart from those across, in one group.
    // 1520: what the font's own units (`ex`, `ch`) are, shared by the elements in it.
    // 1528: `-ruin-host-bend`, an angle and what it goes about, or none.
    // 1536: the table properties that are inherited, in one group.
    // 1544: the one-byte `will-change`, `scrollbar-gutter` and `field-sizing` take one more 8-byte step.
    // 1552: the shape lines wrap around beside a float, in one group.
    // 1560: `view-transition-name` and `view-transition-class`, in one group.
    // 1568: `corner-shape`'s four corners, in one group.
    // 1576: `overlay`, an element's place in the top layer, which every box is asked for as it's laid out and drawn.
    // 1584: `content-visibility`, `contain-intrinsic-size` and `overflow-anchor`, all in one group.
    const SIZE_BOUND: usize = 1584;

    #[test]
    fn user_agent_sheet_is_clean() {
        for css in [USER_AGENT_CSS, GRID_CSS] {
            let mut atoms = Atoms::default();
            let mut diags = Vec::new();
            let s = parse_sheet(css, SourceId(0), 0, Origin::UserAgent, &mut atoms, &mut diags);
            assert!(diags.is_empty(), "{diags:?}");
            assert!(s.rules.len() > 10);
        }
    }

    /// Every length unit `ruin spec` lists is one the parser converts.
    #[test]
    fn listed_length_units_are_read() {
        let lengths = values::UNITS
            .iter()
            .take_while(|u| !u.starts_with("fr "))
            .filter(|u| **u != "%");
        for unit in lengths {
            assert!(values::dimension(1.0, unit).is_some(), "{unit}");
        }
    }

    #[test]
    fn spec_lists_everything() {
        let j = spec_json();
        assert!(j.contains("[attr=value i]"));
        assert!(j.contains("[attr=value s]"));
        assert!(j.contains("\"name\":\"grid-template-columns\""));
        assert!(j.contains("\"status\":\"planned M"));
        assert!(j.contains("\":hover\""));
        assert!(j.contains("\"name\":\"table-layout\""));
        assert!(j.contains("{\"name\":\"-webkit-box-orient\",\"instead\":"));
    }
}
