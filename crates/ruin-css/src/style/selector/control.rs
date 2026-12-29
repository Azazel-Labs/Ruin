//! The parts of form controls, by the names CSS Form Control Styling has for them: `::checkmark`, `::picker-icon` and
//! `::picker(select)`, which browsers ship, and `::-ruin-slider-track`, `-fill` and `-thumb`, which are only proposed and
//! so have Ruin's prefix. Each is an element in the control, and a selector for one is a selector for that element:
//! `input:checked::checkmark` is `input:checked:not([role="switch"]) > ruin-check`. It's as specific as it's written.
//! They're element-backed, as CSS Pseudo-Elements calls that: `::picker(select):hover` and `::picker-icon::before` work as
//! they would on the element.

use super::*;

/// A part of a form control that a pseudo-element names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    /// A checkbox's or radio button's mark. A switch has none: what moves in it is its thumb.
    Checkmark,
    /// A select's arrow.
    PickerIcon,
    /// A select's open list.
    Picker,
    SliderTrack,
    SliderFill,
    /// A slider's thumb, and a switch's.
    SliderThumb,
}

/// The parts' names as written after the two colons, `::picker()` aside.
const NAMES: &[(&str, Part)] = &[
    ("checkmark", Part::Checkmark),
    ("picker-icon", Part::PickerIcon),
    ("-ruin-slider-track", Part::SliderTrack),
    ("-ruin-slider-fill", Part::SliderFill),
    ("-ruin-slider-thumb", Part::SliderThumb),
];

/// The part named at the start of `toks`, which follow two colons, and how many tokens its name takes.
pub(super) fn named(toks: &[Token<'_>]) -> Option<(Part, usize)> {
    use crate::style::token::name_eq;
    match toks.first()?.tok {
        Tok::Ident(n) => (NAMES.iter())
            .find(|(name, _)| name_eq(n, name))
            .map(|&(_, part)| (part, 1)),
        Tok::Function(n) if name_eq(n, "picker") => {
            let close = toks.iter().position(|t| t.tok == Tok::RParen)?;
            match trim_ws(&toks[1..close]) {
                [t] if matches!(t.tok, Tok::Ident(n) if name_eq(n, "select")) => Some((Part::Picker, close + 1)),
                _ => None,
            }
        }
        _ => None,
    }
}

/// What to write for a pseudo-element Ruin doesn't have, when it has the part under another name.
pub(super) fn meant(name: &str) -> Option<&'static str> {
    Some(match name {
        "slider-track" | "-webkit-slider-runnable-track" | "-moz-range-track" => "::-ruin-slider-track",
        "slider-fill" | "-moz-range-progress" => "::-ruin-slider-fill",
        "slider-thumb" | "-webkit-slider-thumb" | "-moz-range-thumb" => "::-ruin-slider-thumb",
        "picker" => "::picker(select)",
        _ => return None,
    })
}

/// Whether `toks`, what's left of a selector that has named a part, may follow that: a state of the part or a
/// pseudo-element in it. Returns what to say of one that CSS allows there and never matches, as where a part is among
/// the control's children is the control's own affair.
pub(super) fn follows(toks: &[Token<'_>]) -> Result<Option<SelectorError>, SelectorError> {
    let (name, double) = match toks {
        [colon, name, ..] if colon.tok == Tok::Colon && name.tok != Tok::Colon => (name, false),
        [a, b, name, ..] if a.tok == Tok::Colon && b.tok == Tok::Colon => (name, true),
        _ => {
            return Err(err(
                toks[0].span,
                "only states and pseudo-elements may follow a part of a control",
                Some("put what's about the control before the part: `input.big:checked::checkmark`"),
            ));
        }
    };
    let (Tok::Ident(n) | Tok::Function(n)) = name.tok else {
        return Ok(None);
    };
    let n = lowercase(n);
    let n = n.as_str();
    if double {
        let none = matches!(n, "placeholder" | "backdrop") || named(&toks[2..]).is_some();
        return match none {
            true => Err(err(name.span, format!("a part of a control has no `::{n}`"), None)),
            false => Ok(None),
        };
    }
    let place = matches!(n, "has" | "scope" | "root" | "empty") || n.ends_with("-child") || n.ends_with("-of-type");
    Ok(place.then(|| err(name.span, format!("`:{n}` never matches a part of a control"), None)))
}

/// Has a selector go on from its `control`, which the combinator beside it relates to the last of `parts`, to its `part`:
/// pushes the control and what's between, and returns `own`, what's said of the part itself, as that element's compound, a
/// child of the last. A switch's thumb is another element than a slider's, so [`Part::SliderThumb`] has a second selector,
/// with `switch`.
pub(super) fn descend(
    parts: &mut Vec<(Compound, Combinator)>,
    (mut control, before): (Compound, Combinator),
    part: Part,
    own: Compound,
    switch: bool,
    atoms: &mut Atoms,
) -> Compound {
    let mut is_switch = || AttrSel {
        name: atoms.intern("role"),
        op: AttrOp::Equals("switch".into()),
        case: AttrCase::AsciiInsensitive,
    };
    let path: &[&str] = match part {
        Part::Checkmark => {
            let mut one = Compound::default();
            push(&mut one.attrs, is_switch());
            let not = Selector {
                parts: vec![(one, Combinator::Descendant)],
                specificity: 1 << 10,
                element: PseudoElement::None,
                part: Vec::new(),
            };
            push(&mut control.logical, Logical::Not(vec![not]));
            &["ruin-check"]
        }
        Part::PickerIcon => &["ruin-arrow"],
        Part::Picker => &["ruin-picker"],
        Part::SliderTrack => &["ruin-track"],
        Part::SliderFill => &["ruin-track", "ruin-fill"],
        Part::SliderThumb if switch => {
            push(&mut control.attrs, is_switch());
            &["ruin-check"]
        }
        Part::SliderThumb => &["ruin-track", "ruin-thumb"],
    };
    let mut tag = |name, of: Compound| Compound {
        tag: Some(atoms.intern(name)),
        ..of
    };
    parts.push((control, before));
    let (last, between) = path.split_last().expect("a part has a name");
    for name in between {
        parts.push((tag(name, Compound::default()), Combinator::Child));
    }
    tag(last, own)
}

#[cfg(test)]
mod tests;
