
use super::*;

#[test]
fn paths_are_shown_tidied() {
    assert_eq!(tidy_path(r"crates\cli\src\..\..\..\examples\a.rs"), "examples/a.rs");
    assert_eq!(tidy_path("../up/./a.rs"), "../up/a.rs");
    assert_eq!(tidy_path("C:/x/../a.rs"), "C:/a.rs");
    assert_eq!(tidy_path("/abs/a.rs"), "/abs/a.rs");
}

#[test]
fn authored_locations_survive_runtime_changes_and_copies() {
    let html = "<body>é\n  <button id=ok>Go</button></body>";
    let mut page = Document::from_html("menu.html", html);
    let body = page.body().unwrap();
    let node = page.element_by_id("ok").unwrap();
    let original = source_location(&page, node).unwrap();
    assert_eq!(
        (original.name.as_str(), original.line, original.column),
        ("menu.html", 2, 3)
    );
    assert_eq!(original.excerpt, "<button id=ok>");
    page.set_text(node, "Updated");
    page.set_attr(node, "id", Some("updated"));
    assert_eq!(source_location(&page, node), Some(original.clone()));
    let copy = page.insert_clone(body, None, node).unwrap();
    assert_eq!(source_location(&page, copy), Some(original));
    assert!(source_location(&page, page.tree().root()).is_none());
}

#[test]
fn clean_fragments_and_templates_have_distinct_sources() {
    let mut page = Document::from_html("menu.html", "<body></body>");
    let body = page.body().unwrap();
    let inserted = page.insert_html(body, None, "\n  <p>Inserted</p>").unwrap();
    let node = *inserted.iter().find(|&&n| page.tree().element(n).is_some()).unwrap();
    let fragment = source_location(&page, node).unwrap();
    assert_eq!(
        (fragment.name.as_str(), fragment.line, fragment.column),
        ("inserted html", 2, 3)
    );
    assert_eq!(fragment.excerpt, "<p>");
    let template = page.template("\n <div>\n  <button>Template</button></div>").unwrap();
    let instance = page.insert_template(body, None, &template).unwrap();
    page.drop_template(template);
    let button = page
        .tree()
        .descendants(instance)
        .find(|&n| page.selector(n) == "button")
        .unwrap();
    let origin = source_location(&page, button).unwrap();
    assert_eq!((origin.name.as_str(), origin.line, origin.column), ("template", 3, 3));
    assert_eq!(origin.excerpt, "<button>");
    assert_ne!(fragment.source, origin.source);
    let detached = page.take_template(instance).unwrap();
    let restored = page.insert_template(body, None, &detached).unwrap();
    let restored_button = page
        .tree()
        .descendants(restored)
        .find(|&n| page.selector(n) == "button")
        .unwrap();
    assert_eq!(source_location(&page, restored_button), Some(origin));
}

#[test]
fn removed_and_reused_nodes_do_not_inherit_a_source() {
    let mut page = Document::from_html("menu.html", "<body><div id=old></div></body>");
    let body = page.body().unwrap();
    let old = page.element_by_id("old").unwrap();
    page.remove(old).unwrap();
    let new = page.create_element(body, None, "button", &[]).unwrap();
    assert_eq!(old.index(), new.index(), "exercise a reused arena slot");
    assert!(source_location(&page, old).is_none());
    assert!(source_location(&page, new).is_none());
    let copy = page.insert_clone(body, None, new).unwrap();
    assert!(source_location(&page, copy).is_none());
}

#[test]
fn reload_uses_new_markup_locations_while_carrying_state() {
    let mut old = Document::from_html("old.html", "<body><input id=name></body>");
    let field = old.element_by_id("name").unwrap();
    old.set_attr(field, "value", Some("edited"));
    let mut new = Document::from_html("new.html", "<body>\n\n <input id=name></body>");
    new.keep_state_from(&old);
    let field = new.element_by_id("name").unwrap();
    let origin = source_location(&new, field).unwrap();
    assert_eq!((origin.name.as_str(), origin.line, origin.column), ("new.html", 3, 2));
}

#[test]
fn merged_text_keeps_its_whole_original_span() {
    let page = Document::from_html("text.html", "<body><p>left < right</p></body>");
    let tree = page.tree();
    let texts: Vec<_> = tree
        .descendants(tree.root())
        .filter(|&n| tree.node(n).text().is_some())
        .map(|n| source_location(&page, n).unwrap().excerpt)
        .collect();
    assert_eq!(texts, ["left < right"]);
}

#[test]
fn excerpts_are_bounded_at_character_boundaries() {
    let html = format!("<body>é<button id='{}'>Go</button></body>", "é".repeat(200));
    let page = Document::from_html("menu.html", &html);
    let node = page
        .tree()
        .descendants(page.tree().root())
        .find(|&n| page.selector(n).starts_with("button"))
        .unwrap();
    let origin = source_location(&page, node).unwrap();
    assert_eq!((origin.line, origin.column), (1, 8));
    assert_eq!(origin.excerpt.chars().count(), 161);
    assert!(origin.excerpt.ends_with('…'));
}
