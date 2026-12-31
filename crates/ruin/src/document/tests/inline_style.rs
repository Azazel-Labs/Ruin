use super::*;
use crate::Change;

#[test]
fn a_property_set_on_an_element_matches_a_fresh_frame() {
    let mut doc = Document::from_html(
        "styles",
        r#"
        <style>
            .bar { height: 10px; background: red; margin: 1px; width: calc(var(--share, 10) * 1px) }
            .bar[style] + p { color: blue }
            #far { transition: opacity 1s }
        </style>
        <div class="bar" id="bar"><span>bar</span></div><p>after</p>
        <div id="far" style="opacity: 0.5; color: red">far</div>
    "#,
    );
    let (bar, far) = (doc.element_by_id("bar").unwrap(), doc.element_by_id("far").unwrap());
    step(&mut doc, |_| {});
    for (node, property, value) in [
        (bar, "width", Some("40px")),
        (bar, "background", Some("linear-gradient(red, blue)")),
        (bar, "width", Some("80px")),
        (bar, "margin-left", Some("7px")),
        (bar, "margin", Some("3px")),
        (bar, "margin-left", Some("9px")),
        (bar, "transform", Some("translateX(4px)")),
        (bar, "width", None),
        (bar, "--share", Some("33")),
        (bar, "--share", Some("44")),
        (bar, "display", Some("none")),
        (bar, "display", Some("")),
        (far, "color", Some("green")),
        (far, "font-size", Some("30px")),
    ] {
        step(&mut doc, |d| {
            assert_eq!(
                d.set_style(node, property, value),
                Change::Changed,
                "{property}: {value:?}"
            );
        });
        // The same again is nothing to do.
        assert_eq!(
            doc.set_style(node, property, value),
            Change::Unchanged,
            "{property}: {value:?}"
        );
        assert!(matches!(doc.update(viewport()), Damage::None));
    }
    assert_eq!(
        doc.attr(bar, "style"),
        Some(
            "background: linear-gradient(red, blue); margin: 3px; margin-left: 9px; transform: translateX(4px); --share: 44"
        )
    );
    for property in ["background", "margin", "transform", "--share"] {
        step(&mut doc, |d| {
            assert_eq!(d.set_style(bar, property, None), Change::Changed);
        });
    }
    assert_eq!(doc.attr(bar, "style"), None);
}

#[test]
fn a_style_that_is_not_one_is_refused_and_says_why() {
    let mut doc = Document::from_html("styles", "<div id='a' style='width: 5px'>text</div>");
    let node = doc.element_by_id("a").unwrap();
    let text = doc.tree().children(node).next().unwrap();
    step(&mut doc, |_| {});
    let why = |r: Change<StyleError>| match r {
        Change::Failed(StyleError::Invalid(why)) => why,
        other => panic!("{other:?}"),
    };
    let typo = why(doc.set_style(node, "widht", Some("4px")));
    assert!(
        typo.contains("widht") && typo.contains("did you mean `width`"),
        "{typo}"
    );
    let two = why(doc.set_style(node, "width", Some("4px; color: red")));
    assert!(two.contains("more than one"), "{two}");
    why(doc.set_style(node, "width", Some("wide")));
    assert_eq!(doc.attr(node, "style"), Some("width: 5px"));
    assert!(matches!(doc.update(viewport()), Damage::None));
    assert!(doc.diagnostics().is_empty());

    assert_eq!(
        doc.set_style(text, "width", Some("4px")),
        Change::Failed(StyleError::NotAnElement)
    );
    doc.remove(node).unwrap();
    assert_eq!(
        doc.set_style(node, "width", Some("4px")),
        Change::Failed(StyleError::StaleNode)
    );
}
