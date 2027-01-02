use super::*;

fn told(html: &str) -> Option<String> {
    unbound(&Document::from_html("t.html", html)).map(|d| d.message)
}

#[test]
fn only_a_page_that_asks_and_was_never_bound_is_told() {
    assert_eq!(told("<p>Gold: 3 { } }} {{</p>"), None);
    assert!(
        told("<p>x</p><b class:on='{{kind}}'>x</b>")
            .unwrap()
            .ends_with("`kind`")
    );
    assert!(
        told("{{for i in items}}<p>{{i}}</p>{{/for}}")
            .unwrap()
            .ends_with("`items`")
    );
    assert!(
        told("<button on:activated='{{buy(3)}}'>x</button>")
            .unwrap()
            .contains("`buy()` is never called")
    );

    // Bound to a model that lacks the name, the binding says so instead.
    let mut doc = Document::from_html("t.html", "<p>{{gold}}</p>");
    assert!(unbound(&doc).is_some());
    let mut binds = Bindings::new();
    let root = doc.tree().root();
    let bound = Model::new(&binds).bind(&mut binds, &mut doc, root);
    assert_eq!(bound.errors.len(), 1);
    assert!(unbound(&doc).is_none());
}
