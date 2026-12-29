//! Rules for `::placeholder`, `::first-letter`, `::first-line`, `::selection` and the other highlights, and the parts of
//! scroll bars on a page of the web's, which only some properties apply to: a rule for one keeps those of its declarations, the others reported, apart from the rule for
//! the elements its other selectors style.

use super::{Declaration, Moment, Rule};
use crate::dom::{Diagnostic, SourceId};
use crate::style::props::{self, Decl};
use crate::style::selector::{PseudoElement, Selector};
use crate::style::token::lowercase;
use crate::style::values::BgImage;

/// The pseudo-elements only some properties apply to.
const LIMITED: [PseudoElement; 9] = [
    PseudoElement::Placeholder,
    PseudoElement::Selection,
    PseudoElement::TargetText,
    PseudoElement::SpellingError,
    PseudoElement::GrammarError,
    PseudoElement::Highlight,
    PseudoElement::FirstLetter,
    PseudoElement::FirstLine,
    PseudoElement::Scrollbar,
];

/// What `::first-letter` takes besides `color`, `float` and `opacity`, or those they're the longhands of: what a
/// letter in its line has, and what a box around it does.
const FIRST_LETTER: [&str; 17] = [
    "background",
    "border",
    "box-shadow",
    "font",
    "letter-spacing",
    "line-height",
    "margin",
    "padding",
    "text-decoration",
    "text-emphasis",
    "text-shadow",
    "text-transform",
    "text-underline",
    "vertical-align",
    "word-spacing",
    "-webkit-text-fill-color",
    "-webkit-text-stroke",
];

/// What `::first-line` takes besides `color`, or those they're the longhands of: what a line's text has, and the
/// background behind it.
const FIRST_LINE: [&str; 13] = [
    "background",
    "font",
    "letter-spacing",
    "line-height",
    "text-decoration",
    "text-emphasis",
    "text-shadow",
    "text-transform",
    "text-underline",
    "vertical-align",
    "word-spacing",
    "-webkit-text-fill-color",
    "-webkit-text-stroke",
];

/// What the parts of a scroll bar take, or those they're the longhands of: `border` but for its image, and `background`
/// but for a picture.
const SCROLLBAR: [&str; 16] = [
    "appearance",
    "background",
    "border",
    "box-shadow",
    "color",
    "color-scheme",
    "display",
    "font",
    "height",
    "line-height",
    "margin",
    "max",
    "min",
    "padding",
    "width",
    "-webkit-appearance",
];

/// What `::selection`, `::highlight()` and the other highlights take: what draws text another way and moves none of it.
const HIGHLIGHT: [&str; 11] = [
    "color",
    "background-color",
    // One with a `var()` is read for its color once that's known.
    "background",
    "text-decoration-line",
    "text-decoration-color",
    "text-decoration-style",
    "text-decoration-thickness",
    "text-decoration-skip-ink",
    "text-decoration",
    "text-shadow",
    "-webkit-text-fill-color",
];

/// Appends `rule` to `rules`: as it is, or as a rule for each kind of what its selectors style where declarations of
/// its don't apply to one. `text` is the sheet's, from byte `base` of `source`.
pub(super) fn push(
    rules: &mut Vec<Rule>,
    mut rule: Rule,
    text: &str,
    source: SourceId,
    base: u32,
    diags: &mut Vec<Diagnostic>,
) {
    if rule.moment != Moment::Always {
        // Only an element's own transitions start from, or go to, what it's given here.
        let element = |s: &Selector| {
            matches!(
                s.element,
                PseudoElement::None | PseudoElement::Placeholder | PseudoElement::ControlPart
            )
        };
        if !rule.selectors.iter().all(element) {
            diags.push(match rule.moment {
                Moment::Exit => Diagnostic::warning(
                    "pseudo-element-in-exit-style",
                    source,
                    rule.span,
                    "`@-ruin-exit-style` doesn't say how a pseudo-element leaves; its rule is ignored",
                )
                .with_help("use a real element: a pseudo-element leaves with the element it's in"),
                _ => Diagnostic::warning(
                    "pseudo-element-in-starting-style",
                    source,
                    rule.span,
                    "`@starting-style` doesn't start a pseudo-element's transitions yet; its rule is ignored",
                )
                .with_help("use a real element, or an animation with a `from` keyframe"),
            });
            rule.selectors.retain(element);
            if rule.selectors.is_empty() {
                return;
            }
        }
    }
    let limited = |s: &Selector| LIMITED.contains(&s.element);
    if !rule.selectors.iter().any(limited) {
        rules.push(rule);
        return;
    }
    let (special, own): (Vec<_>, Vec<_>) = std::mem::take(&mut rule.selectors).into_iter().partition(limited);
    if !own.is_empty() {
        rules.push(Rule {
            selectors: own,
            ..rule.clone()
        });
    }
    for element in LIMITED {
        let selectors: Vec<_> = special.iter().filter(|s| s.element == element).cloned().collect();
        if selectors.is_empty() {
            continue;
        }
        let kept: Vec<Declaration> = rule
            .declarations
            .iter()
            .filter(|d| applies(element, &d.decl))
            .cloned()
            .collect();
        // Each declaration left out is reported once, however many longhands it sets, and not at all when what it
        // sets that applies is all it says (`background: red`).
        let mut reported = None;
        for d in rule.declarations.iter() {
            if applies(element, &d.decl) || reported == Some(d.span) {
                continue;
            }
            let whole = kept.iter().any(|k| k.span == d.span) && !matches!(&d.decl, Decl::BackgroundImage(Some(_)));
            if whole {
                continue;
            }
            reported = Some(d.span);
            let written = &text[(d.span.start - base) as usize..(d.span.end - base) as usize];
            let property = written.split(':').next().unwrap_or(written).trim();
            let (name, help) = match element {
                PseudoElement::Placeholder => (
                    "::placeholder",
                    "it takes the font, text, color, background and opacity properties, transitions and animations; the field's own rule sets the rest",
                ),
                PseudoElement::FirstLetter => (
                    "::first-letter",
                    "it takes color, opacity, float, and the font, text, background, margin, padding and border properties",
                ),
                PseudoElement::FirstLine => (
                    "::first-line",
                    "it takes color, and the font, text and background properties, letter-spacing, word-spacing, line-height and vertical-align",
                ),
                PseudoElement::Scrollbar => (
                    "::-webkit-scrollbar",
                    "it and its parts take sizes, margins, padding, borders, colors, gradients, shadows and `display`",
                ),
                highlight => (
                    match highlight {
                        PseudoElement::TargetText => "::target-text",
                        PseudoElement::SpellingError => "::spelling-error",
                        PseudoElement::GrammarError => "::grammar-error",
                        PseudoElement::Highlight => "::highlight()",
                        _ => "::selection",
                    },
                    "it takes `color`, `background-color`, `text-decoration`, `text-underline-offset`, `text-underline-position` and `text-shadow`",
                ),
            };
            diags.push(
                Diagnostic::warning(
                    "not-in-pseudo-element",
                    source,
                    d.span,
                    format!("`{property}` doesn't apply to `{name}`; it's ignored"),
                )
                .with_help(help),
            );
        }
        rules.push(Rule {
            selectors,
            declarations: kept.into(),
            ..rule.clone()
        });
    }
}

/// Whether a declaration applies to `element`, one of [`LIMITED`].
fn applies(element: PseudoElement, decl: &Decl) -> bool {
    if matches!(decl, Decl::Custom(..) | Decl::CustomWide(..)) {
        return true;
    }
    let name = decl.longhand_name();
    if element.is_highlight() {
        return HIGHLIGHT.contains(&name) || name.starts_with("text-underline-");
    }
    let of = |p: &str| {
        name.strip_prefix(p)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('-'))
    };
    if element == PseudoElement::Scrollbar {
        // Lengths may be of its font, which draws nothing itself.
        let picture = |i: &BgImage| !matches!(i, BgImage::Gradient(_));
        return SCROLLBAR.into_iter().any(of)
            && !matches!(name, "border-collapse" | "border-spacing")
            && !name.starts_with("border-image")
            && !matches!(decl, Decl::BackgroundImage(Some(layers)) if layers.iter().any(picture));
    }
    if element == PseudoElement::FirstLine {
        return name == "color" || FIRST_LINE.into_iter().any(of);
    }
    if element == PseudoElement::FirstLetter {
        return matches!(name, "color" | "float" | "opacity")
            || FIRST_LETTER.into_iter().any(of) && !matches!(name, "border-collapse" | "border-spacing");
    }
    match props::lookup(&lowercase(name)).map(|p| p.group) {
        Ok("text") => !matches!(
            name,
            "content"
                | "counter-reset"
                | "counter-increment"
                | "counter-set"
                | "text-overflow"
                | "line-clamp"
                | "max-lines"
                | "block-ellipsis"
                | "continue"
                | "writing-mode"
                | "text-orientation"
                | "direction"
        ),
        Ok("motion") => true,
        Ok("paint") => name == "opacity" || name.starts_with("background"),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use crate::dom::{Atoms, SourceId};
    use crate::style::selector::PseudoElement;
    use crate::style::sheet::{Origin, parse_sheet};

    #[test]
    fn rules_keep_what_applies() {
        let css = "input, input::placeholder { color: red; padding: 1px 2px; font: 12px serif }
            p::selection { background: var(--b); color: blue; font-size: 2em; --x: 1 }
            a::selection { background: red } b::selection { background: url(x.png) red }";
        let mut diags = Vec::new();
        let sheet = parse_sheet(css, SourceId(0), 7, Origin::Author, &mut Atoms::default(), &mut diags);
        let said: Vec<_> = diags.iter().map(|d| (d.code, &*d.message)).collect();
        assert_eq!(
            said,
            [
                (
                    "not-in-pseudo-element",
                    "`padding` doesn't apply to `::placeholder`; it's ignored"
                ),
                (
                    "not-in-pseudo-element",
                    "`font-size` doesn't apply to `::selection`; it's ignored"
                ),
                (
                    "not-in-pseudo-element",
                    "`background` doesn't apply to `::selection`; it's ignored"
                ),
            ]
        );
        let rules: Vec<_> = sheet
            .rules
            .iter()
            .map(|r| (r.selectors[0].element, r.selectors.len(), r.declarations.len()))
            .collect();
        let all = sheet.rules[0].declarations.len();
        assert_eq!(
            rules,
            [
                (PseudoElement::None, 1, all),
                (PseudoElement::Placeholder, 1, all - 4),
                (PseudoElement::Selection, 1, 3),
                (PseudoElement::Selection, 1, 1),
                (PseudoElement::Selection, 1, 1),
            ]
        );
    }

    #[test]
    fn a_highlight_takes_what_moves_no_text() {
        let css = "p::highlight(a), p::spelling-error { color: red; text-decoration: wavy underline; padding: 0;
            text-underline-offset: 2px; text-shadow: 0 0 2px blue }";
        let mut diags = Vec::new();
        let sheet = parse_sheet(css, SourceId(0), 7, Origin::Author, &mut Atoms::default(), &mut diags);
        let said: Vec<_> = diags.iter().map(|d| &*d.message).collect();
        assert_eq!(
            said,
            [
                "`padding` doesn't apply to `::spelling-error`; it's ignored",
                "`padding` doesn't apply to `::highlight()`; it's ignored",
            ]
        );
        let kinds: Vec<_> = sheet.rules.iter().map(|r| r.selectors[0].element).collect();
        assert_eq!(kinds, [PseudoElement::SpellingError, PseudoElement::Highlight]);
        let kept = sheet.rules[0].declarations.len();
        assert_eq!(kept, sheet.rules[1].declarations.len());
        // `color`, the longhands of `text-decoration`, the offset and the shadow.
        assert!(kept >= 6, "{kept}");
    }

    #[test]
    fn a_first_line_takes_what_text_has() {
        let css = "p::first-line { color: red; font-size: 2em; text-transform: uppercase; margin: 0; float: left }";
        let mut diags = Vec::new();
        let sheet = parse_sheet(css, SourceId(0), 7, Origin::Author, &mut Atoms::default(), &mut diags);
        let said: Vec<_> = diags.iter().map(|d| &*d.message).collect();
        assert_eq!(
            said,
            [
                "`margin` doesn't apply to `::first-line`; it's ignored",
                "`float` doesn't apply to `::first-line`; it's ignored",
            ]
        );
        let [rule] = &sheet.rules[..] else { panic!("one rule") };
        assert_eq!(
            (rule.selectors[0].element, rule.declarations.len()),
            (PseudoElement::FirstLine, 3)
        );
    }
}
