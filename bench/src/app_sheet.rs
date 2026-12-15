//! A big application style sheet, the kind an app puts in front of every page: a utility framework's scales of
//! spacing, sizes and colors (with hover, focus and breakpoint variants), components written with nesting,
//! custom properties, `calc()`, gradients and shadows, in layers, with `@media`, `@container`, `@supports` and
//! `@keyframes` blocks. It's made the same way every run, with no files, so every version reads the same text.
//!
//! Some of it is what Sprig reports and leaves out, as app sheets written for browsers have: `@font-face`,
//! `@page`, vendor-prefixed properties and selectors, `table-layout` and `position: sticky`. So the diagnostics
//! are part of what's measured; [`DELIBERATE`] lists them, so the harness can tell them from a version that
//! can't read the rest.

use std::fmt::Write as _;

/// The beginnings of the text Sprig's diagnostics point at, for what the sheet leaves out on purpose.
pub const DELIBERATE: &[&str] = &[
    "@font-face",
    "@page",
    "-webkit-",
    "::-webkit-",
    ":-moz-",
    "-moz-",
    "table-layout",
    "sticky",
];

const COLORS: &[&str] = &[
    "slate", "gray", "zinc", "neutral", "stone", "red", "orange", "amber", "yellow", "lime", "green", "emerald",
    "teal", "cyan", "sky", "blue", "indigo", "violet", "purple", "fuchsia", "pink", "rose",
];
const SHADES: &[u32] = &[50, 100, 200, 300, 400, 500, 600, 700, 800, 900, 950];

/// The spacing scale: a class name's step (with `.` escaped, as in `p-0\.5`) and its size in quarter rems.
const SPACING: &[&str] = &[
    "0", "px", "0.5", "1", "1.5", "2", "2.5", "3", "3.5", "4", "5", "6", "7", "8", "9", "10", "11", "12", "14", "16",
    "20", "24", "28", "32", "36", "40", "44", "48", "52", "56", "60", "64", "72", "80", "96",
];

const BREAKPOINTS: &[(&str, u32)] = &[("sm", 640), ("md", 768), ("lg", 1024), ("xl", 1280), ("xxl", 1536)];

const COMPONENTS: &[&str] = &[
    "btn",
    "card",
    "badge",
    "alert",
    "modal",
    "dropdown",
    "menu",
    "menu-item",
    "tabs",
    "tab",
    "navbar",
    "sidebar",
    "toolbar",
    "tooltip",
    "popover",
    "field",
    "select",
    "checkbox",
    "radio",
    "switch",
    "slider",
    "progress",
    "avatar",
    "chip",
    "toast",
    "list",
    "list-item",
    "breadcrumb",
    "pagination",
    "accordion",
    "panel",
    "dialog",
    "drawer",
    "stepper",
    "timeline",
    "tree",
    "tree-item",
    "splitter",
    "statusbar",
    "inspector",
    "property-row",
    "color-swatch",
    "kbd",
    "tag",
    "banner",
    "callout",
    "segmented",
    "rating",
    "upload",
    "empty-state",
];
const VARIANTS: &[&str] = &["primary", "secondary", "success", "warning", "danger", "ghost"];
const SIZES: &[(&str, f32, f32)] = &[
    ("xs", 2.0, 11.0),
    ("sm", 4.0, 12.0),
    ("md", 6.0, 13.0),
    ("lg", 8.0, 15.0),
];

/// A color for shade `s` of color `c`, made up but stable.
fn hex(c: usize, s: usize) -> String {
    let light = 245 - s as u32 * 21;
    let r = (light + c as u32 * 37) % 256;
    let g = (light + c as u32 * 71) % 256;
    let b = (light + c as u32 * 113) % 256;
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// A spacing step's length.
fn space(step: &str) -> String {
    match step {
        "0" => "0px".into(),
        "px" => "1px".into(),
        s => format!("{}rem", s.parse::<f32>().unwrap_or(0.0) / 4.0),
    }
}

/// A spacing step as a class name: CSS escapes the `.`.
fn space_class(step: &str) -> String {
    step.replace('.', "\\.")
}

/// The sheet.
pub fn app_css() -> String {
    let mut css = String::with_capacity(600 * 1024);
    let out = &mut css;
    out.push_str("@layer reset, base, components, utilities;\n");
    for (i, weight) in [400, 500, 600, 700].iter().enumerate() {
        let _ = writeln!(
            out,
            "@font-face {{ font-family: \"Inter\"; font-weight: {weight}; font-display: swap; \
             src: url(\"fonts/inter-{i}.woff2\") format(\"woff2\") }}"
        );
    }
    out.push_str("@page { margin: 1cm }\n");
    reset(out);
    base(out);
    out.push_str("@layer components {\n");
    for (i, name) in COMPONENTS.iter().enumerate() {
        component(out, i, name);
    }
    containers(out);
    out.push_str("}\n");
    out.push_str("@layer utilities {\n");
    utilities(out, "");
    states(out);
    for &(bp, width) in BREAKPOINTS {
        let _ = writeln!(out, "@media (min-width: {width}px) {{");
        responsive(out, bp);
        out.push_str("}\n");
    }
    out.push_str("}\n");
    keyframes(out);
    supports(out);
    css
}

fn reset(out: &mut String) {
    out.push_str(
        r#"@layer reset {
*, ::before, ::after { box-sizing: border-box; border-width: 0; border-style: solid; border-color: var(--color-gray-200) }
html { line-height: 1.5; -webkit-text-size-adjust: 100%; font-family: var(--font-sans);
  -webkit-tap-highlight-color: transparent }
body { margin: 0; line-height: inherit; -webkit-font-smoothing: antialiased; -moz-osx-font-smoothing: grayscale }
h1, h2, h3, h4, h5, h6 { font-size: inherit; font-weight: inherit; margin: 0 }
a { color: inherit; text-decoration: inherit }
b, strong { font-weight: bolder }
code, kbd, samp, pre { font-family: var(--font-mono); font-size: 1em }
small { font-size: 80% }
button, input, select, textarea { font-family: inherit; font-size: 100%; font-weight: inherit; line-height: inherit;
  color: inherit; margin: 0; padding: 0 }
button, select { text-transform: none }
button, [type="button"], [type="reset"], [type="submit"] { background-color: transparent; background-image: none }
:-moz-focusring { outline: auto }
::-webkit-scrollbar { width: 8px; height: 8px }
::-webkit-scrollbar-thumb { background: var(--color-gray-400); border-radius: 4px }
blockquote, dl, dd, figure, p, pre { margin: 0 }
ol, ul, menu { list-style: none; margin: 0; padding: 0 }
textarea { overflow: auto }
img, svg, video, canvas { display: block; vertical-align: middle; max-width: 100%; height: auto }
[hidden]:where(:not([hidden="until-found"])) { display: none }
table { table-layout: fixed }
}
"#,
    );
}

fn base(out: &mut String) {
    out.push_str("@layer base {\n:root {\n");
    for (c, name) in COLORS.iter().enumerate() {
        for (s, shade) in SHADES.iter().enumerate() {
            let _ = writeln!(out, "  --color-{name}-{shade}: {};", hex(c, s));
        }
    }
    for (i, step) in SPACING.iter().enumerate().skip(2) {
        let _ = writeln!(out, "  --space-{i}: {};", space(step));
    }
    out.push_str(
        r#"  --font-sans: "Inter", ui-sans-serif, system-ui, sans-serif;
  --font-mono: ui-monospace, "Cascadia Code", Menlo, monospace;
  --radius-xs: 2px; --radius-sm: 4px; --radius-md: 6px; --radius-lg: 8px; --radius-xl: 12px; --radius-full: 9999px;
  --shadow-sm: 0 1px 2px rgb(0 0 0 / 0.05);
  --shadow-md: 0 4px 6px -1px rgb(0 0 0 / 0.1), 0 2px 4px -2px rgb(0 0 0 / 0.1);
  --shadow-lg: 0 10px 15px -3px rgb(0 0 0 / 0.1), 0 4px 6px -4px rgb(0 0 0 / 0.1);
  --ease-out: cubic-bezier(0, 0, 0.2, 1); --ease-in-out: cubic-bezier(0.4, 0, 0.2, 1);
  --bg: #f4f5f7; --panel: #ffffff; --panel-hover: #f8f9fb; --text: #1c2030; --muted: #667085; --line: #dde0e8;
  --accent: #5b5bd6; --accent-text: #ffffff; --focus: #7c8cff; --danger: #e5484d; --success: #30a46c;
}
.dark, [data-theme="dark"] {
  --bg: #12141a; --panel: #1b1e27; --panel-hover: #232733; --text: #e8eaf0; --muted: #8a90a0; --line: #2a2f3c;
  --accent: #7c5cff; --focus: #9d8cff;
}
body { background: var(--bg); color: var(--text); font-size: 13px }
:focus-visible { outline: 2px solid var(--focus); outline-offset: 2px }
input:placeholder-shown { text-overflow: ellipsis }
a:hover { text-decoration: underline }
hr { height: 0; color: inherit; border-top-width: 1px }
}
"#,
    );
}

/// A component: a nested rule with its states, parts, variants and sizes.
fn component(out: &mut String, i: usize, name: &str) {
    let c = COLORS[i % COLORS.len()];
    let radius = ["xs", "sm", "md", "lg", "xl"][i % 5];
    let _ = write!(
        out,
        r#".{name} {{
  display: {display}; align-items: center; gap: var(--space-{gap}); position: relative;
  padding: calc(var(--space-2) + 1px) var(--space-4); margin: 0;
  border: 1px solid var(--line); border-radius: var(--radius-{radius});
  background: linear-gradient(180deg, #ffffff 0%, #f3f4f8 100%);
  background-color: var(--panel); color: var(--text); font-size: 13px; line-height: 20px; font-weight: 500;
  box-shadow: 0 1px 2px rgb(0 0 0 / 0.05), inset 0 1px 0 rgb(255 255 255 / 0.4);
  transition: background-color 150ms ease, border-color 150ms ease, box-shadow 200ms ease-out, transform 100ms;
  min-width: calc(2rem + {i}px); max-width: calc(100% - 16px);
  &:hover {{ background-color: var(--panel-hover); border-color: var(--color-{c}-300) }}
  &:active {{ transform: translateY(1px); box-shadow: none }}
  &:focus-visible {{ outline: 2px solid var(--focus); outline-offset: 2px }}
  &:disabled, &[aria-disabled="true"] {{ opacity: 0.5; cursor: not-allowed; pointer-events: none }}
  & > .icon {{ width: 16px; height: 16px; flex-shrink: 0; color: var(--muted) }}
  & > .icon:only-child {{ margin: -2px }}
  &:has(> .icon:first-child) {{ padding-left: var(--space-3) }}
  &:not(:last-child) {{ margin-bottom: 4px }}
  &:is(.is-active, [aria-selected="true"], [data-state="open"]) {{
    background: linear-gradient(135deg, var(--color-{c}-500), var(--color-{c}-700));
    color: #fff; border-color: transparent;
  }}
  .toolbar & {{ border-radius: 0; box-shadow: none }}
  .dark & {{ background: linear-gradient(180deg, #232733 0%, #1b1e27 100%); border-color: #333a4a }}
  & + & {{ margin-left: -1px }}
  & > .{name}__label {{ overflow: hidden; text-overflow: ellipsis; white-space: nowrap; flex: 1 1 auto; min-width: 0 }}
  & .{name}__hint {{ font-size: 11px; color: var(--muted); letter-spacing: 0.01em }}
  @media (prefers-reduced-motion: reduce) {{ transition: none }}
  @media (max-width: 640px) {{ padding: var(--space-2); font-size: 12px }}
}}
"#,
        display = if i.is_multiple_of(3) { "inline-flex" } else { "flex" },
        gap = 2 + i % 6,
    );
    for (k, variant) in VARIANTS.iter().enumerate() {
        let v = COLORS[(i + k * 3) % COLORS.len()];
        let _ = writeln!(
            out,
            ".{name}--{variant} {{ background: var(--color-{v}-500); border-color: var(--color-{v}-600); \
             color: #fff; box-shadow: 0 1px 3px rgb(0 0 0 / 0.12), 0 0 0 1px {} inset; \
             &:hover:not(:disabled) {{ background: var(--color-{v}-600) }} \
             &:focus-visible {{ outline-color: var(--color-{v}-400); box-shadow: 0 0 0 3px rgba(91, 91, 214, 0.35) }} \
             &[data-loading] {{ background-image: repeating-linear-gradient(45deg, transparent 0 6px, rgba(255, 255, 255, 0.15) 6px 12px) }} }}",
            hex(i % COLORS.len(), 3 + k % 5)
        );
    }
    for &(size, pad, font) in SIZES {
        let _ = writeln!(
            out,
            ".{name}--{size} {{ padding: {pad}px {}px; font-size: {font}px; line-height: {}px; \
             border-radius: calc(var(--radius-{radius}) - 1px) }}",
            pad * 2.0,
            font + 6.0
        );
    }
    let _ = writeln!(
        out,
        ".{name}-group > .{name}:first-child:not(:only-child) {{ border-top-right-radius: 0; border-bottom-right-radius: 0 }}\n\
         .{name}-group > .{name}:last-child:not(:only-child) {{ border-top-left-radius: 0; border-bottom-left-radius: 0 }}\n\
         .{name}-group > .{name}:nth-child(2n+1 of :not([hidden])) {{ background-color: var(--panel-hover) }}\n\
         .{name}[data-size=\"compact\" i] .{name}__label, .{name}[data-dense] ~ .{name} {{ font-size: 12px }}\n\
         nav .{name} a[href^=\"https://\"]::after, .{name} a[target=\"_blank\"]::after {{ content: \"\\2197\"; margin-left: 2px }}"
    );
    // Browser sheets carry these; Sprig reports them.
    if i.is_multiple_of(10) {
        let _ = writeln!(
            out,
            ".{name}__sticky {{ position: sticky; top: 0; z-index: 10 }}\n\
             .{name}__scroll::-webkit-scrollbar {{ display: none }}\n\
             .{name}__clamp {{ overflow: hidden; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2 }}"
        );
    }
}

fn containers(out: &mut String) {
    out.push_str(
        r#".card-grid { container-type: inline-size; container-name: cards; display: grid; gap: 12px;
  grid-template-columns: repeat(auto-fill, minmax(220px, 1fr)) }
.sidebar { container-type: inline-size; container-name: side }
"#,
    );
    for (k, width) in [320, 480, 640, 800, 960, 1120].iter().enumerate() {
        let _ = writeln!(
            out,
            "@container cards (min-width: {width}px) {{ .card {{ padding: {}px; font-size: {}px }} \
             .card__label {{ font-size: {}px }} .card > .icon {{ width: {}px; height: {}px }} }}",
            8 + k * 2,
            13 + k,
            12 + k,
            16 + k * 4,
            16 + k * 4
        );
        let _ = writeln!(
            out,
            "@container side (width > {width}px) {{ .menu-item {{ padding-inline: {}px }} .tree-item {{ gap: {}px }} }}",
            8 + k * 2,
            4 + k
        );
    }
}

/// Utilities, with `prefix` before each class name (a breakpoint's `sm\:`, or none).
fn utilities(out: &mut String, prefix: &str) {
    let spacing: &[(&str, &[&str])] = &[
        ("p", &["padding"]),
        ("px", &["padding-left", "padding-right"]),
        ("py", &["padding-top", "padding-bottom"]),
        ("pt", &["padding-top"]),
        ("pr", &["padding-right"]),
        ("pb", &["padding-bottom"]),
        ("pl", &["padding-left"]),
        ("m", &["margin"]),
        ("mx", &["margin-left", "margin-right"]),
        ("my", &["margin-top", "margin-bottom"]),
        ("mt", &["margin-top"]),
        ("mr", &["margin-right"]),
        ("mb", &["margin-bottom"]),
        ("ml", &["margin-left"]),
        ("gap", &["gap"]),
        ("gap-x", &["column-gap"]),
        ("gap-y", &["row-gap"]),
        ("w", &["width"]),
        ("h", &["height"]),
        ("min-w", &["min-width"]),
        ("min-h", &["min-height"]),
        ("max-w", &["max-width"]),
        ("max-h", &["max-height"]),
        ("inset", &["inset"]),
        ("top", &["top"]),
        ("right", &["right"]),
        ("bottom", &["bottom"]),
        ("left", &["left"]),
        ("size", &["width", "height"]),
    ];
    for (name, props) in spacing {
        for (i, step) in SPACING.iter().enumerate() {
            let class = space_class(step);
            // Half the scale as lengths, half through the spacing variable, as frameworks of both kinds write.
            let value = if i % 2 == 0 || i < 2 {
                space(step)
            } else {
                format!("calc(var(--space-{i}) * 1)")
            };
            let _ = write!(out, ".{prefix}{name}-{class} {{");
            for p in *props {
                let _ = write!(out, " {p}: {value};");
            }
            out.push_str(" }\n");
            if name.starts_with('m') && name.len() <= 2 && i > 0 {
                let _ = write!(out, ".{prefix}-{name}-{class} {{");
                for p in *props {
                    let _ = write!(out, " {p}: calc({} * -1);", space(step));
                }
                out.push_str(" }\n");
            }
        }
    }
    for (name, value) in [
        ("1\\/2", "50%"),
        ("1\\/3", "33.333333%"),
        ("2\\/3", "66.666667%"),
        ("1\\/4", "25%"),
        ("3\\/4", "75%"),
        ("full", "100%"),
        ("auto", "auto"),
        ("fit", "fit-content"),
        ("min", "min-content"),
        ("max", "max-content"),
    ] {
        let _ = writeln!(
            out,
            ".{prefix}w-{name} {{ width: {value} }} .{prefix}h-{name} {{ height: {value} }}"
        );
    }
    for (name, value) in [
        ("block", "block"),
        ("inline-block", "inline-block"),
        ("inline", "inline"),
        ("flex", "flex"),
        ("inline-flex", "inline-flex"),
        ("grid", "grid"),
        ("inline-grid", "inline-grid"),
        ("hidden", "none"),
    ] {
        let _ = writeln!(out, ".{prefix}{name} {{ display: {value} }}");
    }
    for (name, decl) in [
        ("flex-row", "flex-direction: row"),
        ("flex-row-reverse", "flex-direction: row-reverse"),
        ("flex-col", "flex-direction: column"),
        ("flex-col-reverse", "flex-direction: column-reverse"),
        ("flex-wrap", "flex-wrap: wrap"),
        ("flex-nowrap", "flex-wrap: nowrap"),
        ("flex-1", "flex: 1 1 0%"),
        ("flex-auto", "flex: 1 1 auto"),
        ("flex-initial", "flex: 0 1 auto"),
        ("flex-none", "flex: none"),
        ("grow", "flex-grow: 1"),
        ("grow-0", "flex-grow: 0"),
        ("shrink", "flex-shrink: 1"),
        ("shrink-0", "flex-shrink: 0"),
        ("items-start", "align-items: flex-start"),
        ("items-end", "align-items: flex-end"),
        ("items-center", "align-items: center"),
        ("items-baseline", "align-items: baseline"),
        ("items-stretch", "align-items: stretch"),
        ("justify-start", "justify-content: flex-start"),
        ("justify-end", "justify-content: flex-end"),
        ("justify-center", "justify-content: center"),
        ("justify-between", "justify-content: space-between"),
        ("justify-around", "justify-content: space-around"),
        ("justify-evenly", "justify-content: space-evenly"),
        ("self-auto", "align-self: auto"),
        ("self-start", "align-self: flex-start"),
        ("self-center", "align-self: center"),
        ("self-end", "align-self: flex-end"),
        ("self-stretch", "align-self: stretch"),
        ("content-center", "align-content: center"),
        ("content-between", "align-content: space-between"),
        ("relative", "position: relative"),
        ("absolute", "position: absolute"),
        ("fixed", "position: fixed"),
        ("static", "position: static"),
        ("overflow-hidden", "overflow: hidden"),
        ("overflow-auto", "overflow: auto"),
        ("overflow-scroll", "overflow: scroll"),
        ("overflow-x-auto", "overflow-x: auto"),
        ("overflow-y-auto", "overflow-y: auto"),
        (
            "truncate",
            "overflow: hidden; text-overflow: ellipsis; white-space: nowrap",
        ),
        ("whitespace-nowrap", "white-space: nowrap"),
        ("whitespace-pre", "white-space: pre"),
        ("whitespace-pre-wrap", "white-space: pre-wrap"),
        ("break-words", "overflow-wrap: break-word"),
        ("text-left", "text-align: left"),
        ("text-center", "text-align: center"),
        ("text-right", "text-align: right"),
        ("uppercase", "text-transform: uppercase"),
        ("lowercase", "text-transform: lowercase"),
        ("capitalize", "text-transform: capitalize"),
        ("italic", "font-style: italic"),
        ("underline", "text-decoration-line: underline"),
        ("line-through", "text-decoration-line: line-through"),
        ("no-underline", "text-decoration-line: none"),
        ("cursor-pointer", "cursor: pointer"),
        ("cursor-default", "cursor: default"),
        ("cursor-not-allowed", "cursor: not-allowed"),
        ("pointer-events-none", "pointer-events: none"),
        ("pointer-events-auto", "pointer-events: auto"),
        ("visible", "visibility: visible"),
        ("invisible", "visibility: hidden"),
        ("isolate", "isolation: isolate"),
        ("border", "border-width: 1px"),
        ("border-0", "border-width: 0px"),
        ("border-2", "border-width: 2px"),
        ("border-t", "border-top-width: 1px"),
        ("border-b", "border-bottom-width: 1px"),
        ("border-dashed", "border-style: dashed"),
        ("border-dotted", "border-style: dotted"),
        ("aspect-square", "aspect-ratio: 1 / 1"),
        ("aspect-video", "aspect-ratio: 16 / 9"),
        ("object-cover", "object-fit: cover"),
        ("object-contain", "object-fit: contain"),
    ] {
        let _ = writeln!(out, ".{prefix}{name} {{ {decl} }}");
    }
    for n in 1..=12 {
        let _ = writeln!(
            out,
            ".{prefix}grid-cols-{n} {{ grid-template-columns: repeat({n}, minmax(0, 1fr)) }} \
             .{prefix}col-span-{n} {{ grid-column: span {n} / span {n} }} \
             .{prefix}row-span-{n} {{ grid-row: span {n} / span {n} }} \
             .{prefix}order-{n} {{ order: {n} }}"
        );
    }
    for (name, size, line) in [
        ("xs", 0.75, 1.0),
        ("sm", 0.875, 1.25),
        ("base", 1.0, 1.5),
        ("lg", 1.125, 1.75),
        ("xl", 1.25, 1.75),
        ("2xl", 1.5, 2.0),
        ("3xl", 1.875, 2.25),
        ("4xl", 2.25, 2.5),
    ] {
        let _ = writeln!(
            out,
            ".{prefix}text-{name} {{ font-size: {size}rem; line-height: {line}rem }}"
        );
    }
    for (name, weight) in [
        ("thin", 100),
        ("light", 300),
        ("normal", 400),
        ("medium", 500),
        ("semibold", 600),
        ("bold", 700),
        ("black", 900),
    ] {
        let _ = writeln!(out, ".{prefix}font-{name} {{ font-weight: {weight} }}");
    }
    for (name, value) in [
        ("none", "0px"),
        ("sm", "var(--radius-sm)"),
        ("", "var(--radius-md)"),
        ("lg", "var(--radius-lg)"),
        ("xl", "var(--radius-xl)"),
        ("full", "9999px"),
    ] {
        let sep = if name.is_empty() { "" } else { "-" };
        let _ = writeln!(
            out,
            ".{prefix}rounded{sep}{name} {{ border-radius: {value} }} \
             .{prefix}rounded-t{sep}{name} {{ border-top-left-radius: {value}; border-top-right-radius: {value} }}"
        );
    }
    for (name, value) in [
        ("sm", "0 1px 2px 0 rgb(0 0 0 / 0.05)"),
        ("", "0 1px 3px 0 rgb(0 0 0 / 0.1), 0 1px 2px -1px rgb(0 0 0 / 0.1)"),
        ("md", "0 4px 6px -1px rgb(0 0 0 / 0.1), 0 2px 4px -2px rgb(0 0 0 / 0.1)"),
        (
            "lg",
            "0 10px 15px -3px rgb(0 0 0 / 0.1), 0 4px 6px -4px rgb(0 0 0 / 0.1)",
        ),
        (
            "xl",
            "0 20px 25px -5px rgb(0 0 0 / 0.1), 0 8px 10px -6px rgb(0 0 0 / 0.1)",
        ),
        ("inner", "inset 0 2px 4px 0 rgb(0 0 0 / 0.05)"),
        ("none", "none"),
    ] {
        let sep = if name.is_empty() { "" } else { "-" };
        let _ = writeln!(out, ".{prefix}shadow{sep}{name} {{ box-shadow: {value} }}");
    }
    for o in (0..=100).step_by(5) {
        let _ = writeln!(out, ".{prefix}opacity-{o} {{ opacity: {} }}", o as f32 / 100.0);
    }
    for z in [0, 10, 20, 30, 40, 50] {
        let _ = writeln!(out, ".{prefix}z-{z} {{ z-index: {z} }}");
    }
    for d in [75, 100, 150, 200, 300, 500, 700, 1000] {
        let _ = writeln!(
            out,
            ".{prefix}duration-{d} {{ transition-duration: {d}ms }} .{prefix}delay-{d} {{ transition-delay: {d}ms }}"
        );
    }
    for (name, value) in [
        ("linear", "linear"),
        ("in", "cubic-bezier(0.4, 0, 1, 1)"),
        ("out", "cubic-bezier(0, 0, 0.2, 1)"),
        ("in-out", "cubic-bezier(0.4, 0, 0.2, 1)"),
    ] {
        let _ = writeln!(out, ".{prefix}ease-{name} {{ transition-timing-function: {value} }}");
    }
    for n in 1..=6 {
        let _ = writeln!(out, ".{prefix}line-clamp-{n} {{ line-clamp: {n}; overflow: hidden }}");
    }
}

/// Color utilities, and their hover and focus variants (`hover\:bg-red-500:hover`).
fn states(out: &mut String) {
    for (c, name) in COLORS.iter().enumerate() {
        for (s, shade) in SHADES.iter().enumerate() {
            let v = format!("var(--color-{name}-{shade})");
            let _ = writeln!(
                out,
                ".text-{name}-{shade} {{ color: {v} }} .bg-{name}-{shade} {{ background-color: {v} }} \
                 .border-{name}-{shade} {{ border-color: {v} }} .outline-{name}-{shade} {{ outline-color: {v} }}\n\
                 .hover\\:bg-{name}-{shade}:hover {{ background-color: {v} }} \
                 .hover\\:text-{name}-{shade}:hover {{ color: {v} }} \
                 .focus-visible\\:outline-{name}-{shade}:focus-visible {{ outline: 2px solid {v}; outline-offset: 2px }}\n\
                 .from-{name}-{shade} {{ background-image: linear-gradient(to right, {} 0%, transparent 100%) }} \
                 .ring-{name}-{shade} {{ box-shadow: 0 0 0 3px {} }}",
                hex(c, s),
                hex(c, (s + 2) % SHADES.len()),
            );
        }
    }
    out.push_str(
        r#".group:hover .group-hover\:visible { visibility: visible }
.group:focus-within .group-focus-within\:opacity-100 { opacity: 1 }
.peer:checked ~ .peer-checked\:bg-blue-500 { background-color: var(--color-blue-500) }
.disabled\:opacity-50:disabled { opacity: 0.5 }
.first\:mt-0:first-child { margin-top: 0px }
.last\:mb-0:last-child { margin-bottom: 0px }
.odd\:bg-gray-50:nth-child(odd) { background-color: var(--color-gray-50) }
.even\:bg-white:nth-child(even) { background-color: #fff }
.has-checked\:ring:has(:checked) { box-shadow: 0 0 0 2px var(--accent) }
.space-y-2 > :not(:last-child) { margin-bottom: 0.5rem }
.space-x-2 > :not(:last-child) { margin-right: 0.5rem }
.divide-y > :not(:first-child) { border-top-width: 1px }
"#,
    );
}

/// What changes at a breakpoint: a part of the utilities, under `bp\:`.
fn responsive(out: &mut String, bp: &str) {
    let prefix = format!("{bp}\\:");
    for (name, value) in [
        ("block", "block"),
        ("flex", "flex"),
        ("grid", "grid"),
        ("hidden", "none"),
    ] {
        let _ = writeln!(out, ".{prefix}{name} {{ display: {value} }}");
    }
    for n in 1..=12 {
        let _ = writeln!(
            out,
            ".{prefix}grid-cols-{n} {{ grid-template-columns: repeat({n}, minmax(0, 1fr)) }} \
             .{prefix}col-span-{n} {{ grid-column: span {n} / span {n} }}"
        );
    }
    for (i, step) in SPACING.iter().enumerate().take(16) {
        let class = space_class(step);
        let v = space(step);
        let _ = writeln!(
            out,
            ".{prefix}p-{class} {{ padding: {v} }} .{prefix}px-{class} {{ padding-left: {v}; padding-right: {v} }} \
             .{prefix}gap-{class} {{ gap: {v} }} .{prefix}m-{class} {{ margin: {v} }} .{prefix}w-{i} {{ width: {v} }}"
        );
    }
    for (name, size) in [("sm", 0.875), ("base", 1.0), ("lg", 1.125), ("xl", 1.25)] {
        let _ = writeln!(out, ".{prefix}text-{name} {{ font-size: {size}rem }}");
    }
}

fn keyframes(out: &mut String) {
    out.push_str(
        r#"@keyframes spin { to { transform: rotate(360deg) } }
@keyframes ping { 75%, 100% { transform: scale(2); opacity: 0 } }
@keyframes pulse { 50% { opacity: 0.5 } }
@keyframes bounce { 0%, 100% { transform: translateY(-25%); animation-timing-function: cubic-bezier(0.8, 0, 1, 1) }
  50% { transform: none; animation-timing-function: cubic-bezier(0, 0, 0.2, 1) } }
@keyframes fade-in { from { opacity: 0 } to { opacity: 1 } }
@keyframes fade-out { from { opacity: 1 } to { opacity: 0 } }
@keyframes slide-up { from { transform: translateY(8px); opacity: 0 } to { transform: none; opacity: 1 } }
@keyframes slide-down { from { transform: translateY(-8px); opacity: 0 } to { transform: none; opacity: 1 } }
@keyframes scale-in { from { transform: scale(0.95); opacity: 0 } to { transform: scale(1); opacity: 1 } }
@keyframes shimmer { from { transform: translateX(-200px) } to { transform: translateX(200px) } }
.animate-spin { animation: spin 1s linear infinite }
.animate-ping { animation: ping 1s cubic-bezier(0, 0, 0.2, 1) infinite }
.animate-pulse { animation: pulse 2s cubic-bezier(0.4, 0, 0.6, 1) infinite }
.animate-bounce { animation: bounce 1s infinite }
.animate-in { animation: fade-in 150ms var(--ease-out) both }
"#,
    );
}

fn supports(out: &mut String) {
    out.push_str(
        r#"@supports (display: grid) { .layout { display: grid; grid-template-columns: 240px 1fr 320px; gap: 0 } }
@supports not (display: grid) { .layout { display: flex } }
@supports selector(:has(a)) { .form:has(:checked) .submit { opacity: 0.6 } }
@supports (backdrop-filter: blur(4px)) {
  .glass { backdrop-filter: blur(12px) saturate(1.4); background-color: rgb(255 255 255 / 0.6) }
}
@media (prefers-color-scheme: dark) { :root:not(.light) { --bg: #12141a; --panel: #1b1e27; --text: #e8eaf0 } }
@media (hover: hover) and (pointer: fine) { .hover-lift:hover { transform: translateY(-2px); box-shadow: var(--shadow-lg) } }
@media print { .no-print { display: none } }
"#,
    );
}

/// A panel of an app made with the sheet: a toolbar, a list, cards in a grid and a form. Its own `<style>` comes
/// after the app's sheet, as a page's does.
pub fn panel_html(k: usize) -> String {
    let mut html = format!(
        r#"<html><head><link rel="stylesheet" href="app.css"><style>.panel-{k} {{ padding: 8px }}</style></head>
<body class="dark"><div class="panel panel-{k} flex flex-col gap-2 p-2">
<div class="toolbar flex items-center gap-1 px-2 py-1 border-b">"#
    );
    for (i, v) in VARIANTS.iter().enumerate() {
        let _ = write!(
            html,
            r#"<button class="btn btn--{v} btn--sm"><span class="icon"></span><span class="btn__label">Action {i}</span></button>"#
        );
    }
    html.push_str(r#"</div><ul class="list divide-y">"#);
    for i in 0..8 {
        let _ = write!(
            html,
            r#"<li class="list-item flex justify-between px-3 py-1{}"><span class="truncate">Item {i}</span><span class="badge badge--success">{}</span></li>"#,
            if i == 2 { " is-active" } else { "" },
            i * 7
        );
    }
    html.push_str(r#"</ul><div class="card-grid">"#);
    for i in 0..6 {
        let _ = write!(
            html,
            r#"<div class="card shadow-md rounded-lg"><p class="card__label text-sm text-gray-500">Metric {i}</p><p class="text-2xl font-bold">{}</p></div>"#,
            (i * 7919 + k) % 10_000
        );
    }
    html.push_str(
        r#"</div><div class="field flex flex-col gap-1"><label class="text-xs font-medium">Name</label><input class="w-full rounded border px-2 py-1" placeholder="Name"></div>
</div></body></html>"#,
    );
    html
}
