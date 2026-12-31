use super::*;
use crate::Change;

#[test]
fn class_mutations_restyle_attribute_selectors_on_descendants() {
    let mut doc = Document::from_html(
        "classes.html",
        r#"
        <style>
            [class~="selected"] .label { color: red; width: 80px }
            [class] .label { padding: 5px }
            [class=""] .label { background: blue }
        </style>
        <div id="parent"><div class="label">label</div></div>
    "#,
    );
    let parent = doc.element_by_id("parent").unwrap();
    step(&mut doc, |_| {});
    for on in [true, false, true] {
        step(&mut doc, |d| {
            assert!(d.set_class(parent, "selected", on).changed());
        });
    }
}

#[test]
fn registered_classes_are_stable_case_sensitive_and_do_not_dirty_the_frame() {
    let mut doc = Document::from_html("classes", "<div id='a' class='selected'>text</div>");
    let node = doc.element_by_id("a").unwrap();
    step(&mut doc, |_| {});
    let class = doc.class("selected").unwrap();
    assert_eq!(doc.class("selected").unwrap(), class);
    assert_ne!(doc.class("Selected").unwrap(), class);
    assert_eq!(doc.class_name(class), Ok("selected"));
    assert_eq!(doc.has_class_id(node, class), Ok(true));
    assert_eq!(doc.set_class_id(node, class, true), Change::Unchanged);
    assert!(matches!(doc.update(viewport()), Damage::None));
    for name in ["", "two tokens", "a\tb", "a\nb", "a\rb", "a\u{c}b"] {
        assert_eq!(doc.class(name), Err(ClassError::InvalidName));
        assert!(!doc.set_class(node, name, true).changed());
    }
    for name in ["équipe", "日本語", "a\u{a0}b"] {
        let id = doc.class(name).unwrap();
        assert_eq!(doc.class_name(id), Ok(name));
    }
    assert!(matches!(doc.update(viewport()), Damage::None));
}

#[test]
fn class_handles_reject_other_documents_reloads_and_removed_nodes() {
    let mut doc = Document::from_html("classes", "<div id='a'>text</div>");
    let node = doc.element_by_id("a").unwrap();
    let text = doc.tree().children(node).next().unwrap();
    let class = doc.class("selected").unwrap();
    let mut other = Document::from_html("classes", "<div id='a'>text</div>");
    let other_node = other.element_by_id("a").unwrap();
    other.keep_state_from(&doc);
    step(&mut other, |_| {});
    assert_eq!(other.class_name(class), Err(ClassError::ForeignClass));
    assert_eq!(
        other.set_class_id(other_node, class, true),
        Change::Failed(ClassError::ForeignClass)
    );
    assert!(matches!(other.update(viewport()), Damage::None));
    assert_eq!(
        doc.set_class_id(text, class, true),
        Change::Failed(ClassError::NotAnElement)
    );
    assert_eq!(
        doc.has_class_id(doc.tree().root(), class),
        Err(ClassError::NotAnElement)
    );
    doc.remove(node).unwrap();
    let replacement = doc.create_element(doc.tree().root(), None, "div", &[]).unwrap();
    assert_eq!(doc.has_class_id(node, class), Err(ClassError::StaleNode));
    assert_eq!(
        doc.set_class_id(node, class, true),
        Change::Failed(ClassError::StaleNode)
    );
    assert_eq!(doc.set_class_id(replacement, class, true), Change::Changed);
    drop(doc);
    assert_eq!(other.class_name(class), Err(ClassError::ForeignClass));
    assert_ne!(other.class("selected").unwrap(), class);
}

#[test]
fn typed_class_edits_and_attribute_replacement_match_fresh_frames() {
    let mut doc = Document::from_html(
        "classes",
        r#"
        <style>
            .selected .label { color: red }
            [class~="selected"] .label { width: 80px }
            [class=""] .label { padding: 5px }
        </style>
        <div id="parent"><div class="label">label</div></div>
    "#,
    );
    let parent = doc.element_by_id("parent").unwrap();
    let selected = doc.class("selected").unwrap();
    for on in [true, false, true, true, false] {
        step(&mut doc, |d| {
            d.set_class_id(parent, selected, on).unwrap();
        });
        assert_eq!(doc.has_class_id(parent, selected), Ok(on));
    }
    step(&mut doc, |d| {
        d.set_attr(parent, "class", Some("other selected selected"));
    });
    step(&mut doc, |d| {
        assert_eq!(d.set_class_id(parent, selected, false), Change::Changed);
    });
    let attr = doc.atoms().get("class").unwrap();
    assert_eq!(
        doc.tree().element(parent).unwrap().attr(attr).unwrap().value.as_str(),
        "other"
    );
    step(&mut doc, |d| {
        d.set_attr(parent, "class", None);
    });
    step(&mut doc, |d| {
        d.set_class_id(parent, selected, true).unwrap();
    });
}

#[test]
fn moving_a_document_to_another_thread_keeps_its_class_handles_valid() {
    let mut doc = Document::new();
    let body = doc.body().unwrap();
    let class = doc.class("selected").unwrap();
    let mut doc = std::thread::spawn(move || {
        assert_eq!(doc.set_class_id(body, class, true), Change::Changed);
        doc
    })
    .join()
    .unwrap();
    assert_eq!(doc.class_name(class), Ok("selected"));
    assert_eq!(doc.set_class_id(body, class, false), Change::Changed);
}
