use super::*;

fn of(text: &str, form: Form) -> Category {
    let mut c = text.chars();
    category(std::array::from_fn(|_| c.next()), form, false)
}

#[test]
fn the_tables_are_in_order() {
    for table in [INFIX, PREFIX, POSTFIX] {
        assert!(table.iter().all(|r| r.0 <= r.1));
        assert!(table.windows(2).all(|w| w[0].1 < w[1].0));
    }
    assert!(INLINE_AXIS.windows(2).all(|w| w[0].1 < w[1].0));
    let count = |t: &[(u16, u16, Category)]| t.iter().map(|r| usize::from(r.1 - r.0) + 1).sum::<usize>();
    assert_eq!([count(INFIX), count(PREFIX), count(POSTFIX)], [496, 137, 92]);
}

#[test]
fn an_operator_is_what_its_place_makes_it() {
    // A minus between two things is spaced; before one it isn't.
    assert_eq!(of("-", Form::Infix), B);
    assert_eq!(of("-", Form::Prefix), D);
    assert_eq!(of("(", Form::Prefix), F);
    assert_eq!(of(")", Form::Postfix), G);
    assert_eq!(of("\u{2211}", Form::Prefix), J);
    assert_eq!(of("\u{222b}", Form::Prefix), H);
    assert_eq!(of(",", Form::Infix), M);
    assert_eq!(of("=", Form::Infix), Default);
}

#[test]
fn one_in_a_form_it_doesnt_have_is_as_in_another() {
    // An opening bracket in the middle of a row is still a bracket.
    assert_eq!(of("(", Form::Infix), F);
    assert_eq!(of("\u{2211}", Form::Postfix), J);
    // Unless its form is said.
    assert_eq!(category([Some('('), None, None], Form::Infix, true), Default);
    // A bar between two things is a relation.
    assert_eq!(of("|", Form::Infix), Default);
}

#[test]
fn operators_of_two_characters() {
    assert_eq!(of("&&", Form::Infix), B);
    assert_eq!(of("!=", Form::Infix), Default);
    assert_eq!(of("abc", Form::Infix), Default);
    assert_eq!(of("", Form::Infix), Default);
    // One struck through is as it is without the stroke.
    assert_eq!(of("\u{2192}\u{338}", Form::Infix), A);
}

#[test]
fn entries_say_spaces_and_properties() {
    let sum = J.entry();
    assert!(sum.largeop && sum.movablelimits && sum.symmetric && !sum.stretchy);
    let paren = F.entry();
    assert!(paren.stretchy && paren.symmetric && paren.lspace == 0.0 && paren.rspace == 0.0);
    assert_eq!(Default.entry().lspace, 5.0 / 18.0);
    assert_eq!((M.entry().lspace, M.entry().rspace), (0.0, 3.0 / 18.0));
}

#[test]
fn arrows_go_along_the_line_and_brackets_up_and_down() {
    assert!(inline_axis('\u{2192}') && inline_axis('\u{23de}') && inline_axis('^'));
    assert!(!inline_axis('(') && !inline_axis('\u{2191}') && !inline_axis('|'));
}
