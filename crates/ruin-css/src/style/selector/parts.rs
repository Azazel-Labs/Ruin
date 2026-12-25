//! The pseudo-elements that are a control's own boxes: `::placeholder`, `::checkmark` and the like. Ruin makes those
//! boxes elements (`ruin-placeholder`, `ruin-check`), so each of these is read as a selector of the box in the control
//! it's written on, `input::placeholder` as `input > ruin-text > ruin-placeholder`, with a pseudo-element's
//! specificity. What matches, restyles and animates them is then what does for any element.

use super::*;

/// A part: its name, and the boxes from the control to it, outermost first.
struct Part {
    name: &'static str,
    /// What its parentheses take, if it's a function.
    argument: Option<&'static str>,
    boxes: &'static [&'static str],
}

const PARTS: &[Part] = &[
    Part {
        name: "placeholder",
        argument: None,
        boxes: &["ruin-text", "ruin-placeholder"],
    },
    Part {
        name: "checkmark",
        argument: None,
        boxes: &["ruin-check"],
    },
    Part {
        name: "picker",
        argument: Some("select"),
        boxes: &["ruin-picker"],
    },
    Part {
        name: "picker-icon",
        argument: None,
        boxes: &["ruin-arrow"],
    },
    Part {
        name: "file-selector-button",
        argument: None,
        boxes: &["ruin-file-button"],
    },
    Part {
        name: "slider-track",
        argument: None,
        boxes: &["ruin-track"],
    },
    Part {
        name: "slider-fill",
        argument: None,
        boxes: &["ruin-track", "ruin-fill"],
    },
    Part {
        name: "slider-thumb",
        argument: None,
        boxes: &["ruin-track", "ruin-thumb"],
    },
    Part {
        name: "color-swatch",
        argument: None,
        boxes: &["ruin-swatch"],
    },
];

/// The pseudo-elements Ruin supports, for its spec and its help.
pub const PSEUDO_ELEMENTS: &[&str] = &[
    "::before",
    "::after",
    "::marker",
    "::backdrop",
    "::first-letter",
    "::first-line",
    "::scroll-button()",
    "::scroll-marker",
    "::scroll-marker-group",
    "::selection",
    "::highlight()",
    "::target-text",
    "::spelling-error",
    "::grammar-error",
    "::placeholder",
    "::checkmark",
    "::picker(select)",
    "::picker-icon",
    "::file-selector-button",
    "::slider-track",
    "::slider-fill",
    "::slider-thumb",
    "::color-swatch",
    "::view-transition",
    "::view-transition-group()",
    "::view-transition-image-pair()",
    "::view-transition-old()",
    "::view-transition-new()",
];

/// Reads the part named at `toks[at]`, after its two colons: the boxes to it, and where what follows it starts.
/// `None` when that names no part.
pub(super) fn read(toks: &[Token<'_>], at: usize) -> Result<Option<(&'static [&'static str], usize)>, SelectorError> {
    let Some(t) = toks.get(at) else { return Ok(None) };
    let named = |n: &str, function: bool| {
        PARTS
            .iter()
            .find(|p| p.argument.is_some() == function && crate::style::token::name_eq(n, p.name))
    };
    match t.tok {
        Tok::Ident(n) => Ok(named(n, false).map(|p| (p.boxes, at + 1))),
        Tok::Function(n) => {
            let Some(p) = named(n, true) else { return Ok(None) };
            let close = logical::close(toks, at)?;
            let argument = p.argument.expect("a function's");
            let mut args = toks[at + 1..close].iter().filter(|t| t.tok != Tok::Whitespace);
            match (args.next().map(|t| t.tok), args.next()) {
                (Some(Tok::Ident(a)), None) if crate::style::token::name_eq(a, argument) => {
                    Ok(Some((p.boxes, close + 1)))
                }
                _ => Err(err(
                    t.span,
                    format!("`::{}()` takes `{argument}`", p.name),
                    Some(&format!("write `{argument}::{}({argument})`", p.name)),
                )),
            }
        }
        _ => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dom::{SourceId, parse};
    use crate::style::token::tokenize;

    fn one(s: &str, atoms: &mut Atoms) -> Result<Selector, SelectorError> {
        parse_list(&tokenize(s), atoms).map(|mut l| l.remove(0))
    }

    #[test]
    fn parts_are_the_boxes_in_their_control() {
        let mut a = Atoms::default();
        let html = "<input class=x><div><ruin-text><ruin-placeholder></ruin-placeholder></ruin-text></div>";
        let m = parse(SourceId(0), html, &mut a);
        let ma = MatchAtoms::new(&mut a);
        let tag = a.get("ruin-placeholder").unwrap();
        let t = &m.tree;
        let part = t
            .descendants(t.root())
            .find(|&n| t.element(n).is_some_and(|e| e.tag == tag))
            .unwrap();
        for (s, hit) in [
            ("div::placeholder", true),
            ("::placeholder", true),
            ("input + ::PLACEHOLDER", true),
            ("input + div::placeholder", true),
            ("input::placeholder", false),
            ("ruin-text::placeholder", false),
            ("div::placeholder:hover", false),
            ("div::placeholder:not(:hover)", true),
        ] {
            assert_eq!(matches(&one(s, &mut a).unwrap(), t, part, &ma), hit, "{s}");
        }
    }

    /// Each counts as a type, like any pseudo-element, whatever boxes it's in.
    #[test]
    fn a_part_counts_as_one_type() {
        let mut a = Atoms::default();
        for (s, specificity) in [
            ("::placeholder", 1),
            ("input::placeholder", 2),
            ("select::picker(select)", 2),
            (".a::picker-icon", (1 << 10) | 1),
            ("input::file-selector-button:hover", (1 << 10) | 2),
        ] {
            assert_eq!(one(s, &mut a).unwrap().specificity, specificity, "{s}");
        }
    }

    #[test]
    fn a_part_ends_its_selector() {
        let mut a = Atoms::default();
        for s in [
            "input::placeholder b",
            "input::placeholder > b",
            "input::placeholder.x",
            "input::placeholder::before",
            ":not(input::placeholder)",
            ":has(::placeholder)",
            "select::picker()",
            "select::picker(input)",
            "select::picker",
            ":placeholder",
        ] {
            assert!(one(s, &mut a).is_err(), "{s}");
        }
    }
}
