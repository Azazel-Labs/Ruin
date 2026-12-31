//! Selectors that no standard has but pages of the web's count on: `::-webkit-scrollbar` and the parts of a scroll bar.
//! Only a sheet on such a page ([`Place::on_web`](crate::style::sheet::Place::on_web)) may have them: another is told what
//! to write instead. More of the kind go here too.

use super::*;

/// A part of a scroll bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BarPart {
    /// `::-webkit-scrollbar`: the whole bar, under the others.
    Bar,
    /// `::-webkit-scrollbar-track`: what the thumb goes along, between the buttons.
    Track,
    /// `::-webkit-scrollbar-track-piece`: the track on one side of the thumb.
    Piece,
    /// `::-webkit-scrollbar-thumb`.
    Thumb,
    /// `::-webkit-scrollbar-button`: one at each end.
    Button,
    /// `::-webkit-scrollbar-corner`: where two bars meet.
    Corner,
}

const PARTS: &[(&str, BarPart)] = &[
    ("-webkit-scrollbar", BarPart::Bar),
    ("-webkit-scrollbar-track", BarPart::Track),
    ("-webkit-scrollbar-track-piece", BarPart::Piece),
    ("-webkit-scrollbar-thumb", BarPart::Thumb),
    ("-webkit-scrollbar-button", BarPart::Button),
    ("-webkit-scrollbar-corner", BarPart::Corner),
];

/// The box in a window's corner that resizes it by dragging. Ruin draws none.
const RESIZER: &str = "-webkit-resizer";

/// What can be asked of a part besides `:hover`, `:active`, `:enabled` and `:disabled`, each kept by its name.
const TESTS: [&str; 8] = [
    "vertical",
    "horizontal",
    "start",
    "end",
    "increment",
    "decrement",
    "single-button",
    "double-button",
];

/// Those that Ruin never knows the answer to, or doesn't look for: a rule that asks isn't used.
const UNKNOWN: [&str; 3] = ["no-button", "corner-present", "window-inactive"];

/// One part of one scroll bar, as a selector's tests ask about it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Bar {
    pub part: BarPart,
    pub vertical: bool,
    /// Whether it's before the thumb, or after: only a button or a piece of the track is.
    pub start: Option<bool>,
    pub hover: bool,
    pub active: bool,
}

impl Bar {
    /// Whether it's what `selector`, one of a scroll bar's, is for.
    pub fn is(&self, selector: &Selector, atoms: &Atoms) -> bool {
        selector.part.iter().all(|t| self.holds(t, atoms))
    }

    fn holds(&self, test: &PartTest, atoms: &Atoms) -> bool {
        let any = |of: &[Vec<PartTest>]| of.iter().any(|all| all.iter().all(|t| self.holds(t, atoms)));
        // A part with nothing in reach to scroll isn't drawn, so what is, is enabled.
        let is =
            |s: ElementState| (s == ElementState::HOVER && self.hover) || (s == ElementState::ACTIVE && self.active);
        match test {
            PartTest::Is(s) => is(*s),
            PartTest::IsNot(s) => !is(*s),
            PartTest::By(..) => false,
            PartTest::Any(of) => any(of),
            PartTest::None(of) => !any(of),
            PartTest::Named(name) => match atoms.name(*name) {
                "vertical" => self.vertical,
                "horizontal" => !self.vertical,
                "start" | "decrement" => self.start == Some(true),
                "end" | "increment" => self.start == Some(false),
                "single-button" => self.part == BarPart::Button,
                "double-button" => false,
                part => PARTS.iter().any(|&(n, p)| n == part && p == self.part),
            },
        }
    }
}

/// Where the first of these is that the selector `toks` ends in, outside of any parentheses: its first colon.
fn named_at(toks: &[Token<'_>]) -> Option<usize> {
    let mut depth = 0i32;
    for (i, t) in toks.iter().enumerate() {
        match t.tok {
            Tok::Function(_) | Tok::LParen => depth += 1,
            Tok::RParen => depth -= 1,
            Tok::Ident(n) if depth == 0 && i >= 2 && toks[i - 2..i].iter().all(|t| t.tok == Tok::Colon) => {
                let n = lowercase(n);
                if n.as_str() == RESIZER || PARTS.iter().any(|(p, _)| *p == n.as_str()) {
                    return Some(i - 2);
                }
            }
            _ => {}
        }
    }
    None
}

/// [`parse_list_reported`], for a sheet on one of the web's pages: `unused` gets what Ruin knows of but can't do, whose
/// selectors aren't in the list.
pub(crate) fn parse_list(
    toks: &[Token<'_>],
    atoms: &mut Atoms,
    warnings: &mut Vec<SelectorError>,
    unused: &mut Vec<SelectorError>,
) -> Result<Vec<Selector>, SelectorError> {
    let mut list = Vec::with_capacity(logical::items(toks).count());
    for item in logical::items(toks) {
        let item = trim_ws(item);
        let Some(at) = named_at(item) else {
            let (one, another) = parse_any(item, atoms, 0, warnings)?;
            list.push(one);
            list.extend(another);
            continue;
        };
        match part(item, at, atoms, warnings)? {
            Ok(selector) => {
                let page = of_page(&selector, atoms);
                list.push(selector);
                list.extend(page);
            }
            Err(why) => unused.push(why),
        }
    }
    Ok(list)
}

/// Whether [`parse_list`] may read `toks` otherwise than [`parse_list_reported`] does: most lists are for neither of them
/// to tell apart.
pub(crate) fn has_own(toks: &[Token<'_>]) -> bool {
    toks.iter()
        .any(|t| matches!(t.tok, Tok::Ident(n) if n.starts_with('-') && lowercase(n).starts_with("-webkit-")))
        && logical::items(toks).any(|item| named_at(item).is_some())
}

/// Whether `toks`, one selector with a part of a scroll bar, is one that Ruin can do on a page of the web's.
pub(crate) fn supported(toks: &[Token<'_>], atoms: &mut Atoms) -> bool {
    let (mut warnings, mut unused) = (Vec::new(), Vec::new());
    logical::items(toks).count() == 1
        && parse_list(toks, atoms, &mut warnings, &mut unused).is_ok()
        && warnings.is_empty()
        && unused.is_empty()
}

/// Parses a selector whose scroll bar part is at `at`; `Err` in `Ok` for one there's no use for.
fn part(
    toks: &[Token<'_>],
    at: usize,
    atoms: &mut Atoms,
    warnings: &mut Vec<SelectorError>,
) -> Result<Result<Selector, SelectorError>, SelectorError> {
    // What the part is of: any element, when nothing says.
    let mut of = toks[..at].to_vec();
    let alone = of
        .last()
        .is_none_or(|t| matches!(t.tok, Tok::Whitespace | Tok::Delim('>' | '+' | '~')));
    if alone {
        of.push(Token {
            tok: Tok::Delim('*'),
            span: toks[at].span,
            integer: None,
        });
    }
    let (mut selector, _) = parse_any(&of, atoms, 0, warnings)?;
    if selector.is_pseudo_element() {
        return Err(err(toks[at].span, "a pseudo-element has no scroll bars to style", None));
    }
    let name = &toks[at + 2];
    let Tok::Ident(written) = name.tok else {
        unreachable!("a name was found there")
    };
    let written = lowercase(written);
    let mut never = (written.as_str() == RESIZER).then(|| {
        err(
            name.span,
            "Ruin draws no box to resize an element by, so there's nothing for `::-webkit-resizer` to style",
            None,
        )
    });
    selector.element = PseudoElement::Scrollbar;
    selector.part.push(PartTest::Named(atoms.intern(&written)));
    let (mut classes, mut i) = (0, at + 3);
    while i < toks.len() {
        let (test, count, next) = test(toks, i, atoms, &mut never)?;
        selector.part.push(test);
        classes += count;
        i = next;
    }
    // Each kind of simple selector counts up to 1023, in ten bits of its own.
    let types = (selector.specificity & 1023) + 1;
    let own = ((selector.specificity >> 10) & 1023) + classes;
    selector.specificity = selector.specificity & (1023 << 20) | own.min(1023) << 10 | types.min(1023);
    Ok(match never {
        Some(why) => Err(why),
        None => Ok(selector),
    })
}

/// Parses the pseudo-class at `i` (its colon) after a part's name. Returns the test, what it adds to the specificity (in
/// classes) and what's after it. `never` gets why the rule is of no use, when it asks what Ruin has no answer to.
fn test(
    toks: &[Token<'_>],
    i: usize,
    atoms: &mut Atoms,
    never: &mut Option<SelectorError>,
) -> Result<(PartTest, u32, usize), SelectorError> {
    let t = toks.get(i + 1).filter(|_| toks[i].tok == Tok::Colon);
    match t.map(|t| (t.tok, t.span)) {
        Some((Tok::Ident(name), span)) => {
            let name = lowercase(name);
            let test = match name.as_str() {
                "hover" => PartTest::Is(ElementState::HOVER),
                "active" => PartTest::Is(ElementState::ACTIVE),
                "disabled" => PartTest::Is(ElementState::DISABLED),
                "enabled" => PartTest::IsNot(ElementState::DISABLED),
                n if TESTS.contains(&n) => PartTest::Named(atoms.intern(n)),
                n if UNKNOWN.contains(&n) => {
                    let why = || err(span, format!("Ruin can't tell whether a scroll bar is `:{n}`"), None);
                    never.get_or_insert_with(why);
                    PartTest::Any(Vec::new())
                }
                n => {
                    return Err(err(
                        span,
                        format!("`:{n}` can't be tested of a scroll bar"),
                        Some(
                            "its parts have :hover, :active, :enabled, :disabled, :vertical, :horizontal, :start, :end, :increment and :decrement",
                        ),
                    ));
                }
            };
            Ok((test, 1, i + 2))
        }
        Some((Tok::Function(name), span)) => {
            let name = lowercase(name);
            if !matches!(name.as_str(), "not" | "is" | "where") {
                return Err(err(span, format!("`:{name}()` can't be tested of a scroll bar"), None));
            }
            let close = logical::close(toks, i + 1)?;
            let (mut any, mut most) = (Vec::new(), 0);
            for item in logical::items(&toks[i + 2..close]) {
                let item = trim_ws(item);
                let (mut all, mut count, mut at) = (Vec::new(), 0, 0);
                while at < item.len() {
                    let (one, classes, next) = test(item, at, atoms, never)?;
                    all.push(one);
                    count += classes;
                    at = next;
                }
                if all.is_empty() {
                    return Err(err(span, format!("`:{name}()` needs a state"), None));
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
        _ => Err(err(
            toks[i].span,
            "only what's asked of a scroll bar's part can follow its name",
            Some("put the element before it: `.list::-webkit-scrollbar-thumb:hover`"),
        )),
    }
}

/// `selector`, of a part of the scroll bars of `body`, as one of the page's own, when it may be: the root element scrolls
/// the page, and browsers have `body` style its bars. `body.dark` is `html:has(> body.dark)`, as specific as it was.
fn of_page(selector: &Selector, atoms: &mut Atoms) -> Option<Selector> {
    let (subject, how) = &selector.parts[0];
    let body = atoms.intern("body");
    let named = subject.tag == Some(body);
    let tells = !subject.classes.is_empty() || subject.id.is_some() || !subject.attrs.is_empty();
    if !(named || subject.tag.is_none() && tells) || subject.impossible {
        return None;
    }
    // `body`'s one ancestor is the root element.
    let mut root = match &selector.parts[1..] {
        [] => Compound::default(),
        [(root, _)] if matches!(how, Combinator::Child | Combinator::Descendant) => root.clone(),
        _ => return None,
    };
    let html = atoms.intern("html");
    if root.tag.is_some_and(|t| t != html) {
        return None;
    }
    root.tag = Some(html);
    // Nothing else about `body` to ask: a page has one.
    let plain = Compound {
        tag: Some(body),
        ..Compound::default()
    };
    if *subject != plain {
        let mut subject = subject.clone();
        subject.tag = Some(body);
        let scope = Compound {
            pseudos: vec![Pseudo::Scope],
            ..Compound::default()
        };
        root.has.push(Has(vec![Selector {
            parts: vec![(subject, Combinator::Child), (scope, Combinator::Descendant)],
            specificity: 0,
            element: PseudoElement::None,
            part: Vec::new(),
        }]));
    }
    Some(Selector {
        parts: vec![(root, Combinator::Descendant)],
        ..selector.clone()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::token::tokenize;

    fn parse(css: &str, atoms: &mut Atoms) -> (Result<Vec<Selector>, String>, Vec<String>) {
        let (mut warnings, mut unused) = (Vec::new(), Vec::new());
        let list = parse_list(&tokenize(css), atoms, &mut warnings, &mut unused);
        assert!(warnings.is_empty(), "{warnings:?}");
        (
            list.map_err(|e| e.message),
            unused.into_iter().map(|e| e.message).collect(),
        )
    }

    #[test]
    fn a_part_is_told_by_its_name_and_states() {
        let mut atoms = Atoms::default();
        let mut is = |css: &str, bar: Bar| {
            let list = parse(css, &mut atoms).0.unwrap();
            bar.is(&list[0], &atoms)
        };
        let thumb = Bar {
            part: BarPart::Thumb,
            vertical: true,
            start: None,
            hover: false,
            active: false,
        };
        let hovered = Bar { hover: true, ..thumb };
        assert!(is("::-webkit-scrollbar-thumb", thumb) && is("::-WebKit-Scrollbar-Thumb:vertical", thumb));
        assert!(!is("::-webkit-scrollbar", thumb) && !is("::-webkit-scrollbar-thumb:horizontal", thumb));
        assert!(!is("::-webkit-scrollbar-thumb:hover", thumb) && is("::-webkit-scrollbar-thumb:hover", hovered));
        assert!(is("::-webkit-scrollbar-thumb:not(:hover):enabled", thumb));
        assert!(is("::-webkit-scrollbar-thumb:is(:active, :vertical:hover)", hovered));
        let button = Bar {
            part: BarPart::Button,
            start: Some(true),
            ..thumb
        };
        assert!(is(
            "::-webkit-scrollbar-button:single-button:vertical:decrement",
            button
        ));
        assert!(is("::-webkit-scrollbar-button:start", button));
        assert!(
            !is("::-webkit-scrollbar-button:end", button) && !is("::-webkit-scrollbar-button:double-button", button)
        );
        assert!(!is("::-webkit-scrollbar-thumb:start", thumb) && !is("::-webkit-scrollbar-thumb:disabled", thumb));
    }

    #[test]
    fn it_is_as_specific_as_it_is_written() {
        let mut atoms = Atoms::default();
        let mut of = |css: &str| {
            let s = parse(css, &mut atoms).0.unwrap().remove(0).specificity;
            (s >> 20, (s >> 10) & 1023, s & 1023)
        };
        assert_eq!(of("::-webkit-scrollbar"), (0, 0, 1));
        assert_eq!(of("#a .b p::-webkit-scrollbar-thumb:hover:vertical"), (1, 3, 2));
        assert_eq!(of(".a ::-webkit-scrollbar-thumb:is(:hover, :active:end)"), (0, 3, 1));
        assert_eq!(of("::-webkit-scrollbar-thumb:where(:hover)"), (0, 0, 1));
    }

    #[test]
    fn what_there_is_no_answer_to_is_left_out_with_why() {
        let mut atoms = Atoms::default();
        let (list, unused) = parse(
            "a::-webkit-resizer, p, ::-webkit-scrollbar-button:no-button",
            &mut atoms,
        );
        assert_eq!((list.unwrap().len(), unused.len()), (1, 2));
        assert!(unused[1].contains("`:no-button`"), "{unused:?}");
        for wrong in [
            "::-webkit-scrollbar-thumb:focus",
            "::-webkit-scrollbar p",
            "p::before::-webkit-scrollbar",
            "::-webkit-scrollbar-thumb:not()",
            "::-webkit-scrollbar, ::nope",
        ] {
            assert!(parse(wrong, &mut atoms).0.is_err(), "{wrong}");
        }
        assert!(!has_own(&tokenize("a:is(::-webkit-scrollbar), p::-webkit-scrollbars")));
    }

    #[test]
    fn the_page_has_the_scroll_bars_of_its_body() {
        let mut atoms = Atoms::default();
        let mut of = |css: &str| parse(css, &mut atoms).0.unwrap();
        for page in ["body", "html body", ".dark > body", "body.dark", ".dark", "#app"] {
            let list = of(&format!("{page}::-webkit-scrollbar"));
            assert_eq!(list.len(), 2, "{page}");
            assert_eq!(list[0].specificity, list[1].specificity, "{page}");
            assert_eq!(list[1].parts.len(), 1);
        }
        assert!(of("body::-webkit-scrollbar")[1].subject().has.is_empty());
        for not in ["", "div", "html", "div > body", "p + body", ".a .b .c", "main.dark"] {
            assert_eq!(of(&format!("{not}::-webkit-scrollbar")).len(), 1, "{not}");
        }
    }
}
