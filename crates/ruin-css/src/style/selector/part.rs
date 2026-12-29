//! The boxes a scroll container has beside it (`::scroll-button()`, `::scroll-marker-group`) and the markers in
//! that group (`::scroll-marker`): which one a selector names, and what it asks of that box's own state, as
//! `::scroll-button(right):not(:disabled):hover` does.

use super::*;

/// What a selector asks of its pseudo-element's own state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PartTest {
    /// It's in this state, for any user.
    Is(ElementState),
    /// It isn't: `:enabled`.
    IsNot(ElementState),
    /// One of the users in the mask has it in this state: `:hover-by(2)`.
    By(ElementState, u8),
    /// One of these compounds matches: `:is()` and `:where()`.
    Any(Vec<Vec<PartTest>>),
    /// None does: `:not()`.
    None(Vec<Vec<PartTest>>),
}

impl PartTest {
    /// Whether box `node` meets it; one that isn't made yet is in no state.
    pub(crate) fn holds(&self, tree: &Tree, node: Option<NodeId>) -> bool {
        let n = node.and_then(|n| tree.get(n));
        let any = |of: &[Vec<PartTest>]| of.iter().any(|all| all.iter().all(|t| t.holds(tree, node)));
        match self {
            Self::Is(s) => n.is_some_and(|n| n.state.contains(*s)),
            Self::IsNot(s) => !n.is_some_and(|n| n.state.contains(*s)),
            Self::By(s, users) => n.is_some_and(|n| n.users.get(*s) & users != 0),
            Self::Any(of) => any(of),
            Self::None(of) => !any(of),
        }
    }
}

/// The states a selector can ask of these boxes.
const STATES: &[(&str, ElementState)] = &[
    ("hover", ElementState::HOVER),
    ("active", ElementState::ACTIVE),
    ("focus", ElementState::FOCUS),
    ("focus-visible", ElementState::FOCUS_VISIBLE),
    ("focus-within", ElementState::FOCUS_WITHIN),
    ("disabled", ElementState::DISABLED),
    ("target-current", ElementState::TARGET_CURRENT),
    ("target-before", ElementState::TARGET_BEFORE),
    ("target-after", ElementState::TARGET_AFTER),
];

/// The pseudo-element written `:name`, or with two colons `::name`: [`button`] reads the ones with arguments.
pub(super) fn named(name: &str, double: bool) -> Option<PseudoElement> {
    use PseudoElement::*;
    // The first two have one-colon spellings from before there were two.
    const NAMES: [(&str, PseudoElement); 8] = [
        ("before", Before),
        ("after", After),
        ("marker", Marker),
        ("selection", Selection),
        ("placeholder", Placeholder),
        ("backdrop", Backdrop),
        ("scroll-marker", ScrollMarker),
        ("scroll-marker-group", ScrollMarkerGroup),
    ];
    let names = &NAMES[..if double { NAMES.len() } else { 2 }];
    names
        .iter()
        .find(|(n, _)| crate::style::token::name_eq(name, n))
        .map(|&(_, e)| e)
}

impl PseudoElement {
    /// Every one, in the order they're declared, for a test that each is handled.
    pub const ALL: &'static [PseudoElement] = &[
        Self::None,
        Self::Before,
        Self::After,
        Self::Marker,
        Self::BeforeMarker,
        Self::AfterMarker,
        Self::Selection,
        Self::Placeholder,
        Self::ScrollMarkerGroup,
        Self::ScrollMarker,
        Self::ScrollButtonUp,
        Self::ScrollButtonRight,
        Self::ScrollButtonDown,
        Self::ScrollButtonLeft,
        Self::ScrollButtonBlockStart,
        Self::ScrollButtonInlineStart,
        Self::ScrollButtonInlineEnd,
        Self::ScrollButtonBlockEnd,
        Self::ScrollButtons,
        Self::ControlPart,
        Self::Backdrop,
    ];

    /// The four buttons a scroll container can have, in box order.
    pub const SCROLL_BUTTONS: [PseudoElement; 4] = [
        Self::ScrollButtonBlockStart,
        Self::ScrollButtonInlineStart,
        Self::ScrollButtonInlineEnd,
        Self::ScrollButtonBlockEnd,
    ];

    /// Whether it's a box with a state of its own, which selectors can test after it.
    pub fn has_state(self) -> bool {
        (Self::ScrollMarkerGroup as u32..=Self::ScrollButtons as u32).contains(&(self as u32))
    }

    /// The scroll button that is slot `slot` of the four, in box order.
    pub fn scroll_button(slot: usize) -> PseudoElement {
        Self::SCROLL_BUTTONS[slot]
    }

    /// The kinds of rule that are for this pseudo-element: `::scroll-button(*)`'s are for each of the four.
    pub(crate) fn kinds(self) -> &'static [u32] {
        const EACH: [u32; 4] = [14, 15, 16, 17];
        const OWN: [u32; 18] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17];
        match self {
            Self::ScrollButtons => &EACH,
            one => std::slice::from_ref(&OWN[one as usize]),
        }
    }
}

/// Parses `scroll-button(<side>)`, whose function token is at `at`. Returns the pseudo-element and what's after it.
pub(super) fn button(toks: &[Token<'_>], at: usize) -> Result<(PseudoElement, usize), SelectorError> {
    let close = logical::close(toks, at)?;
    let span = toks[at].span;
    let mut args = toks[at + 1..close].iter().filter(|t| t.tok != Tok::Whitespace);
    let found = match (args.next().map(|t| t.tok), args.next()) {
        (Some(Tok::Delim('*')), None) => Some(PseudoElement::ScrollButtons),
        (Some(Tok::Ident(name)), None) => match lowercase(name).as_str() {
            "up" => Some(PseudoElement::ScrollButtonUp),
            "right" => Some(PseudoElement::ScrollButtonRight),
            "down" => Some(PseudoElement::ScrollButtonDown),
            "left" => Some(PseudoElement::ScrollButtonLeft),
            "block-start" => Some(PseudoElement::ScrollButtonBlockStart),
            "inline-start" => Some(PseudoElement::ScrollButtonInlineStart),
            "inline-end" => Some(PseudoElement::ScrollButtonInlineEnd),
            "block-end" => Some(PseudoElement::ScrollButtonBlockEnd),
            "prev" | "next" => {
                return Err(err(
                    span,
                    "`::scroll-button(prev)` and `(next)` aren't supported: which button they are depends on the layout",
                    Some("name the side: `::scroll-button(left)` and `::scroll-button(right)`, or `up` and `down`"),
                ));
            }
            _ => None,
        },
        _ => None,
    };
    found.map(|e| (e, close + 1)).ok_or_else(|| {
        err(
            span,
            "`::scroll-button()` takes `*` or one side",
            Some("one of `up`, `right`, `down`, `left`, `block-start`, `block-end`, `inline-start` and `inline-end`"),
        )
    })
}

/// Parses the pseudo-class at `i` (its colon), after a pseudo-element with states. Returns the test, what it adds to
/// the specificity (in classes) and what's after it.
pub(super) fn test(toks: &[Token<'_>], i: usize) -> Result<(PartTest, u32, usize), SelectorError> {
    let unknown = |span, name: &str| {
        err(
            span,
            format!("`:{name}` can't be tested of a scroll button or marker"),
            Some(
                "they have :hover, :active, :focus, :focus-visible, :focus-within, :disabled, :enabled, :target-current, :target-before and :target-after, inside :not(), :is() and :where() too",
            ),
        )
    };
    let Some(t) = toks.get(i + 1) else {
        return Err(err(toks[i].span, "`:` must be followed by a pseudo-class", None));
    };
    match t.tok {
        Tok::Ident(name) => {
            let name = lowercase(name);
            if name.as_str() == "enabled" {
                return Ok((PartTest::IsNot(ElementState::DISABLED), 1, i + 2));
            }
            match STATES.iter().find(|(n, _)| *n == name.as_str()) {
                Some(&(_, state)) => Ok((PartTest::Is(state), 1, i + 2)),
                None => Err(unknown(t.span, &name)),
            }
        }
        Tok::Function(name) => {
            let name = lowercase(name);
            let close = logical::close(toks, i + 1)?;
            let args = &toks[i + 2..close];
            if let Some(&(_, state)) = PSEUDOS_BY.iter().find(|(p, _)| *p == name.as_str()) {
                let mut of = args.iter().filter(|t| t.tok != Tok::Whitespace);
                let user = match (of.next().map(|t| t.tok), of.next()) {
                    (Some(Tok::Number(v)), None) if v.fract() == 0.0 => v as i32,
                    _ => 0,
                };
                if !(1..=i32::from(USERS)).contains(&user) {
                    return Err(err(
                        t.span,
                        format!("`:{name}()` takes a user, from 1 to {USERS}"),
                        None,
                    ));
                }
                return Ok((PartTest::By(state, 1 << (user - 1)), 1, close + 1));
            }
            if !matches!(name.as_str(), "not" | "is" | "where") {
                return Err(unknown(t.span, &name));
            }
            let (mut any, mut most) = (Vec::new(), 0);
            for item in logical::items(args) {
                let item = trim_ws(item);
                let (mut all, mut count, mut at) = (Vec::new(), 0, 0);
                while at < item.len() {
                    if item[at].tok != Tok::Colon {
                        return Err(err(
                            item[at].span,
                            "only states can be tested of a scroll button or marker",
                            Some("test the element before the pseudo-element: `.menu:not(.open)::scroll-button(*)`"),
                        ));
                    }
                    let (test, classes, next) = test(item, at)?;
                    all.push(test);
                    count += classes;
                    at = next;
                }
                if all.is_empty() {
                    return Err(err(t.span, format!("`:{name}()` needs a state"), None));
                }
                most = most.max(count);
                any.push(all);
            }
            Ok(match name.as_str() {
                "not" => (PartTest::None(any), most, close + 1),
                "is" => (PartTest::Any(any), most, close + 1),
                _ => (PartTest::Any(any), 0, close + 1),
            })
        }
        _ => Err(err(toks[i].span, "`:` must be followed by a pseudo-class", None)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pseudo_element_is_in_the_list_of_them() {
        for (at, one) in PseudoElement::ALL.iter().enumerate() {
            assert_eq!(*one as usize, at);
            // A new one goes in `ALL` too, which the C API's test goes by.
            match one {
                PseudoElement::None
                | PseudoElement::Before
                | PseudoElement::After
                | PseudoElement::Marker
                | PseudoElement::BeforeMarker
                | PseudoElement::AfterMarker
                | PseudoElement::Selection
                | PseudoElement::Placeholder
                | PseudoElement::ScrollMarkerGroup
                | PseudoElement::ScrollMarker
                | PseudoElement::ScrollButtonUp
                | PseudoElement::ScrollButtonRight
                | PseudoElement::ScrollButtonDown
                | PseudoElement::ScrollButtonLeft
                | PseudoElement::ScrollButtonBlockStart
                | PseudoElement::ScrollButtonInlineStart
                | PseudoElement::ScrollButtonInlineEnd
                | PseudoElement::ScrollButtonBlockEnd
                | PseudoElement::ScrollButtons
                | PseudoElement::ControlPart
                | PseudoElement::Backdrop => {}
            }
        }
        assert_eq!(PseudoElement::ALL.len(), 21);
    }
}
