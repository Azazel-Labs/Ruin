use super::*;
use crate::style::token::tokenize;

fn sel(css: &str, atoms: &mut Atoms) -> Result<Vec<Selector>, SelectorError> {
    parse_list(&tokenize(css), atoms)
}

/// Each selector's compounds from its subject out, by their tags.
fn tags(s: &Selector, atoms: &mut Atoms) -> Vec<String> {
    let names = [
        "ruin-check",
        "ruin-arrow",
        "ruin-picker",
        "ruin-track",
        "ruin-fill",
        "ruin-thumb",
        "input",
        "select",
    ];
    let known = names.map(|n| (atoms.intern(n), n));
    (s.parts.iter())
        .map(|(c, _)| {
            c.tag
                .map_or("*", |t| known.iter().find(|k| k.0 == t).expect("a known tag").1)
                .to_owned()
        })
        .collect()
}

#[test]
fn a_part_is_an_element_in_its_control() {
    let mut a = Atoms::default();
    for (css, path) in [
        ("input::checkmark", &["ruin-check", "input"][..]),
        ("::CheckMark", &["ruin-check", "*"]),
        ("select::picker-icon", &["ruin-arrow", "select"]),
        ("select::picker( select )", &["ruin-picker", "select"]),
        ("input::-ruin-slider-track", &["ruin-track", "input"]),
        ("input::-ruin-slider-fill", &["ruin-fill", "ruin-track", "input"]),
        ("input::-ruin-slider-thumb", &["ruin-thumb", "ruin-track", "input"]),
    ] {
        let one = &sel(css, &mut a).unwrap()[0];
        assert_eq!(tags(one, &mut a), path, "{css}");
        assert_eq!(one.element, PseudoElement::ControlPart, "{css}");
        for (_, how) in &one.parts[..one.parts.len() - 1] {
            assert_eq!(*how, Combinator::Child, "{css}");
        }
    }
}

#[test]
fn it_is_as_specific_as_it_is_written() {
    let mut a = Atoms::default();
    let one = &sel("#a > input.b:checked::checkmark", &mut a).unwrap()[0];
    assert_eq!(one.specificity, (1 << 20) | (2 << 10) | 2);
    assert_eq!(one.parts[1].1, Combinator::Child);
    assert_eq!(sel("::checkmark", &mut a).unwrap()[0].specificity, 1);
}

#[test]
fn a_thumb_is_a_sliders_or_a_switchs() {
    let mut a = Atoms::default();
    let both = sel("a, input:hover::-ruin-slider-thumb", &mut a).unwrap();
    assert_eq!(both.len(), 3);
    assert_eq!(tags(&both[2], &mut a), ["ruin-check", "input"]);
    assert_eq!(both[2].parts[1].0.attrs.len(), 1);
    assert_eq!(both[1].specificity, both[2].specificity);
    // A checkbox's mark isn't a switch's thumb.
    let mark = &sel("input::checkmark", &mut a).unwrap()[0];
    assert!(matches!(mark.parts[1].0.logical[..], [Logical::Not(_)]));
}

#[test]
fn what_it_does_not_take_says_what_to_write() {
    let mut a = Atoms::default();
    for (css, help) in [
        ("input::slider-thumb", "::-ruin-slider-thumb"),
        ("input::-webkit-slider-thumb", "::-ruin-slider-thumb"),
        ("select::picker(color)", "::picker(select)"),
    ] {
        let e = sel(css, &mut a).unwrap_err();
        assert!(e.help.as_deref().is_some_and(|h| h.contains(help)), "{css}: {e:?}");
    }
    for css in [
        "input::checkmark.big",
        "input::checkmark > b",
        "input::checkmark b",
        "input::checkmark::checkmark",
        "input::checkmark::placeholder",
        "input::checkmark::view-transition",
        "input::checkmark:hovered",
        "input::checkmark::before:hover",
    ] {
        assert!(sel(css, &mut a).is_err(), "{css}");
    }
    assert!(sel(":not(input::checkmark)", &mut a).is_err());
    assert!(sel("form:has(input::-ruin-slider-thumb)", &mut a).is_err());
}

#[test]
fn a_part_has_states_and_pseudo_elements() {
    let mut a = Atoms::default();
    let one = &sel("#a input:checked::checkmark:hover:not(:active)::before", &mut a).unwrap()[0];
    assert_eq!(tags(one, &mut a), ["ruin-check", "input", "*"]);
    assert_eq!(one.element, PseudoElement::Before);
    assert_eq!(one.specificity, (1 << 20) | (3 << 10) | 3);
    // The part is hovered, and the control is checked.
    assert_eq!(one.subject().pseudos, [Pseudo::Hover]);
    assert!(matches!(one.subject().logical[..], [Logical::Not(_)]));
    assert_eq!(one.parts[1].0.pseudos, [Pseudo::Checked]);
    // Both thumbs have it.
    for one in sel("::-ruin-slider-thumb:hover", &mut a).unwrap() {
        assert_eq!(one.element, PseudoElement::ControlPart);
        assert_eq!(one.subject().pseudos, [Pseudo::Hover]);
    }
}

#[test]
fn a_place_among_siblings_is_never_a_parts() {
    let mut a = Atoms::default();
    for css in [
        "a, ::checkmark:first-child",
        "a, ::checkmark:nth-child(2)",
        "a, ::checkmark:empty",
    ] {
        let mut said = Vec::new();
        let list = parse_list_reported(&tokenize(css), &mut a, &mut said).unwrap();
        assert!(list[1].subject().impossible, "{css}");
        assert_eq!(said.len(), 1, "{css}");
    }
}
