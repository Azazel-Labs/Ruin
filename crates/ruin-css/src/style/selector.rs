//! Selectors with descendant, child and sibling combinators. The rule index records which mutations
//! can affect descendants or following siblings. Structural edits invalidate affected sibling lists.

use std::cell::{Cell, RefCell};

use crate::dom::{Atom, Atoms, ElementState, NodeId, NodeKind, Span, Tree, USERS};

use crate::style::token::{Tok, Token, lowercase};

mod control;
mod sibling;
pub(crate) use sibling::matches_indexed;
mod attribute;
#[cfg(test)]
mod drag_tests;
#[cfg(test)]
mod sibling_tests;
use attribute::attribute;
pub use attribute::{AttrCase, AttrOp, AttrSel};
mod filtered;
pub use filtered::FilteredNth;
pub(crate) mod language;
pub use language::Language;
mod has;
pub use has::{Has, leading as has_leading};
mod logical;
pub use logical::Logical;
mod nth;
use nth::{an_plus_b, nth_matches};
mod part;
pub use part::PartTest;
mod forms;
pub use forms::{FormAtoms, validity};
pub(crate) use logical::SubjectKey;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Combinator {
    Descendant,
    Child,
    AdjacentSibling,
    GeneralSibling,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pseudo {
    Hover,
    Active,
    Focus,
    FocusVisible,
    FocusWithin,
    /// One of the states users have, for the users in the mask (a bit each): `:hover-by(n)` and the like.
    By(ElementState, u8),
    Disabled,
    Enabled,
    /// A checkbox or radio button that's checked, or a select's chosen option.
    Checked,
    /// A select whose options are open, or a dialog or popover that's shown.
    Open,
    /// A dialog over the page that keeps the user in it (`:modal`), and a popover that's shown (`:popover-open`).
    Modal,
    PopoverOpen,
    PlaceholderShown,
    /// Being dragged.
    Dragging,
    /// A drop target that takes the drag going on: `:drop`, or `:drop(valid)`.
    Drop,
    /// The drop target the drag going on would land on now: `:drop(active)`.
    DropActive,
    /// A user's focus is on the element and their last move found nowhere to go: `:nav-blocked` with the
    /// four `NAV_BLOCKED_*` states, `:nav-blocked(left)` and the rest with one.
    NavBlocked(ElementState),
    FirstChild,
    LastChild,
    OnlyChild,
    /// `:nth-child(an+b)` and its kin: the element is at a position `a*n + b` for some `n` of 0 or more, counting
    /// its element siblings from 1, from the last when `last`, and only those of its own type when `of_type`.
    /// `:first-of-type` and `:last-of-type` are `0n+1` of their type.
    Nth {
        a: i32,
        b: i32,
        last: bool,
        of_type: bool,
    },
    OnlyOfType,
    Root,
    /// The element a `:has()` is tested from: the stand-in that ends each of its relative selectors. Never
    /// parsed from a sheet; `:scope` there is [`Pseudo::ScopeRoot`].
    Scope,
    /// The root of the `@scope` a selector is in, or outside one, of the page (`:scope`).
    ScopeRoot,
    /// No children but empty text (`:empty`).
    Empty,
    /// A link: an `a` or `area` with an `href` (`:any-link`, and `:link`, as Ruin keeps no history).
    AnyLink,
    /// A link visited before: never, as Ruin keeps no history (`:visited`).
    Visited,
    /// Not a custom element, which nothing defines in Ruin (`:defined`).
    Defined,
    /// `:required` and `:optional`: an input, select or textarea with or without `required`.
    Required,
    Optional,
    /// `:read-write`: a text field or text area that isn't `readonly` or disabled; `:read-only` is the rest.
    ReadWrite,
    ReadOnly,
    /// A checkbox or radio button `checked` in markup, an option `selected` there, or a form's first submit
    /// button (`:default`).
    Default,
    /// A checkbox made indeterminate, or a radio button none of whose group is checked (`:indeterminate`).
    Indeterminate,
    /// A form control that meets its constraints, or a form whose controls all do (`:valid`), or not
    /// (`:invalid`); and the same once a user changed the control (`:user-valid`, `:user-invalid`).
    Valid,
    Invalid,
    UserValid,
    UserInvalid,
    /// A number field with a `min` or `max`, or a slider, whose value is in its range (`:in-range`) or not
    /// (`:out-of-range`).
    InRange,
    OutOfRange,
    /// The document's target element (`:target`).
    Target,
    /// Which link of a `scroll-target-group` is to what's scrolled to (`:target-current`), and those before and
    /// after it (`:target-before`, `:target-after`): one of the three `TARGET_*` states of place.
    TargetPlace(ElementState),
    /// An element with this custom state on, which the app sets (`:state(open)`): see
    /// `ruin::Document::set_custom_state`.
    State(Atom),
}

const PSEUDOS: &[(&str, Pseudo)] = &[
    ("hover", Pseudo::Hover),
    ("active", Pseudo::Active),
    ("focus", Pseudo::Focus),
    ("focus-visible", Pseudo::FocusVisible),
    ("focus-within", Pseudo::FocusWithin),
    ("disabled", Pseudo::Disabled),
    ("enabled", Pseudo::Enabled),
    ("checked", Pseudo::Checked),
    ("open", Pseudo::Open),
    ("modal", Pseudo::Modal),
    ("popover-open", Pseudo::PopoverOpen),
    ("placeholder-shown", Pseudo::PlaceholderShown),
    ("-ruin-drag", Pseudo::Dragging),
    ("-ruin-drop", Pseudo::Drop),
    // What the two above were called before they followed the proposals for CSS.
    ("dragging", Pseudo::Dragging),
    ("drop", Pseudo::Drop),
    ("nav-blocked", Pseudo::NavBlocked(ElementState::NAV_BLOCKED)),
    ("first-child", Pseudo::FirstChild),
    ("last-child", Pseudo::LastChild),
    ("only-child", Pseudo::OnlyChild),
    (
        "first-of-type",
        Pseudo::Nth {
            a: 0,
            b: 1,
            last: false,
            of_type: true,
        },
    ),
    (
        "last-of-type",
        Pseudo::Nth {
            a: 0,
            b: 1,
            last: true,
            of_type: true,
        },
    ),
    ("only-of-type", Pseudo::OnlyOfType),
    ("root", Pseudo::Root),
    ("scope", Pseudo::ScopeRoot),
    ("empty", Pseudo::Empty),
    ("any-link", Pseudo::AnyLink),
    ("link", Pseudo::AnyLink),
    ("visited", Pseudo::Visited),
    ("defined", Pseudo::Defined),
    ("required", Pseudo::Required),
    ("optional", Pseudo::Optional),
    ("read-write", Pseudo::ReadWrite),
    ("read-only", Pseudo::ReadOnly),
    ("default", Pseudo::Default),
    ("indeterminate", Pseudo::Indeterminate),
    ("valid", Pseudo::Valid),
    ("invalid", Pseudo::Invalid),
    ("user-valid", Pseudo::UserValid),
    ("user-invalid", Pseudo::UserInvalid),
    ("in-range", Pseudo::InRange),
    ("out-of-range", Pseudo::OutOfRange),
    ("target", Pseudo::Target),
    ("target-current", Pseudo::TargetPlace(ElementState::TARGET_CURRENT)),
    ("target-before", Pseudo::TargetPlace(ElementState::TARGET_BEFORE)),
    ("target-after", Pseudo::TargetPlace(ElementState::TARGET_AFTER)),
];

/// The structural pseudo-classes that take an `an+b`, with whether they count from the last and only the
/// element's own type.
const PSEUDOS_NTH: &[(&str, bool, bool)] = &[
    ("nth-child", false, false),
    ("nth-last-child", true, false),
    ("nth-of-type", false, true),
    ("nth-last-of-type", true, true),
];

/// The pseudo-classes that take a user, `:hover-by(n)` for user `n` from 1: what the plain one is for one user.
const PSEUDOS_BY: &[(&str, ElementState)] = &[
    ("hover-by", ElementState::HOVER),
    ("active-by", ElementState::ACTIVE),
    ("focus-by", ElementState::FOCUS),
    ("focus-visible-by", ElementState::FOCUS_VISIBLE),
    ("focus-within-by", ElementState::FOCUS_WITHIN),
];

/// The pseudo-classes Ruin supports, for the spec: the ones that take a user end in `()`.
pub fn pseudo_classes() -> impl Iterator<Item = &'static str> {
    PSEUDOS.iter().map(|(n, _)| *n).chain([
        "-ruin-drop()",
        "drop()",
        "nav-blocked()",
        "lang()",
        "dir()",
        "nth-child()",
        "nth-last-child()",
        "nth-of-type()",
        "nth-last-of-type()",
        "hover-by()",
        "active-by()",
        "focus-by()",
        "focus-visible-by()",
        "focus-within-by()",
        "state()",
        "not()",
        "is()",
        "where()",
        "has()",
        "active-view-transition",
        "active-view-transition-type()",
    ])
}

impl Pseudo {
    /// Whether it matches no element that's in no [`ElementState`].
    pub(crate) fn needs_state(&self) -> bool {
        matches!(
            self,
            Pseudo::Hover
                | Pseudo::Active
                | Pseudo::Focus
                | Pseudo::FocusVisible
                | Pseudo::FocusWithin
                | Pseudo::Checked
                | Pseudo::Open
                | Pseudo::PlaceholderShown
                | Pseudo::Dragging
                | Pseudo::Drop
                | Pseudo::DropActive
                | Pseudo::NavBlocked(_)
        )
    }

    /// Whether it reads an interaction or control state, or attributes that say one, which change without the
    /// tree changing; or, for `:empty`, children, whose changes restyle their parent as a state's do.
    pub fn is_state(self) -> bool {
        matches!(
            self,
            Pseudo::Hover
                | Pseudo::Active
                | Pseudo::Focus
                | Pseudo::FocusVisible
                | Pseudo::FocusWithin
                | Pseudo::By(..)
                | Pseudo::Disabled
                | Pseudo::Enabled
                | Pseudo::Checked
                | Pseudo::Open
                | Pseudo::Modal
                | Pseudo::PopoverOpen
                | Pseudo::PlaceholderShown
                | Pseudo::Dragging
                | Pseudo::Drop
                | Pseudo::DropActive
                | Pseudo::Empty
                | Pseudo::AnyLink
                | Pseudo::Required
                | Pseudo::Optional
                | Pseudo::ReadWrite
                | Pseudo::ReadOnly
                | Pseudo::Default
                | Pseudo::Indeterminate
                | Pseudo::Valid
                | Pseudo::Invalid
                | Pseudo::UserValid
                | Pseudo::UserInvalid
                | Pseudo::InRange
                | Pseudo::OutOfRange
                | Pseudo::Target
                | Pseudo::TargetPlace(_)
                | Pseudo::NavBlocked(_)
                | Pseudo::State(_)
        )
    }

    /// Whether it reads what's in a form, beyond the element itself: `:default` (a form's first submit button)
    /// and `:valid` or `:invalid` (a form's controls). Adding, removing or changing a form's controls restyles
    /// the form then.
    pub fn reads_form(self) -> bool {
        matches!(self, Pseudo::Default | Pseudo::Valid | Pseudo::Invalid)
    }

    /// Whether it tests where the element is among its siblings, which adding or removing a sibling changes.
    pub fn is_structural(self) -> bool {
        matches!(
            self,
            Pseudo::FirstChild | Pseudo::LastChild | Pseudo::OnlyChild | Pseudo::Nth { .. } | Pseudo::OnlyOfType
        )
    }
}

/// A run of simple selectors without combinators: `button.primary:hover`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Compound {
    pub tag: Option<Atom>,
    pub id: Option<Atom>,
    pub classes: Vec<Atom>,
    pub attrs: Vec<AttrSel>,
    pub pseudos: Vec<Pseudo>,
    /// Logical pseudo-classes, whose selector subjects test this same element.
    pub logical: Vec<Logical>,
    /// Structural positions in a sibling list filtered by complex selectors.
    pub filtered_nth: Vec<FilteredNth>,
    /// Inherited content-language and direction tests (`:lang()`, `:dir()`).
    pub languages: Vec<Language>,
    /// `:has()` lists, tested from this element.
    pub has: Vec<Has>,
    /// Two distinct IDs in one compound cannot both match.
    pub impossible: bool,
}

/// The box a selector styles: the element it matches, or one generated inside it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PseudoElement {
    #[default]
    None = 0,
    /// `::before`, generated before the authored children (after its marker).
    Before = 1,
    /// `::after`, generated as its last.
    After = 2,
    /// `::marker` of an authored list item.
    Marker = 3,
    /// `::before::marker` of a generated list item.
    BeforeMarker = 4,
    /// `::after::marker` of a generated list item.
    AfterMarker = 5,
    /// `::selection`: the text a user selected in the element, colored without a box of its own.
    Selection = 6,
    /// `::placeholder` of a text field: the element the field shows its text in, while that's its placeholder. A
    /// selector ending in it is `:placeholder-shown > ruin-text`, and styles that element as any other.
    Placeholder = 7,
    /// `::scroll-marker-group` of a scroll container, beside it: it holds the markers of what's in it.
    ScrollMarkerGroup = 8,
    /// `::scroll-marker`, in the group of the scroll container its element is in.
    ScrollMarker = 9,
    /// `::scroll-button()` of a scroll container, by the side it scrolls to on the page: only selectors name
    /// buttons so, and the button itself is one of the four after these.
    ScrollButtonUp = 10,
    ScrollButtonRight = 11,
    ScrollButtonDown = 12,
    ScrollButtonLeft = 13,
    /// `::scroll-button()`, by the side it scrolls to in the scroll container's writing mode, in box order.
    ScrollButtonBlockStart = 14,
    ScrollButtonInlineStart = 15,
    ScrollButtonInlineEnd = 16,
    ScrollButtonBlockEnd = 17,
    /// `::first-letter`: the letter a block's text starts with, and the punctuation around it.
    FirstLetter = 18,
    /// `::first-line`: a block's first line of text, wherever it breaks.
    FirstLine = 19,
    /// `::scroll-button(*)`: the four of them.
    ScrollButtons = 20,
    /// A part of a form control (`::checkmark`, `::picker(select)`, `::-ruin-slider-thumb`): an element in the control,
    /// which the selector ends in and styles as any other.
    ControlPart = 21,
    /// `::backdrop`, under an element over the page (a modal dialog, a popover) and over all the rest.
    Backdrop = 22,
}

impl PseudoElement {
    /// What tells a matched rule for it from the element's own rules: 0 for those of an element, `::placeholder`'s
    /// and a control's parts' among them.
    pub(crate) fn kind(self) -> u32 {
        match self {
            PseudoElement::Placeholder | PseudoElement::ControlPart => 0,
            other => other as u32,
        }
    }
}

/// A complex selector, stored right to left: `parts[0]` is the subject, and `parts[i].1` says how `parts[i + 1]`
/// relates to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selector {
    pub parts: Vec<(Compound, Combinator)>,
    /// (ids, classes + attributes + pseudo-classes, types), packed so larger compares as more specific.
    pub specificity: u32,
    /// What it styles: the subject itself or one of its supported generated pseudo-elements.
    pub element: PseudoElement,
    /// What it asks of the pseudo-element's own state: `:hover` in `::scroll-button(right):hover`.
    pub part: Vec<PartTest>,
}

impl Compound {
    /// Whether an element with `element`'s tag and classes may match, whatever else is so of it.
    pub(crate) fn may_match(&self, element: &crate::dom::Element) -> bool {
        !self.impossible
            && self.tag.is_none_or(|t| t == element.tag)
            && self.classes.iter().all(|&c| element.has_class(c))
    }

    /// Whether it tests nothing but an element's tag and classes.
    pub(crate) fn names_only(&self) -> bool {
        self.id.is_none()
            && self.attrs.is_empty()
            && self.pseudos.is_empty()
            && self.logical.is_empty()
            && self.filtered_nth.is_empty()
            && self.languages.is_empty()
            && self.has.is_empty()
    }
}

impl Selector {
    pub fn subject(&self) -> &Compound {
        &self.parts[0].0
    }

    /// Whether it styles a pseudo-element, which the lists of `:is()` and its kin can't name.
    pub fn is_pseudo_element(&self) -> bool {
        self.element != PseudoElement::None
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SelectorError {
    pub span: Span,
    pub message: String,
    pub help: Option<String>,
}

fn err(span: Span, message: impl Into<String>, help: Option<&str>) -> SelectorError {
    SelectorError {
        span,
        message: message.into(),
        help: help.map(Into::into),
    }
}

/// Parses a comma-separated selector list. For diagnostics on branches discarded by `:is()` and `:where()`,
/// use [`parse_list_reported`].
pub fn parse_list(toks: &[Token<'_>], atoms: &mut Atoms) -> Result<Vec<Selector>, SelectorError> {
    parse_list_reported(toks, atoms, &mut Vec::new())
}

/// Parses a selector list, also reporting branches discarded by forgiving `:is()` and `:where()` lists.
pub fn parse_list_reported(
    toks: &[Token<'_>],
    atoms: &mut Atoms,
    warnings: &mut Vec<SelectorError>,
) -> Result<Vec<Selector>, SelectorError> {
    let mut list = Vec::with_capacity(logical::items(toks).count());
    for part in logical::items(toks) {
        let (one, another) = parse_any(part, atoms, 0, warnings)?;
        list.push(one);
        list.extend(another);
    }
    Ok(list)
}

/// Adds to a list that's kept as long as its sheet and rarely has more than one or two: with no room to spare, where a
/// `Vec` starts with room for four.
fn push<T>(list: &mut Vec<T>, item: T) {
    if list.len() < 4 {
        list.reserve_exact(1);
    }
    list.push(item);
}

/// Parses a selector in another's function, which takes no pseudo-elements: its caller refuses one that has any.
fn parse_one(
    toks: &[Token<'_>],
    atoms: &mut Atoms,
    depth: u32,
    warnings: &mut Vec<SelectorError>,
) -> Result<Selector, SelectorError> {
    Ok(parse_any(toks, atoms, depth, warnings)?.0)
}

/// Parses a selector, which may stand for two: the thumb of a slider and of a switch are different elements.
fn parse_any(
    toks: &[Token<'_>],
    atoms: &mut Atoms,
    depth: u32,
    warnings: &mut Vec<SelectorError>,
) -> Result<(Selector, Option<Selector>), SelectorError> {
    let toks = trim_ws(toks);
    let Some(first) = toks.first() else {
        return Err(err(Span::default(), "empty selector", Some("remove the extra comma")));
    };
    // Each compound with how the one before it relates to it (the first one's is never read), left to right.
    let mut parts: Vec<(Compound, Combinator)> = Vec::new();
    let mut cur = Compound::default();
    let mut cur_empty = true;
    let mut pending: Option<Combinator> = None;
    let mut i = 0;
    let (mut ids, mut classes, mut types) = (0u32, 0u32, 0u32);
    let mut element = PseudoElement::None;
    let mut part_tests = Vec::new();
    let mut control = None;
    while i < toks.len() {
        let t = toks[i];
        if element.has_state() && t.tok == Tok::Colon {
            let (test, count, next) = part::test(toks, i)?;
            classes += count;
            part_tests.push(test);
            i = next;
            continue;
        }
        if element != PseudoElement::None {
            if matches!(element, PseudoElement::Before | PseudoElement::After)
                && matches!(toks.get(i).map(|t| t.tok), Some(Tok::Colon))
                && matches!(toks.get(i + 1).map(|t| t.tok), Some(Tok::Colon))
                && matches!(toks.get(i+2).map(|t|t.tok),Some(Tok::Ident(n)) if crate::style::token::name_eq(n,"marker"))
            {
                element = if element == PseudoElement::Before {
                    PseudoElement::BeforeMarker
                } else {
                    PseudoElement::AfterMarker
                };
                types += 1;
                i += 3;
                continue;
            }
            return Err(err(
                t.span,
                "a pseudo-element must end its selector",
                Some("put pseudo-classes before it: `a:hover::before`"),
            ));
        }
        match t.tok {
            Tok::Whitespace | Tok::Delim('>' | '+' | '~') => {
                let explicit = match t.tok {
                    Tok::Delim('>') => Some(Combinator::Child),
                    Tok::Delim('+') => Some(Combinator::AdjacentSibling),
                    Tok::Delim('~') => Some(Combinator::GeneralSibling),
                    _ => None,
                };
                if !cur_empty {
                    let comb = pending.take().unwrap_or(Combinator::Descendant);
                    // Another follows, or this is an error. A compound is big, so there's no room for more.
                    if parts.len() < 8 {
                        parts.reserve_exact(2);
                    }
                    parts.push((std::mem::take(&mut cur), comb));
                    cur_empty = true;
                }
                if let Some(combinator) = explicit {
                    if parts.is_empty() || pending.is_some_and(|p| p != Combinator::Descendant) {
                        return Err(err(t.span, "a combinator needs a selector on each side", None));
                    }
                    pending = Some(combinator);
                } else if pending.is_none() && !parts.is_empty() {
                    pending = Some(Combinator::Descendant);
                }
                i += 1;
                continue;
            }
            Tok::Ident(name) => {
                if !cur_empty {
                    return Err(err(
                        t.span,
                        format!("`{name}` must come first in its compound selector"),
                        None,
                    ));
                }
                cur.tag = Some(atoms.intern(&lowercase(name)));
                types += 1;
            }
            Tok::Delim('*') => {
                if !cur_empty {
                    return Err(err(t.span, "`*` must come first in its compound selector", None));
                }
            }
            Tok::Hash(name) => {
                if !crate::style::token::is_ident(name) {
                    return Err(err(
                        t.span,
                        "an ID selector needs an identifier; escape a leading digit",
                        None,
                    ));
                }
                let id = atoms.intern(&crate::style::token::name_value(name));
                cur.impossible |= cur.id.is_some_and(|old| old != id);
                cur.id = Some(id);
                ids += 1;
            }
            Tok::Delim('.') => match toks.get(i + 1).map(|t| t.tok) {
                Some(Tok::Ident(name)) => {
                    push(&mut cur.classes, atoms.intern(&crate::style::token::name_value(name)));
                    classes += 1;
                    i += 1;
                }
                _ => return Err(err(t.span, "`.` must be followed by a class name", None)),
            },
            Tok::Colon => {
                // `::before`, `::after`, `::first-letter` and `::first-line`, and their one-colon spellings from before
                // there were two.
                let double = toks.get(i + 1).map(|t| t.tok) == Some(Tok::Colon);
                let at = i + 1 + double as usize;
                let named = match toks.get(at).map(|t| t.tok) {
                    Some(Tok::Ident(n)) => part::named(n, double),
                    Some(Tok::Function(n)) if double && crate::style::token::name_eq(n, "scroll-button") => {
                        let (button, next) = part::button(toks, at)?;
                        element = button;
                        types += 1;
                        i = next;
                        cur_empty = false;
                        continue;
                    }
                    _ => None,
                };
                if let Some(e) = named {
                    element = e;
                    types += 1;
                    i = at + 1;
                    cur_empty = false;
                    continue;
                }
                if double && let Some(part) = crate::style::view_transition::pseudo_element(toks, at, atoms) {
                    let (compound, counts, next) = part.map_err(|message| err(t.span, message, None))?;
                    // Of the element before it, or any.
                    if !cur_empty {
                        let comb = pending.take().unwrap_or(Combinator::Descendant);
                        parts.push((std::mem::take(&mut cur), comb));
                    } else if pending.is_none() && !parts.is_empty() {
                        pending = Some(Combinator::Descendant);
                    }
                    cur = compound;
                    types += u32::from(counts);
                    i = next;
                    cur_empty = false;
                    continue;
                }
                if double && let Some((p, len)) = control::named(&toks[at.min(toks.len())..]) {
                    control = Some(p);
                    element = PseudoElement::ControlPart;
                    types += 1;
                    i = at + len;
                    cur_empty = false;
                    continue;
                }
                if double {
                    let meant = match toks.get(at).map(|t| t.tok) {
                        Some(Tok::Ident(n) | Tok::Function(n)) => control::meant(&lowercase(n)),
                        _ => None,
                    };
                    let meant = meant.map(|m| format!("write `{m}`"));
                    let name = match toks.get(at).map(|t| t.tok) {
                        Some(Tok::Ident(n) | Tok::Function(n)) => format!("`::{}`", lowercase(n)),
                        _ => "that pseudo-element".to_owned(),
                    };
                    return Err(err(
                        t.span,
                        format!("{name} isn't a pseudo-element Ruin supports"),
                        Some(meant.as_deref().unwrap_or(
                            "Ruin supports ::before, ::after, ::marker, ::before::marker, ::after::marker, ::first-letter, ::first-line, ::placeholder, ::selection, ::backdrop, ::scroll-button(), ::scroll-marker, ::scroll-marker-group, ::view-transition's and the parts of controls: ::checkmark, ::picker-icon, ::picker(select), ::-ruin-slider-track, ::-ruin-slider-fill and ::-ruin-slider-thumb; use a real element for anything else",
                        )),
                    ));
                }
                let (name, span) = match toks.get(i + 1) {
                    Some(Token {
                        tok: Tok::Ident(n),
                        span,
                        ..
                    }) => (lowercase(n), *span),
                    Some(Token {
                        tok: Tok::Function(n),
                        span,
                        ..
                    }) => {
                        let lower = lowercase(n);
                        let n = lower.as_str();
                        if matches!(n, "not" | "is" | "where") {
                            let close = logical::close(toks, i + 1)?;
                            let (logic, specificity) =
                                logical::parse(n, &toks[i + 2..close], *span, atoms, depth, warnings)?;
                            ids += specificity >> 20;
                            classes += (specificity >> 10) & 1023;
                            types += specificity & 1023;
                            push(&mut cur.logical, logic);
                            i = close + 1;
                            cur_empty = false;
                            continue;
                        }
                        if n == "active-view-transition-type" {
                            let close = logical::close(toks, i + 1)?;
                            let of = crate::style::view_transition::active_type(&toks[i + 2..close], atoms)
                                .ok_or_else(|| {
                                    err(
                                        *span,
                                        "`:active-view-transition-type()` takes the types to test for",
                                        Some("`:active-view-transition-type(forwards, backwards)`"),
                                    )
                                })?;
                            cur.logical.push(Logical::Is(of));
                            classes += 1;
                            i = close + 1;
                            cur_empty = false;
                            continue;
                        }
                        if n == "has" {
                            let close = logical::close(toks, i + 1)?;
                            let (has, specificity) = has::parse(&toks[i + 2..close], *span, atoms, depth, warnings)?;
                            ids += specificity >> 20;
                            classes += (specificity >> 10) & 1023;
                            types += specificity & 1023;
                            push(&mut cur.has, has);
                            i = close + 1;
                            cur_empty = false;
                            continue;
                        }
                        if n == "lang" || n == "dir" {
                            let close = logical::close(toks, i + 1)?;
                            let args = &toks[i + 2..close];
                            push(
                                &mut cur.languages,
                                if n == "lang" {
                                    language::parse(args, *span, atoms)?
                                } else {
                                    language::parse_dir(args, *span, atoms)?
                                },
                            );
                            classes += 1;
                            i = close + 1;
                            cur_empty = false;
                            continue;
                        }
                        if n == "nav-blocked" {
                            // `:nav-blocked(left)`: blocked that way alone.
                            let close = toks[i..]
                                .iter()
                                .position(|t| t.tok == Tok::RParen)
                                .map(|p| i + p)
                                .ok_or_else(|| err(*span, "`:nav-blocked(` is never closed", None))?;
                            let mut args = toks[i + 2..close].iter().filter(|t| t.tok != Tok::Whitespace);
                            let side = match (args.next().map(|t| t.tok), args.next()) {
                                (Some(Tok::Ident(w)), None) => [
                                    ("up", ElementState::NAV_BLOCKED_UP),
                                    ("right", ElementState::NAV_BLOCKED_RIGHT),
                                    ("down", ElementState::NAV_BLOCKED_DOWN),
                                    ("left", ElementState::NAV_BLOCKED_LEFT),
                                ]
                                .into_iter()
                                .find(|(name, _)| crate::style::token::name_eq(w, name))
                                .map(|(_, s)| s),
                                _ => None,
                            };
                            let Some(side) = side else {
                                return Err(err(
                                    *span,
                                    "`:nav-blocked()` takes `up`, `right`, `down` or `left`",
                                    Some("`:nav-blocked` alone matches a move blocked any way"),
                                ));
                            };
                            push(&mut cur.pseudos, Pseudo::NavBlocked(side));
                            classes += 1;
                            i = close + 1;
                            cur_empty = false;
                            continue;
                        }
                        if n == "state" {
                            // `:state(open)`: a custom state the app turns on.
                            let close = logical::close(toks, i + 1)?;
                            let mut args = toks[i + 2..close].iter().filter(|t| t.tok != Tok::Whitespace);
                            let state = match (args.next().map(|t| t.tok), args.next()) {
                                (Some(Tok::Ident(w)), None) => atoms.intern(w),
                                _ => {
                                    return Err(err(
                                        *span,
                                        "`:state()` takes one name",
                                        Some("`:state(open)` matches an element whose custom state `open` is on"),
                                    ));
                                }
                            };
                            push(&mut cur.pseudos, Pseudo::State(state));
                            classes += 1;
                            i = close + 1;
                            cur_empty = false;
                            continue;
                        }
                        if matches!(n, "-ruin-drop" | "drop") {
                            // `:-ruin-drop(active)`, the target a drag would land on; `(valid)`, any that takes it.
                            let close = toks[i..]
                                .iter()
                                .position(|t| t.tok == Tok::RParen)
                                .map(|p| i + p)
                                .ok_or_else(|| err(*span, format!("`:{n}(` is never closed"), None))?;
                            let mut args = toks[i + 2..close].iter().filter(|t| t.tok != Tok::Whitespace);
                            let pseudo = match (args.next().map(|t| t.tok), args.next()) {
                                (Some(Tok::Ident(w)), None) if crate::style::token::name_eq(w, "active") => {
                                    Pseudo::DropActive
                                }
                                (Some(Tok::Ident(w)), None) if crate::style::token::name_eq(w, "valid") => Pseudo::Drop,
                                _ => {
                                    return Err(err(
                                        *span,
                                        format!("`:{n}()` takes `active` or `valid`"),
                                        Some("`:-ruin-drop(active)` is the target a drag would land on"),
                                    ));
                                }
                            };
                            push(&mut cur.pseudos, pseudo);
                            classes += 1;
                            i = close + 1;
                            cur_empty = false;
                            continue;
                        }
                        if let Some(&(_, state)) = PSEUDOS_BY.iter().find(|(p, _)| *p == n) {
                            // One user, a whole number from 1, up to the `)`.
                            let close = toks[i..]
                                .iter()
                                .position(|t| t.tok == Tok::RParen)
                                .map(|p| i + p)
                                .ok_or_else(|| err(*span, format!("`:{n}(` is never closed"), None))?;
                            let mut args = toks[i + 2..close].iter().filter(|t| t.tok != Tok::Whitespace);
                            let user = match (args.next().map(|t| t.tok), args.next()) {
                                (Some(Tok::Number(v)), None)
                                    if v.fract() == 0.0 && (1.0..=USERS as f32).contains(&v) =>
                                {
                                    v as u8
                                }
                                _ => {
                                    return Err(err(
                                        *span,
                                        format!("`:{n}()` takes a user, a whole number from 1 to {USERS}"),
                                        Some(&format!("`:{n}(1)` is the first user's")),
                                    ));
                                }
                            };
                            push(&mut cur.pseudos, Pseudo::By(state, 1 << (user - 1)));
                            classes += 1;
                            i = close + 1;
                            cur_empty = false;
                            continue;
                        }
                        if let Some(&(_, last, of_type)) = PSEUDOS_NTH.iter().find(|(p, _, _)| *p == n) {
                            let close = logical::close(toks, i + 1)?;
                            let args = &toks[i + 2..close];
                            let filtered::Parsed {
                                a,
                                b,
                                of: filter,
                                specificity,
                            } = filtered::parse(n, args, *span, atoms, depth, warnings)?;
                            if let Some(of) = filter {
                                debug_assert!(!of_type);
                                push(&mut cur.filtered_nth, FilteredNth { a, b, last, of });
                                ids += specificity >> 20;
                                classes += (specificity >> 10) & 1023;
                                types += specificity & 1023;
                            } else {
                                push(&mut cur.pseudos, Pseudo::Nth { a, b, last, of_type });
                            }
                            classes += 1;
                            i = close + 1;
                            cur_empty = false;
                            continue;
                        }
                        return Err(err(
                            *span,
                            format!("`:{n}()` isn't supported"),
                            Some(
                                "use :not(), :is() or :where() with supported selectors, or a supported state or position test",
                            ),
                        ));
                    }
                    _ => return Err(err(t.span, "`:` must be followed by a pseudo-class", None)),
                };
                if name == "active-view-transition" {
                    cur.attrs.push(crate::style::view_transition::active(atoms));
                    classes += 1;
                    i += 2;
                    cur_empty = false;
                    continue;
                }
                match PSEUDOS.iter().find(|(n, _)| *n == name.as_str()) {
                    Some(&(_, p)) => push(&mut cur.pseudos, p),
                    None => {
                        let list = PSEUDOS
                            .iter()
                            .map(|(n, _)| format!(":{n}"))
                            .collect::<Vec<_>>()
                            .join(", ");
                        let help = match crate::dom::diag::suggest(&name, pseudo_classes()) {
                            Some(s) => format!("did you mean `:{s}`?"),
                            None => format!("Ruin supports {list}"),
                        };
                        return Err(err(
                            span,
                            format!("`:{name}` isn't a pseudo-class Ruin supports"),
                            Some(&help),
                        ));
                    }
                }
                classes += 1;
                i += 1;
            }
            Tok::LBracket => {
                let close = toks[i..]
                    .iter()
                    .position(|t| t.tok == Tok::RBracket)
                    .map(|p| i + p)
                    .ok_or_else(|| err(t.span, "`[` is never closed", None))?;
                push(&mut cur.attrs, attribute(&toks[i + 1..close], t.span, atoms)?);
                classes += 1;
                i = close;
            }
            _ => return Err(err(t.span, "unexpected token in a selector", None)),
        }
        cur_empty = false;
        i += 1;
    }
    if cur_empty {
        return Err(err(first.span, "selector ends with a combinator", None));
    }
    if element == PseudoElement::Placeholder {
        // The element the field shows its text in, while that's the placeholder.
        push(&mut cur.pseudos, Pseudo::PlaceholderShown);
        parts.reserve_exact(2);
        let field = std::mem::replace(
            &mut cur,
            Compound {
                tag: Some(atoms.intern("ruin-text")),
                ..Compound::default()
            },
        );
        parts.push((field, pending.unwrap_or(Combinator::Descendant)));
        pending = Some(Combinator::Child);
    }
    let specificity = (ids.min(1023) << 20) | (classes.min(1023) << 10) | types.min(1023);
    let finish = |mut parts: Vec<(Compound, Combinator)>, last: Compound, how: Combinator| {
        parts.reserve_exact(1);
        parts.push((last, how));
        // Right to left, in place: each compound's combinator then says how the next (leftward) compound relates to it.
        parts.reverse();
        Selector {
            parts,
            specificity,
            element,
            part: part_tests.clone(),
        }
    };
    let how = pending.unwrap_or(Combinator::Descendant);
    let Some(part) = control else {
        return Ok((finish(parts, cur, how), None));
    };
    let another = (part == control::Part::SliderThumb).then(|| {
        let mut parts = parts.clone();
        let last = control::descend(&mut parts, cur.clone(), how, part, true, atoms);
        finish(parts, last, Combinator::Child)
    });
    let last = control::descend(&mut parts, cur, how, part, false, atoms);
    Ok((finish(parts, last, Combinator::Child), another))
}

fn trim_ws<'t, 'a>(mut toks: &'t [Token<'a>]) -> &'t [Token<'a>] {
    while toks.first().is_some_and(|t| t.tok == Tok::Whitespace) {
        toks = &toks[1..];
    }
    while toks.last().is_some_and(|t| t.tok == Tok::Whitespace) {
        toks = &toks[..toks.len() - 1];
    }
    toks
}

/// Atoms matching needs, interned once per document.
#[derive(Debug)]
pub struct MatchAtoms {
    pub(crate) forms: FormAtoms,
    /// Positions among siblings found so far: make one `MatchAtoms` per pass over a tree that doesn't change,
    /// as the cascade does, for these to hold.
    nth: RefCell<NthCache>,
    siblings: RefCell<sibling::Cache>,
    filtered: RefCell<filtered::Cache>,
    languages: RefCell<language::Cache>,
    directions: RefCell<language::Cache>,
    /// The anchor of the `:has()` being tested, which [`Pseudo::Scope`] matches.
    scope: Cell<Option<NodeId>>,
    /// The root of the `@scope` being tried, which [`Pseudo::ScopeRoot`] matches.
    root: Cell<Option<NodeId>>,
}

impl MatchAtoms {
    pub fn new(atoms: &mut Atoms) -> MatchAtoms {
        MatchAtoms::with(FormAtoms::new(atoms))
    }

    /// [`MatchAtoms::new`], with the names its tests read already interned.
    pub(crate) fn with(forms: FormAtoms) -> MatchAtoms {
        MatchAtoms {
            forms,
            nth: RefCell::default(),
            siblings: RefCell::default(),
            filtered: RefCell::default(),
            languages: RefCell::default(),
            directions: RefCell::default(),
            scope: Cell::new(None),
            root: Cell::new(None),
        }
    }
}

type ElementType = (Atom, crate::dom::Namespace);

/// What `:nth-*` matching found: the cascade styles siblings one after another, so each one's position is the
/// one before's plus one, and counting from the end is the parent's count less that. Without it, striping n rows
/// would walk n²/2 siblings.
#[derive(Debug, Default)]
struct NthCache {
    /// The last few elements' positions from the first: (element, counting its type only, position).
    recent: Vec<(NodeId, bool, i32)>,
    /// The elements in a parent: (parent, the type counted or `None` for all, how many).
    counts: Vec<(NodeId, Option<ElementType>, i32)>,
}

/// How many [`NthCache::recent`] keeps: enough for a few selectors' kinds at once.
const NTH_RECENT: usize = 8;

/// Whether `sel` matches element `node`.
pub fn matches(sel: &Selector, tree: &Tree, node: NodeId, ma: &MatchAtoms) -> bool {
    match_from(sel, 0, tree, node, ma, None)
}

/// [`matches`], with `root` as `:scope`: nothing's kept, as what matches is of that root.
pub(crate) fn matches_scoped(sel: &Selector, tree: &Tree, node: NodeId, ma: &MatchAtoms, root: NodeId) -> bool {
    let outer = ma.root.replace(Some(root));
    let found = match_from(sel, 0, tree, node, ma, None);
    ma.root.set(outer);
    found
}

fn match_from(sel: &Selector, idx: usize, tree: &Tree, node: NodeId, ma: &MatchAtoms, key: Option<[u32; 3]>) -> bool {
    let (compound, comb) = &sel.parts[idx];
    if !compound_matches(compound, tree, node, ma, key) {
        return false;
    }
    if idx + 1 == sel.parts.len() {
        return true;
    }
    match comb {
        Combinator::AdjacentSibling => {
            sibling::previous(tree, node).is_some_and(|p| match_from(sel, idx + 1, tree, p, ma, key))
        }
        Combinator::GeneralSibling => sibling::preceding(sel, idx + 1, tree, node, ma, key),
        Combinator::Child => parent_element(tree, node).is_some_and(|p| match_from(sel, idx + 1, tree, p, ma, key)),
        Combinator::Descendant => {
            let mut cur = parent_element(tree, node);
            while let Some(p) = cur {
                if match_from(sel, idx + 1, tree, p, ma, key) {
                    return true;
                }
                cur = parent_element(tree, p);
            }
            false
        }
    }
}

fn parent_element(tree: &Tree, node: NodeId) -> Option<NodeId> {
    let p = tree.node(node).parent()?;
    tree.element(p).map(|_| p)
}

/// Where element `node` is among its element siblings, from 1: from the last when `last`, and among those with
/// its tag and namespace only when `of_type`. Walks the siblings on that side.
fn position(tree: &Tree, node: NodeId, last: bool, of_type: bool, ma: &MatchAtoms) -> i32 {
    let tag = tree.element(node).map(|e| (e.tag, e.namespace));
    let counts = |e: &crate::dom::Element| !of_type || Some((e.tag, e.namespace)) == tag;
    let mut cache = ma.nth.borrow_mut();
    // From the first: back to the start, or to a sibling whose position is known.
    let mut from_start = 1;
    let mut cur = node;
    while let Some(s) = tree.node(cur).prev_sibling() {
        if let Some(e) = tree.element(s)
            && counts(e)
        {
            if let Some(&(_, _, p)) = cache.recent.iter().find(|&&(n, t, _)| n == s && t == of_type) {
                from_start += p;
                break;
            }
            from_start += 1;
        }
        cur = s;
    }
    if !cache.recent.iter().any(|&(n, t, _)| n == node && t == of_type) {
        if cache.recent.len() == NTH_RECENT {
            cache.recent.remove(0);
        }
        cache.recent.push((node, of_type, from_start));
    }
    if !last {
        return from_start;
    }
    // From the last: the parent's count, made once, less the elements before.
    let Some(parent) = tree.node(node).parent() else {
        return 1;
    };
    let key = of_type.then_some(tag).flatten();
    let total = match cache.counts.iter().find(|&&(p, t, _)| p == parent && t == key) {
        Some(&(_, _, n)) => n,
        None => {
            let n = tree
                .children(parent)
                .filter(|&c| tree.element(c).is_some_and(counts))
                .count() as i32;
            cache.counts.push((parent, key, n));
            n
        }
    };
    total - from_start + 1
}

fn element_siblings(tree: &Tree, node: NodeId, forward: bool) -> bool {
    let mut cur = node;
    loop {
        let n = tree.node(cur);
        let next = if forward { n.next_sibling() } else { n.prev_sibling() };
        match next {
            Some(s) if tree.element(s).is_some() => return true,
            Some(s) => cur = s,
            None => return false,
        }
    }
}

fn compound_matches(c: &Compound, tree: &Tree, node: NodeId, ma: &MatchAtoms, key: Option<[u32; 3]>) -> bool {
    if c.impossible {
        return false;
    }
    let n = tree.node(node);
    let Some(e) = n.element() else { return false };
    match c.tag {
        Some(t) if t != e.tag => return false,
        // `*` is no pseudo-element.
        None if ma.forms.views.contains(&e.tag) => return false,
        _ => {}
    }
    if c.id.is_some() && c.id != e.id {
        return false;
    }
    if !c.classes.iter().all(|&cl| e.has_class(cl)) {
        return false;
    }
    for a in &c.attrs {
        let Some(attr) = e.attr(a.name) else { return false };
        if !a.matches(&attr.value, e.namespace) {
            return false;
        }
    }
    for p in &c.pseudos {
        let ok = match p {
            Pseudo::Hover => n.state.contains(ElementState::HOVER),
            Pseudo::Active => n.state.contains(ElementState::ACTIVE),
            Pseudo::Focus => n.state.contains(ElementState::FOCUS),
            Pseudo::FocusVisible => n.state.contains(ElementState::FOCUS_VISIBLE),
            Pseudo::FocusWithin => n.state.contains(ElementState::FOCUS_WITHIN),
            Pseudo::By(state, users) => n.users.get(*state) & users != 0,
            Pseudo::Disabled => e.attr(ma.forms.disabled).is_some(),
            Pseudo::Enabled => e.attr(ma.forms.disabled).is_none(),
            Pseudo::Checked => n.state.contains(ElementState::CHECKED),
            Pseudo::Open => forms::open(n, e, &ma.forms),
            Pseudo::Modal => n.state.contains(ElementState::MODAL),
            Pseudo::PopoverOpen => n.state.contains(ElementState::POPOVER_OPEN),
            Pseudo::PlaceholderShown => n.state.contains(ElementState::PLACEHOLDER_SHOWN),
            Pseudo::Dragging => n.state.contains(ElementState::DRAGGING),
            Pseudo::Drop => n.state.contains(ElementState::DROP),
            Pseudo::DropActive => n.state.contains(ElementState::DROP_ACTIVE),
            Pseudo::NavBlocked(sides) => n.state.intersects(*sides),
            Pseudo::TargetPlace(place) => n.state.contains(*place),
            Pseudo::FirstChild => !element_siblings(tree, node, false),
            Pseudo::LastChild => !element_siblings(tree, node, true),
            Pseudo::OnlyChild => !element_siblings(tree, node, false) && !element_siblings(tree, node, true),
            &Pseudo::Nth { a, b, last, of_type } => {
                nth_matches(a, b, i64::from(position(tree, node, last, of_type, ma)))
            }
            Pseudo::OnlyOfType => {
                position(tree, node, true, true, ma) == 1 && position(tree, node, false, true, ma) == 1
            }
            Pseudo::ScopeRoot if ma.root.get().is_some() => ma.root.get() == Some(node),
            Pseudo::Root | Pseudo::ScopeRoot => n
                .parent()
                .is_some_and(|p| matches!(tree.node(p).kind, NodeKind::Document)),
            Pseudo::Scope => ma.scope.get() == Some(node),
            &Pseudo::State(state) => tree.custom_states(node).contains(&state),
            &p => forms::matches(p, tree, node, e, &ma.forms).expect("a form pseudo-class"),
        };
        if !ok {
            return false;
        }
    }
    c.languages.iter().all(|language| language.matches(tree, node, ma))
        && c.logical.iter().all(|logic| logic.matches(tree, node, ma, key))
        && c.filtered_nth.iter().all(|nth| nth.matches(tree, node, ma, key))
        && c.has.iter().all(|has| has.matches(tree, node, ma))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dom::{SourceId, parse};
    use crate::style::token::tokenize;

    fn sel(s: &str, atoms: &mut Atoms) -> Result<Vec<Selector>, SelectorError> {
        parse_list(&tokenize(s), atoms)
    }

    /// Selectors are kept as long as their sheet, so they take no more memory than they fill.
    #[test]
    fn selectors_keep_no_room_to_spare() {
        let mut a = Atoms::default();
        for text in ["p", "p, .a", ".a.b:hover", "ul > li a", "a b c d[x]:not(.e, .f)"] {
            let list = sel(text, &mut a).unwrap();
            assert_eq!(list.capacity(), list.len(), "{text}");
            for s in &list {
                assert_eq!(s.parts.capacity(), s.parts.len(), "{text}");
                for (c, _) in &s.parts {
                    let room = [
                        (c.classes.capacity(), c.classes.len()),
                        (c.attrs.capacity(), c.attrs.len()),
                        (c.pseudos.capacity(), c.pseudos.len()),
                        (c.logical.capacity(), c.logical.len()),
                    ];
                    assert!(room.iter().all(|(room, len)| room == len), "{text}: {room:?}");
                }
            }
        }
    }

    #[test]
    fn specificity_orders_like_css() {
        let mut a = Atoms::default();
        let s = |src: &str, a: &mut Atoms| sel(src, a).unwrap()[0].specificity;
        assert!(s("#x", &mut a) > s(".a.b.c", &mut a));
        assert!(s(".a", &mut a) > s("div span", &mut a));
        assert_eq!(s("div > p.x:hover[data-y]", &mut a), (3 << 10) | 2);
    }

    #[test]
    fn pseudo_elements_end_a_selector_and_count_as_a_type() {
        let mut a = Atoms::default();
        let one = sel("a.x:hover::before", &mut a).unwrap();
        assert_eq!(one[0].element, PseudoElement::Before);
        assert_eq!(one[0].specificity, (2 << 10) | 2);
        assert_eq!(sel("p:after", &mut a).unwrap()[0].element, PseudoElement::After);
        let bare = sel("::AFTER", &mut a).unwrap();
        assert_eq!(bare[0].element, PseudoElement::After);
        assert_eq!(bare[0].subject(), &Compound::default());
        for s in ["p::first-letter", "p:First-Letter"] {
            assert_eq!(sel(s, &mut a).unwrap()[0].element, PseudoElement::FirstLetter);
        }
        for s in ["p::first-line", "p:First-Line"] {
            assert_eq!(sel(s, &mut a).unwrap()[0].element, PseudoElement::FirstLine);
        }
        assert_eq!(sel("p", &mut a).unwrap()[0].element, PseudoElement::None);
        assert_eq!(
            sel("p::Selection", &mut a).unwrap()[0].element,
            PseudoElement::Selection
        );
        // The old one-colon spelling is of the first pseudo-elements alone.
        assert!(sel("p:selection", &mut a).is_err());
        assert!(sel("p::selection:hover", &mut a).is_err());
        assert!(sel(":not(p::selection)", &mut a).is_err());
    }

    /// `::placeholder` is the element a field shows its text in, while that's its placeholder.
    #[test]
    fn placeholders_are_the_text_of_a_field() {
        let mut a = Atoms::default();
        let one = &sel("form > input.x::placeholder", &mut a).unwrap()[0];
        assert_eq!(one.element, PseudoElement::Placeholder);
        assert_eq!(one.specificity, (1 << 10) | 3);
        assert_eq!(one.subject().tag, a.get("ruin-text"));
        assert_eq!(one.parts.len(), 3);
        assert_eq!(one.parts[0].1, Combinator::Child);
        assert_eq!(one.parts[1].0.pseudos, [Pseudo::PlaceholderShown]);
        assert_eq!(one.parts[1].1, Combinator::Child);
        assert!(sel(":not(input::placeholder)", &mut a).is_err());
        assert!(sel("input::placeholder:hover", &mut a).is_err());
    }

    #[test]
    fn refuses_with_reasons() {
        let mut a = Atoms::default();
        assert!(sel("a + > b", &mut a).is_err());
        assert!(
            sel("p::made-up", &mut a)
                .unwrap_err()
                .message
                .contains("isn't a pseudo-element")
        );
        assert!(
            sel("p::before:hover", &mut a)
                .unwrap_err()
                .message
                .contains("must end its selector")
        );
        assert!(
            sel("li:nth-of-type(2 of .x)", &mut a)
                .unwrap_err()
                .message
                .contains("of selector list")
        );
        assert!(sel("li:nth-child(2n+)", &mut a).is_err());
        assert!(sel("li:nth-child(1.5)", &mut a).is_err());
        assert!(sel("li:nth-child()", &mut a).is_err());
        assert_eq!(
            sel(":hovr", &mut a).unwrap_err().help.as_deref(),
            Some("did you mean `:hover`?")
        );
        assert!(sel("a,", &mut a).is_err());
        assert!(sel("> a", &mut a).is_err());
    }

    /// `:hover-by(n)` and the others name one user, a whole number from 1 to 8, and count as a pseudo-class.
    #[test]
    fn user_pseudo_classes() {
        let mut a = Atoms::default();
        let one = sel("button:focus-within-by( 2 ).x", &mut a).unwrap();
        assert_eq!(one[0].subject().pseudos, [Pseudo::By(ElementState::FOCUS_WITHIN, 0b10)]);
        assert_eq!(one[0].specificity, (2 << 10) | 1);
        assert_eq!(sel(":hover-by(8), :active-by(1)", &mut a).unwrap().len(), 2);
        for bad in [
            ":hover-by(0)",
            ":hover-by(9)",
            ":hover-by(1.5)",
            ":hover-by(x)",
            ":hover-by()",
            ":hover-by(1 2)",
        ] {
            let e = sel(bad, &mut a).unwrap_err();
            assert!(e.message.contains("takes a user"), "{bad}: {}", e.message);
        }
        assert!(sel(":hover-by(1", &mut a).is_err());
    }

    #[test]
    fn matches_against_a_tree() {
        let mut atoms = Atoms::default();
        let html = r#"<main id="m"><ul class="list"><li class="a">1</li><li data-k="x y" disabled>2</li></ul></main>"#;
        let m = parse(SourceId(0), html, &mut atoms);
        let ma = MatchAtoms::new(&mut atoms);
        let t = &m.tree;
        let lis: Vec<_> = t
            .descendants(t.root())
            .filter(|&n| t.element(n).is_some_and(|e| atoms.name(e.tag) == "li"))
            .collect();
        let check = |s: &str, atoms: &mut Atoms| -> Vec<bool> {
            let sel = &sel(s, atoms).unwrap()[0];
            lis.iter().map(|&n| matches(sel, t, n, &ma)).collect()
        };
        assert_eq!(check("li", &mut atoms), [true, true]);
        assert_eq!(check("#m li.a", &mut atoms), [true, false]);
        assert_eq!(check("main > li", &mut atoms), [false, false]);
        assert_eq!(check(".list > li:last-child", &mut atoms), [false, true]);
        assert_eq!(check("[data-k~=y]", &mut atoms), [false, true]);
        assert_eq!(check("li:disabled", &mut atoms), [false, true]);
        assert_eq!(check(":root li:first-child", &mut atoms), [true, false]);
    }

    #[test]
    fn reads_positions() {
        let ab = |s: &str| an_plus_b(&tokenize(s));
        for (src, want) in [
            ("odd", (2, 1)),
            ("EVEN", (2, 0)),
            ("3", (0, 3)),
            ("+3", (0, 3)),
            ("-2", (0, -2)),
            ("n", (1, 0)),
            ("-n+3", (-1, 3)),
            ("2n+1", (2, 1)),
            ("2n + 1", (2, 1)),
            ("2n-1", (2, -1)),
            ("2n - 1", (2, -1)),
            ("+n", (1, 0)),
            ("-3n", (-3, 0)),
            ("10n+0", (10, 0)),
        ] {
            assert_eq!(ab(src), Some(want), "{src}");
        }
        for bad in [
            "", "2n+", "n2", "1.5", "2m+1", "odd 1", "2n+1n", "+ 3", "- n + 3", "3 2",
        ] {
            assert_eq!(ab(bad), None, "{bad}");
        }
    }

    /// Positions remembered over a pass are the ones counted afresh, whatever order elements are asked about
    /// in: siblings in turn (as the cascade goes), backwards, or jumping about, in lists nested in each other.
    #[test]
    fn remembered_positions_are_counted_ones() {
        let mut atoms = Atoms::default();
        let mut html = String::from("<div>");
        let mut seed = 7u32;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed
        };
        for i in 0..60 {
            html.push_str(match next() % 5 {
                0 => "<p>x</p>",
                1 => "text",
                2 => "<ul><li>a</li><b>b</b><li>c</li></ul>",
                _ => "<li>y</li>",
            });
            if i % 17 == 0 {
                html.push_str("<section><li>1</li><li>2</li>t<p>3</p><li>4</li></section>");
            }
        }
        html.push_str("</div>");
        let m = parse(SourceId(0), &html, &mut atoms);
        let t = &m.tree;
        let els: Vec<_> = t.descendants(t.root()).filter(|&n| t.element(n).is_some()).collect();
        let sels: Vec<Selector> = [
            ":nth-child(odd)",
            ":nth-child(3n+2)",
            ":nth-last-child(-n+4)",
            ":nth-of-type(2n)",
            ":nth-last-of-type(3)",
            ":first-of-type",
            ":last-of-type",
            ":only-of-type",
        ]
        .iter()
        .map(|s| sel(s, &mut atoms).unwrap().remove(0))
        .collect();
        let fresh = |atoms: &mut Atoms, n| -> Vec<bool> {
            sels.iter().map(|s| matches(s, t, n, &MatchAtoms::new(atoms))).collect()
        };
        let want: Vec<Vec<bool>> = els.iter().map(|&n| fresh(&mut atoms, n)).collect();
        let mut orders: Vec<Vec<usize>> = vec![(0..els.len()).collect(), (0..els.len()).rev().collect()];
        let mut jumpy: Vec<usize> = (0..els.len()).collect();
        for i in (1..jumpy.len()).rev() {
            jumpy.swap(i, next() as usize % (i + 1));
        }
        orders.push(jumpy);
        for order in orders {
            let ma = MatchAtoms::new(&mut atoms);
            for &i in &order {
                let got: Vec<bool> = sels.iter().map(|s| matches(s, t, els[i], &ma)).collect();
                assert_eq!(got, want[i], "element {i}");
            }
        }
    }

    #[test]
    fn counts_siblings() {
        let mut atoms = Atoms::default();
        let html = "<ul><li>1</li><p>a</p><li>2</li>text<li>3</li><p>b</p><li>4</li><li>5</li></ul>";
        let m = parse(SourceId(0), html, &mut atoms);
        let ma = MatchAtoms::new(&mut atoms);
        let t = &m.tree;
        let kids: Vec<_> = t
            .descendants(t.root())
            .filter(|&n| t.element(n).is_some_and(|e| matches!(atoms.name(e.tag), "li" | "p")))
            .collect();
        assert_eq!(kids.len(), 7);
        let check = |s: &str, atoms: &mut Atoms| -> String {
            let sel = &sel(s, atoms).unwrap()[0];
            kids.iter()
                .map(|&n| if matches(sel, t, n, &ma) { '1' } else { '.' })
                .collect()
        };
        // In order: li p li li p li li; text between doesn't count.
        assert_eq!(check(":nth-child(odd)", &mut atoms), "1.1.1.1");
        assert_eq!(check(":nth-child(even)", &mut atoms), ".1.1.1.");
        assert_eq!(check(":nth-child(3)", &mut atoms), "..1....");
        assert_eq!(check(":nth-child(-n+3)", &mut atoms), "111....");
        assert_eq!(check(":nth-child(3n+1)", &mut atoms), "1..1..1");
        assert_eq!(check(":nth-child(n+5)", &mut atoms), "....111");
        assert_eq!(check(":nth-child(0)", &mut atoms), ".......");
        assert_eq!(check(":nth-last-child(2)", &mut atoms), ".....1.");
        assert_eq!(check("li:nth-of-type(2)", &mut atoms), "..1....");
        assert_eq!(check("li:nth-of-type(odd)", &mut atoms), "1..1..1");
        assert_eq!(check(":nth-last-of-type(1)", &mut atoms), "....1.1");
        assert_eq!(check(":first-of-type", &mut atoms), "11.....");
        assert_eq!(check(":last-of-type", &mut atoms), "....1.1");
        assert_eq!(check(":only-of-type", &mut atoms), ".......");
        // Each is a class's worth of specificity.
        assert_eq!(
            sel("li:nth-child(2n)", &mut atoms).unwrap()[0].specificity,
            (1 << 10) | 1
        );
    }
}
