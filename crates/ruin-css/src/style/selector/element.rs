//! Pseudo-elements: which there are, how they're written, and what each can style.

use super::{PseudoElement, SelectorError, err, logical, part};
use crate::dom::{Atom, Atoms};
use crate::style::token::{Tok, Token, lowercase, name_eq, name_value};

/// The names of the pseudo-elements without arguments, and whether one colon does (as before there were two).
const NAMES: [(&str, PseudoElement, bool); 12] = [
    ("before", PseudoElement::Before, true),
    ("after", PseudoElement::After, true),
    ("marker", PseudoElement::Marker, false),
    ("first-letter", PseudoElement::FirstLetter, true),
    ("first-line", PseudoElement::FirstLine, true),
    ("backdrop", PseudoElement::Backdrop, false),
    ("scroll-marker-group", PseudoElement::ScrollMarkerGroup, false),
    ("scroll-marker", PseudoElement::ScrollMarker, false),
    ("selection", PseudoElement::Selection, false),
    ("target-text", PseudoElement::TargetText, false),
    ("spelling-error", PseudoElement::SpellingError, false),
    ("grammar-error", PseudoElement::GrammarError, false),
];

/// The properties a highlight's rules (`::selection` and its like) take, besides custom properties: those that
/// draw text differently without moving it.
const HIGHLIGHT: &[&str] = &[
    "color",
    "background",
    "background-color",
    "text-decoration",
    "text-decoration-line",
    "text-decoration-color",
    "text-decoration-style",
    "text-decoration-thickness",
    "text-decoration-skip-ink",
    "text-underline-offset",
    "text-underline-position",
    "text-shadow",
    "-webkit-text-fill-color",
];

/// The properties `::first-letter` takes, or those they're the longhands of: what a letter in its line has, and what
/// a box around it does.
const FIRST_LETTER: &[&str] = &[
    "background",
    "border",
    "box-shadow",
    "color",
    "float",
    "font",
    "letter-spacing",
    "line-height",
    "margin",
    "opacity",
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

/// The properties `::first-line` takes, or those they're the longhands of: what text in a line has.
const FIRST_LINE: &[&str] = &[
    "background",
    "color",
    "font",
    "letter-spacing",
    "line-height",
    "text-decoration",
    "text-emphasis",
    "text-shadow",
    "text-transform",
    "text-underline",
    "word-spacing",
    "-webkit-text-fill-color",
    "-webkit-text-stroke",
];

/// Whether `property` is one of `names`, or a longhand of one.
fn among(property: &str, names: &[&str]) -> bool {
    names.iter().any(|n| {
        property
            .strip_prefix(n)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('-'))
    })
}

/// The pseudo-element at the colon `toks[i]`, and the token after it; `None` for a pseudo-class.
pub(super) fn parse(
    toks: &[Token<'_>],
    i: usize,
    atoms: &mut Atoms,
) -> Result<Option<(PseudoElement, usize)>, SelectorError> {
    let double = toks.get(i + 1).map(|t| t.tok) == Some(Tok::Colon);
    let at = i + 1 + double as usize;
    let name = match toks.get(at).map(|t| t.tok) {
        Some(Tok::Ident(n)) => {
            if let Some(&(_, e, _)) = NAMES
                .iter()
                .find(|&&(name, _, one)| (double || one) && name_eq(n, name))
            {
                return Ok(Some((e, at + 1)));
            }
            n
        }
        Some(Tok::Function(n)) if double && name_eq(n, "highlight") => {
            let close = logical::close(toks, at)?;
            let mut args = toks[at + 1..close].iter().filter(|t| t.tok != Tok::Whitespace);
            return match (args.next().map(|t| t.tok), args.next()) {
                (Some(Tok::Ident(w)), None) => Ok(Some((
                    PseudoElement::Highlight(atoms.intern(&name_value(w))),
                    close + 1,
                ))),
                _ => Err(err(
                    toks[i].span,
                    "`::highlight()` takes one name",
                    Some("`::highlight(found)` styles the text the app highlights as `found`"),
                )),
            };
        }
        Some(Tok::Function(n)) if double && name_eq(n, "scroll-button") => return part::button(toks, at).map(Some),
        Some(Tok::Function(n)) => n,
        _ => "",
    };
    if !double {
        return Ok(None);
    }
    let name = if name.is_empty() {
        "that pseudo-element".to_owned()
    } else {
        format!("`::{}`", lowercase(name))
    };
    Err(err(
        toks[i].span,
        format!("{name} isn't a pseudo-element Ruin supports"),
        Some(&format!(
            "Ruin supports {}; use a real element for anything else",
            super::PSEUDO_ELEMENTS.join(", ")
        )),
    ))
}

impl PseudoElement {
    /// Its number, one for all of `::highlight()`: names are told apart by the rule index.
    pub(crate) const fn code(self) -> u32 {
        match self {
            PseudoElement::None => 0,
            PseudoElement::Before => 1,
            PseudoElement::After => 2,
            PseudoElement::Marker => 3,
            PseudoElement::BeforeMarker => 4,
            PseudoElement::AfterMarker => 5,
            PseudoElement::FirstLetter => 6,
            PseudoElement::FirstLine => 7,
            PseudoElement::Backdrop => 8,
            PseudoElement::ScrollMarkerGroup => 9,
            PseudoElement::ScrollMarker => 10,
            PseudoElement::ScrollButtonUp => 11,
            PseudoElement::ScrollButtonRight => 12,
            PseudoElement::ScrollButtonDown => 13,
            PseudoElement::ScrollButtonLeft => 14,
            PseudoElement::ScrollButtonBlockStart => 15,
            PseudoElement::ScrollButtonInlineStart => 16,
            PseudoElement::ScrollButtonInlineEnd => 17,
            PseudoElement::ScrollButtonBlockEnd => 18,
            PseudoElement::ScrollButtons => 19,
            PseudoElement::Selection => 20,
            PseudoElement::TargetText => 21,
            PseudoElement::SpellingError => 22,
            PseudoElement::GrammarError => 23,
            PseudoElement::Highlight(_) => HIGHLIGHTS,
        }
    }

    /// The pseudo-element a matched rule's kind stands for, `names` the names given to `::highlight()`.
    pub(crate) fn of_code(code: u32, names: &[Atom]) -> PseudoElement {
        if let Some(&name) = code.checked_sub(HIGHLIGHTS).and_then(|i| names.get(i as usize)) {
            return PseudoElement::Highlight(name);
        }
        match code {
            4 => PseudoElement::BeforeMarker,
            5 => PseudoElement::AfterMarker,
            11 => PseudoElement::ScrollButtonUp,
            12 => PseudoElement::ScrollButtonRight,
            13 => PseudoElement::ScrollButtonDown,
            14 => PseudoElement::ScrollButtonLeft,
            15..=18 => PseudoElement::SCROLL_BUTTONS[code as usize - 15],
            _ => NAMES
                .iter()
                .map(|&(_, e, _)| e)
                .find(|e| e.code() == code)
                .unwrap_or_default(),
        }
    }

    /// Whether it styles text where it is, without a box: `::selection` and the like.
    pub fn is_highlight(self) -> bool {
        self.code() >= PseudoElement::Selection.code()
    }

    /// Whether rules for it take `property`; and if not, what they take.
    pub(crate) fn takes(self, property: &str) -> Result<(), &'static str> {
        if property.starts_with("--") {
            return Ok(());
        }
        if self.is_highlight() && !HIGHLIGHT.contains(&property) {
            return Err("it takes color, background-color, text-decoration and its longhands, and text-shadow");
        }
        if self == PseudoElement::FirstLetter && !among(property, FIRST_LETTER) {
            return Err(
                "it takes color, opacity, float, and the font, text, background, margin, padding and border properties",
            );
        }
        if self == PseudoElement::FirstLine && !among(property, FIRST_LINE) {
            return Err(
                "it takes color, and the font, text and background properties, letter-spacing, word-spacing and line-height",
            );
        }
        Ok(())
    }

    /// How it's written, for a diagnostic.
    pub(crate) fn written(self) -> String {
        match self {
            PseudoElement::None => String::new(),
            PseudoElement::BeforeMarker => "::before::marker".into(),
            PseudoElement::AfterMarker => "::after::marker".into(),
            PseudoElement::Highlight(_) => "::highlight()".into(),
            e if e.has_state() && !NAMES.iter().any(|n| n.1 == e) => "::scroll-button()".into(),
            e => NAMES
                .iter()
                .find(|n| n.1 == e)
                .map_or(String::new(), |n| format!("::{}", n.0)),
        }
    }
}

/// The code of the first name given to `::highlight()`; the others' come after it.
pub(crate) const HIGHLIGHTS: u32 = 24;
