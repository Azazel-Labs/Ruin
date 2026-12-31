
use crate::dom::{Atoms, Diagnostic, SourceId};
use crate::style::sheet::{InlineScratch, Origin, Place, StyleSheet, parse_inline_into, parse_sheet_at};

thread_local! {
    /// How many tokens `end` has read.
    pub(super) static READ: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn read(css: &str, web: bool) -> (StyleSheet, Vec<Diagnostic>) {
    let mut diags = Vec::new();
    let place = Place::default().on_web(web);
    let mut atoms = Atoms::default();
    let sheet = parse_sheet_at(&place, css, SourceId(0), 0, Origin::Author, &mut atoms, &mut diags);
    (sheet, diags)
}

/// What each rule and keyframe of `sheet` declares.
fn declared(sheet: &StyleSheet) -> Vec<String> {
    let rules = sheet.rules.iter().map(|r| {
        let decls = r.declarations.iter().map(|d| format!("{:?} {}", d.decl, d.important));
        decls.collect::<Vec<_>>().join("; ")
    });
    rules
        .chain(sheet.keyframes.iter().map(|k| k.name.to_string()))
        .collect()
}

/// Asserts that a page of the web's reads `old` as `new`, with nothing to say.
fn same(old: &str, new: &str) {
    let (was, told) = read(old, true);
    assert!(told.is_empty(), "{old}: {told:?}");
    let (is, told) = read(new, false);
    assert!(told.is_empty(), "{new}: {told:?}");
    assert_eq!(declared(&was), declared(&is), "{old}");
}

fn block(old: &str, new: &str) {
    same(&format!("a {{ {old} }}"), &format!("a {{ {new} }}"));
}

#[test]
fn old_names_are_the_standards() {
    for (old, new) in [
        (
            "-webkit-transform: rotate(4deg) !important",
            "transform: rotate(4deg) !important",
        ),
        ("-WebKit-Box-Shadow : 0 1px 2px red", "box-shadow: 0 1px 2px red"),
        ("-webkit-user-select: none", "user-select: none"),
        ("-webkit-border-radius: 4px 5px", "border-radius: 4px 5px"),
        ("-webkit-box-sizing: border-box", "box-sizing: border-box"),
        ("-webkit-backdrop-filter: blur(4px)", "backdrop-filter: blur(4px)"),
        ("-webkit-background-clip: text", "background-clip: text"),
        ("-webkit-writing-mode: vertical-rl", "writing-mode: vertical-rl"),
        (
            "-webkit-margin-start: 1px; -webkit-margin-end: 2px",
            "margin-inline-start: 1px; margin-inline-end: 2px",
        ),
        (
            "-webkit-margin-before: 1px; -webkit-margin-after: 2px",
            "margin-block-start: 1px; margin-block-end: 2px",
        ),
        (
            "-webkit-padding-start: 0; -webkit-padding-end: 3px",
            "padding-inline-start: 0; padding-inline-end: 3px",
        ),
        ("-webkit-mask-composite: xor", "mask-composite: exclude"),
        ("-webkit-mask-composite: source-out", "mask-composite: subtract"),
        ("-webkit-transform: var(--a)", "transform: var(--a)"),
        (
            "transition: -webkit-transform 1s, opacity 2s",
            "transition: transform 1s, opacity 2s",
        ),
        (
            "-webkit-transition: -webkit-transform 1s cubic-bezier(0, 0, 1, 1), -webkit-filter 1s",
            "transition: transform 1s cubic-bezier(0, 0, 1, 1), filter 1s",
        ),
        // The standard's own.
        ("-webkit-text-stroke: 1px red", "-webkit-text-stroke: 1px red"),
        ("-webkit-line-clamp: 2", "-webkit-line-clamp: 2"),
        ("--x: -webkit-transform", "--x: -webkit-transform"),
    ] {
        block(old, new);
    }
    same(
        "@-webkit-keyframes spin { to { -webkit-transform: rotate(9deg) } } a:hover { b { -webkit-order: 2 } }",
        "@keyframes spin { to { transform: rotate(9deg) } } a:hover { b { order: 2 } }",
    );
}

#[test]
fn the_old_boxs_properties_are_a_flex_boxs() {
    for (old, new) in [
        (
            "display: -webkit-flex; display: -webkit-inline-flex",
            "display: flex; display: inline-flex",
        ),
        (
            "-webkit-box-pack: justify; -webkit-box-align: end; -webkit-box-align: center",
            "justify-content: space-between; align-items: flex-end; align-items: center",
        ),
        (
            "-webkit-box-flex: 1; -webkit-box-ordinal-group: 3",
            "flex-grow: 1; order: 2",
        ),
        (
            "-webkit-box-orient: vertical; -webkit-box-direction: normal; flex-direction: column",
            "-webkit-box-orient: vertical; flex-direction: column",
        ),
        (
            "-webkit-box-direction: reverse; -webkit-box-orient: vertical",
            "flex-direction: row-reverse; -webkit-box-orient: vertical",
        ),
        // The standard's own, with a clamp.
        (
            "display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 3; overflow: hidden",
            "display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 3; overflow: hidden",
        ),
    ] {
        block(old, new);
    }
}

#[test]
fn what_has_nothing_to_do_is_left_out_quietly() {
    block(
        "color: red; -webkit-tap-highlight-color: rgba(0, 0, 0, 0); -webkit-font-smoothing: antialiased; \
             -moz-osx-font-smoothing: grayscale; -webkit-text-size-adjust: 100%; text-size-adjust: none; top: 1px; \
             -webkit-user-drag: none",
        "color: red; top: 1px",
    );
    // A browser is told from another by these: Ruin has neither.
    same(
        "@supports (-webkit-touch-callout: none) { a { color: red } }
             @supports ((-webkit-backdrop-filter: blur(1px)) or (backdrop-filter: none)) { b { color: red } }
             @supports (display: -webkit-box) { i { color: red } }",
        "b { color: red } i { color: red }",
    );
}

#[test]
fn what_ruin_has_not_got_is_still_told() {
    for (css, code) in [
        ("-webkit-mask-box-image: none", "unsupported-property"),
        ("-webkit-box-decoration-break: clone", "unsupported-property"),
        ("-webkit-transform: nope", "invalid-value"),
        ("-webkit-mask-composite: plus-lighter", "invalid-value"),
    ] {
        let css = format!("a {{ {css} }}");
        let told = read(&css, true).1;
        assert_eq!(told.len(), 1, "{css}: {told:?}");
        assert_eq!(told[0].code, code, "{css}");
        assert!(told[0].span.start >= 4 && (told[0].span.end as usize) < css.len());
    }
}

#[test]
fn a_page_of_ruins_own_takes_none() {
    for css in [
        "-webkit-transform: none",
        "-webkit-user-select: none",
        "-webkit-tap-highlight-color: red",
        "display: -webkit-flex",
        "-webkit-box-pack: justify",
    ] {
        let (sheet, told) = read(&format!("a {{ {css} }}"), false);
        assert_eq!(told.len(), 1, "{css}: {told:?}");
        assert!(sheet.rules.iter().all(|r| r.declarations.is_empty()), "{css}");
    }
}

#[test]
fn odd_text_is_read_to_its_end() {
    for css in [
        "-webkit-tap-highlight-color",
        "-webkit-tap-highlight-color:",
        "-webkit-tap-highlight-color: a(b",
        "-webkit-tap-highlight-color:hover { color: red }",
        "a { -webkit-box-orient: vertical; -webkit-tap-highlight-color: red }}",
        "a { display: -webkit-box",
        "(-webkit-a:(-webkit-b:(-webkit-c:",
    ] {
        read(css, true);
    }
}

/// A longer sheet takes work by its length, whatever is in it.
#[test]
fn a_long_sheet_is_read_once() {
    for part in [
        "-webkit-user-drag:[;",
        "-webkit-user-drag:(;",
        "-webkit-user-drag:a",
        "-webkit-user-drag:];",
        "-webkit-user-drag:x{",
        "-webkit-user-drag:[;{",
    ] {
        for end in ["", "{", "}", "{color:red}"] {
            let n = 2000;
            READ.set(0);
            read(&(part.repeat(n) + end), true);
            assert!(READ.get() <= 10 * n, "{part} and {end}: {}", READ.get());
        }
    }
}

#[test]
fn a_style_attribute_is_read_as_its_page_is() {
    let read = |web: bool| {
        let (mut diags, mut out) = (Vec::new(), Vec::new());
        let mut scratch = InlineScratch::default();
        scratch.set_web(web);
        let css = "-webkit-user-select: none; -webkit-font-smoothing: auto";
        parse_inline_into(css, SourceId(0), 0, &mut diags, &mut scratch, &mut out);
        (out.len(), diags.len())
    };
    assert_eq!([read(true), read(false)], [(1, 0), (0, 2)]);
}
