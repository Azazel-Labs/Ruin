use super::*;
use crate::document::inspect::PseudoElement;
use crate::style::props::CssWide;
use crate::style::props::Decl;

fn report(page: &Document, id: &str) -> CascadeReport {
    page.inspect_cascade(page.element_by_id(id).unwrap(), tests::viewport())
        .unwrap()
}

#[test]
fn property_paths_follow_defaulting_and_stop_at_real_boundaries() {
    let page = Document::from_html(
        "origins.html",
        r#"
<style>
#outer {color:green; width:120px; --accent:red; --Accent:blue; overflow-wrap:anywhere}
#middle {color:currentColor; width:inherit; --accent:inherit}
#item {color:var(--missing); width:inherit; height:unset; --Accent:initial}
</style><body><div id=outer><div id=middle><div id=item></div></div></div></body>"#,
    );
    let r = report(&page, "item");
    let color = r.property(" COLOR ").unwrap();
    assert_eq!(color.steps.len(), 3);
    assert_eq!(
        color.steps.iter().map(|s| s.source).collect::<Vec<_>>(),
        [
            PropertySource::Inherited,
            PropertySource::Inherited,
            PropertySource::Declared
        ]
    );
    assert!(!color.initial);
    assert!(matches!(
        r.declarations[color.steps[0].declaration.unwrap()].resolved,
        Decl::Wide("color", CssWide::Unset)
    ));
    assert_eq!(color.steps[2].target.node, page.element_by_id("outer").unwrap());
    let width = r.property("width").unwrap();
    assert_eq!(width.steps.len(), 3);
    assert!(!width.initial);
    assert_eq!(r.property("height").unwrap().steps[0].source, PropertySource::Initial);
    assert_eq!(r.property("padding-left").unwrap().steps.len(), 1);
    assert!(r.property("padding-left").unwrap().initial);
    let custom = r.property("--accent").unwrap();
    assert_eq!(custom.steps.len(), 3);
    assert!(!custom.initial);
    let reset = r.property("--Accent").unwrap();
    assert_eq!(reset.steps.len(), 1);
    assert!(reset.initial);
    assert!(r.property("--missing").unwrap().initial);
    let alias = r.property("WORD-WRAP").unwrap();
    assert_eq!(alias.name, "overflow-wrap");
    assert_eq!(
        alias.steps.last().unwrap().target.node,
        page.element_by_id("outer").unwrap()
    );
    for invalid in ["padding", "all", "no-such-property", "", "--"] {
        assert!(r.property(invalid).is_none(), "{invalid}");
    }
    assert!(page.current().is_none());
}

#[test]
fn rollback_paths_survive_live_edits_and_match_fresh_reports() {
    let mut page = Document::from_html(
        "layers.html",
        r#"
<style>
@layer base, top;
#outer {color:green}
@layer base {#item {color:inherit}}
@layer top {#item {color:blue; color:revert-layer}}
</style><body><div id=outer><div id=item></div></div></body>"#,
    );
    let node = page.element_by_id("item").unwrap();
    for value in [
        None,
        Some("color:initial"),
        Some("color:unset"),
        Some("color:var(--missing)"),
    ] {
        page.set_attr(node, "style", value);
        let before = report(&page, "item");
        let trace = before.property("color").unwrap();
        assert_eq!(trace.initial, value == Some("color:initial"));
        for step in &trace.steps {
            if let Some(index) = step.declaration {
                assert_eq!(before.declarations[index].status, CascadeStatus::Selected);
            }
        }
        page.update(tests::viewport());
        let after = report(&page, "item");
        assert_eq!(trace, after.property("color").unwrap());
        assert_eq!(after.style, *page.current().unwrap().styles.get(node).unwrap());
        assert_eq!(
            page.current().unwrap().display_list.clone(),
            page.frame(tests::viewport()).display_list
        );
    }
}

#[test]
fn pseudo_inheritance_walks_only_its_own_generated_ancestors() {
    let mut page = Document::from_html(
        "pseudos.html",
        r#"
<style>
#item {color:red}
#item::before {display:list-item;content:'before';color:blue}
#item::after {content:'after';color:green}
#item::before::marker {content:'*';color:inherit}
</style><body><div id=item></div></body>"#,
    );
    let viewport = tests::viewport();
    page.update(viewport);
    let owner = page.element_by_id("item").unwrap();
    let before = page.tree().generated(owner)[0].unwrap();
    let marker = page.tree().generated(before)[2].unwrap();
    let r = page.inspect_cascade(marker, viewport).unwrap();
    let trace = r.property("color").unwrap();
    assert_eq!(trace.steps.len(), 2);
    assert_eq!(trace.steps[0].target.pseudo, PseudoElement::BeforeMarker);
    assert_eq!(trace.steps[1].target.pseudo, PseudoElement::Before);
    assert!(trace.steps.iter().all(|s| s.target.node == owner));
    assert!(!trace.initial);
    assert_eq!(r.style.color, page.current().unwrap().styles.get(marker).unwrap().color);
    assert!(!r.ancestry.iter().any(|t| t.pseudo == PseudoElement::After));
}
