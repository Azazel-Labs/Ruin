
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
    assert!(!is("::-webkit-scrollbar-button:end", button) && !is("::-webkit-scrollbar-button:double-button", button));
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
