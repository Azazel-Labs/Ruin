//! What only a page of the web's may write ([`Place::on_web`](super::Place::on_web)): the names that properties, values
//! and `@keyframes` had with `-webkit-` before they were standard. Its tokens are given their standard names before
//! they're parsed, each where it was written, so nothing past here knows of the old ones.
//!
//! Most are in the Compatibility Standard (<https://compat.spec.whatwg.org/#css-properties>), the old flexible box's
//! too; `-webkit-user-select`, `-webkit-margin-start` and its like are in no standard. The old box differs from that
//! standard in one place, where the standard says itself that it doesn't work for the web: with a `line-clamp`,
//! `display: -webkit-box` is what [CSS Overflow](https://drafts.csswg.org/css-overflow-4/#webkit-line-clamp) says, a block.

use crate::style::props;
use crate::style::token::{Tok, Token, lowercase};

/// Properties with nothing to do in Ruin, which has no highlight where a tap lands, smooths all text alike, never
/// makes text larger than its page says, and drags no pictures by itself. They're left out, and nothing is said.
const IDLE: [&str; 8] = [
    "-webkit-tap-highlight-color",
    "-webkit-font-smoothing",
    "-moz-osx-font-smoothing",
    "-webkit-text-size-adjust",
    "text-size-adjust",
    "-webkit-user-drag",
    "-webkit-touch-callout",
    "-webkit-overflow-scrolling",
];

/// The standard name of the property `name`, lowercase, when it's an old one.
fn standard_name(name: &str) -> Option<&'static str> {
    let rest = name.strip_prefix("-webkit-")?;
    // One that Ruin knows by its old name, which is the standard's (`-webkit-text-stroke`).
    if props::spec(name).is_some() {
        return None;
    }
    Some(match rest {
        "margin-start" => "margin-inline-start",
        "margin-end" => "margin-inline-end",
        "margin-before" => "margin-block-start",
        "margin-after" => "margin-block-end",
        "padding-start" => "padding-inline-start",
        "padding-end" => "padding-inline-end",
        "padding-before" => "padding-block-start",
        "padding-after" => "padding-block-end",
        "box-align" => "align-items",
        "box-pack" => "justify-content",
        "box-flex" => "flex-grow",
        "box-ordinal-group" => "order",
        "box-orient" | "box-direction" => "flex-direction",
        // One Ruin leaves out has a reason to give, by its standard name.
        _ => match props::spec(rest) {
            Some(spec) => spec.name,
            None => props::UNSUPPORTED.iter().find(|(n, _)| *n == rest)?.0,
        },
    })
}

/// What the words of the value being read may be.
#[derive(Clone, Copy, PartialEq)]
enum Value {
    /// Nothing old.
    Plain,
    Display {
        clamped: bool,
    },
    /// Properties, as a `transition` names them.
    Names,
    Align,
    Pack,
    Direction {
        reverse: bool,
    },
    Composite,
    /// A `-webkit-box-ordinal-group`, which counts from 1 where `order` does from 0.
    Group,
}

impl Value {
    /// Of the property `name`, lowercase, as it's written.
    fn of(name: &str, block: Block) -> Value {
        match name {
            "display" => Value::Display { clamped: block.clamped },
            "transition" | "transition-property" | "will-change" => Value::Names,
            "-webkit-transition" | "-webkit-transition-property" => Value::Names,
            "-webkit-box-align" => Value::Align,
            "-webkit-box-pack" => Value::Pack,
            "-webkit-box-orient" => Value::Direction { reverse: block.reverse },
            "-webkit-box-direction" => Value::Direction { reverse: false },
            "-webkit-mask-composite" => Value::Composite,
            "-webkit-box-ordinal-group" => Value::Group,
            _ => Value::Plain,
        }
    }

    /// The standard's word for `word`, lowercase, where it's another.
    fn word(self, word: &str) -> Option<&'static str> {
        Some(match (self, word) {
            (Value::Display { clamped: true }, "-webkit-box") => "flow-root",
            (Value::Display { clamped: true }, "-webkit-inline-box") => "inline-block",
            (Value::Display { .. }, "-webkit-box" | "-webkit-flex") => "flex",
            (Value::Display { .. }, "-webkit-inline-box" | "-webkit-inline-flex") => "inline-flex",
            (Value::Names, _) => return standard_name(word),
            (Value::Align | Value::Pack, "start") => "flex-start",
            (Value::Align | Value::Pack, "end") => "flex-end",
            (Value::Pack, "justify") => "space-between",
            (Value::Direction { reverse: false }, "horizontal" | "inline-axis" | "normal") => "row",
            (Value::Direction { reverse: true }, "horizontal" | "inline-axis") => "row-reverse",
            (Value::Direction { reverse: false }, "vertical" | "block-axis") => "column",
            (Value::Direction { reverse: true }, "vertical" | "block-axis") => "column-reverse",
            (Value::Direction { .. }, "reverse") => "row-reverse",
            (Value::Composite, "source-over") => "add",
            (Value::Composite, "source-in") => "intersect",
            (Value::Composite, "source-out") => "subtract",
            (Value::Composite, "xor") => "exclude",
            _ => return None,
        })
    }
}

/// What the declarations of a block say together, for those of the old box, which was one with `line-clamp` or not
/// and had its direction in two properties.
#[derive(Clone, Copy, Default)]
struct Block {
    clamped: bool,
    oriented: bool,
    reverse: bool,
}

impl Block {
    /// Of the declarations at the start of `toks`, up to a brace.
    fn read(toks: &[Token<'_>]) -> Block {
        let mut block = Block::default();
        let mut starts = true;
        for (i, t) in toks.iter().enumerate() {
            match t.tok {
                Tok::LBrace | Tok::RBrace => break,
                Tok::Semicolon => starts = true,
                Tok::Whitespace => {}
                Tok::Ident(name) if starts => {
                    starts = false;
                    let Some(value) = value(&toks[i + 1..]) else { continue };
                    let is = |words: &[&str]| matches!(value, Tok::Ident(v) if words.contains(&lowercase(v).as_str()));
                    match lowercase(name).as_str() {
                        "line-clamp" | "-webkit-line-clamp" => {
                            block.clamped = !is(&["none", "initial", "inherit", "unset", "revert", "revert-layer"]);
                        }
                        "-webkit-box-orient" => block.oriented = true,
                        "-webkit-box-direction" => block.reverse = is(&["reverse"]),
                        _ => {}
                    }
                }
                _ => starts = false,
            }
        }
        block
    }
}

/// The first token of the value after a name, when `toks`, what's after the name, starts with a colon.
fn value<'a>(toks: &[Token<'a>]) -> Option<Tok<'a>> {
    let mut rest = toks.iter().map(|t| t.tok).filter(|t| *t != Tok::Whitespace);
    (rest.next() == Some(Tok::Colon)).then(|| rest.next()).flatten()
}

/// Where the declaration at the start of `toks` ends, or `None` when it's the selector of a rule.
fn end(toks: &[Token<'_>]) -> Option<usize> {
    let mut depth = 0i32;
    for (i, t) in toks.iter().enumerate() {
        match t.tok {
            Tok::LParen | Tok::Function(_) | Tok::LBracket => depth += 1,
            Tok::RParen | Tok::RBracket => depth -= 1,
            Tok::Semicolon if depth <= 0 => return Some(i),
            Tok::RBrace => return Some(i),
            Tok::LBrace => return None,
            _ => {}
        }
    }
    Some(toks.len())
}

/// `toks`, of a sheet or a `style` attribute on a page of the web's, with standard names for the old ones.
pub(super) fn standard(toks: Vec<Token<'_>>) -> Vec<Token<'_>> {
    let old = |t: &Token<'_>| match t.tok {
        Tok::Ident(n) | Tok::AtKeyword(n) => {
            let n = lowercase(n);
            n.starts_with("-webkit-") || IDLE.contains(&n.as_str())
        }
        _ => false,
    };
    if !toks.iter().any(old) {
        return toks;
    }
    let mut out = Vec::with_capacity(toks.len());
    // Where the block being read starts, and what it says together once something asked.
    let (mut from, mut block) = (0, None);
    let (mut starts, mut depth) = (true, 0u32);
    let mut reading = Value::Plain;
    let mut i = 0;
    while i < toks.len() {
        let mut t = toks[i];
        match t.tok {
            Tok::LBrace | Tok::RBrace => {
                (from, block, depth) = (i + 1, None, 0);
                (starts, reading) = (true, Value::Plain);
            }
            Tok::Semicolon => (starts, reading) = (true, Value::Plain),
            Tok::Whitespace => {}
            // A test of `@supports` is a declaration in parentheses.
            Tok::LParen => (starts, depth) = (true, depth + 1),
            Tok::Function(_) => (starts, depth) = (false, depth + 1),
            Tok::RParen => {
                (starts, depth) = (false, depth.saturating_sub(1));
                if depth == 0 && reading != Value::Names {
                    reading = Value::Plain;
                }
            }
            Tok::AtKeyword(n) => {
                starts = false;
                if lowercase(n) == "-webkit-keyframes" {
                    t.tok = Tok::AtKeyword("keyframes");
                }
            }
            Tok::Ident(n) if starts => {
                starts = false;
                let name = lowercase(n);
                if let Some(first) = value(&toks[i + 1..]) {
                    let together = match depth {
                        0 if name.starts_with("-webkit-box-") || name == "display" => {
                            *block.get_or_insert_with(|| Block::read(&toks[from..]))
                        }
                        _ => Block::default(),
                    };
                    // Which way the box's contents go is said once, where its axis is.
                    let said = match name.as_str() {
                        "-webkit-box-orient" => together.clamped,
                        "-webkit-box-direction" => {
                            together.clamped
                                || together.oriented
                                || matches!(first, Tok::Ident(v) if lowercase(v) == "normal")
                        }
                        n => IDLE.contains(&n),
                    };
                    // One in parentheses is asked for: the answer is that Ruin hasn't got it.
                    if said
                        && depth == 0
                        && let Some(n) = end(&toks[i..])
                    {
                        i += n;
                        continue;
                    }
                    reading = Value::of(&name, together);
                    if let Some(name) = standard_name(&name) {
                        t.tok = Tok::Ident(name);
                    }
                }
            }
            Tok::Ident(n) if reading != Value::Plain => {
                if let Some(word) = reading.word(&lowercase(n)) {
                    t.tok = Tok::Ident(word);
                }
            }
            Tok::Number(n) if reading == Value::Group => {
                t.tok = Tok::Number(n - 1.0);
                t.integer = t.integer.map(|n| n.saturating_sub(1));
            }
            _ => starts = false,
        }
        out.push(t);
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use crate::dom::{Atoms, Diagnostic, SourceId};
    use crate::style::sheet::{InlineScratch, Origin, Place, StyleSheet, parse_inline_into, parse_sheet_at};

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
            ("-webkit-line-clamp: 2", "line-clamp: 2"),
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
    fn the_old_box_is_a_flex_box_and_a_block_where_its_lines_are_clamped() {
        for (old, new) in [
            ("display: -webkit-box; display: flex", "display: flex; display: flex"),
            (
                "display: -webkit-inline-flex; display: -webkit-inline-box",
                "display: inline-flex; display: inline-flex",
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
                "flex-direction: column; flex-direction: column",
            ),
            (
                "-webkit-box-direction: reverse; -webkit-box-orient: vertical",
                "flex-direction: column-reverse",
            ),
            ("-webkit-box-direction: reverse", "flex-direction: row-reverse"),
            (
                "display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 3; overflow: hidden",
                "display: flow-root; line-clamp: 3; overflow: hidden",
            ),
            (
                "display: -webkit-box; -webkit-line-clamp: none",
                "display: flex; line-clamp: none",
            ),
        ] {
            block(old, new);
        }
        // Each block is by itself.
        same(
            "a { -webkit-line-clamp: 2 } b { display: -webkit-box }",
            "a { line-clamp: 2 } b { display: flex }",
        );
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
            "display: -webkit-box",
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
}
