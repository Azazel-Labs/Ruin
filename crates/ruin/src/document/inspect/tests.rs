use super::*;
use crate::style::values::{Length, Size};

pub(super) fn viewport() -> Viewport {
    Viewport {
        width: 800.0,
        height: 600.0,
        auto_height: false,
    }
}
fn own<'a>(r: &'a CascadeReport, name: &'a str) -> impl Iterator<Item = &'a CascadeDeclaration> {
    r.declarations
        .iter()
        .filter(move |d| d.node == r.owner && d.pseudo == r.pseudo && d.resolved.longhand_name() == name)
}

#[test]
fn replay_matches_live_styles_and_explains_layers_variables_and_importance() {
    let mut page = Document::from_html(
        "cascade.html",
        r#"<style>
body { --gap: 7px; font-size: 20px; color: green }
@layer base, top;
@layer base { .a { width: 3em; color: red } }
@layer top { #item { width: 10px; width: revert-layer; color: blue } }
.a, #item { padding: var(--gap); color: gold; color: var(--missing) }
</style><body><div id=item class=a style="height:12px;color:purple!important">Text</div></body>"#,
    );
    page.set_stylesheet_with_origin("user.css", "#item {color:teal!important}", Origin::User);
    page.update(viewport());
    let node = page.element_by_id("item").unwrap();
    let before = page.current().unwrap().display_list.clone();
    let report = page.inspect_cascade(node, viewport()).unwrap();
    assert_eq!(report.style, *page.current().unwrap().styles.get(node).unwrap());
    assert_eq!(report.style.width, Size::Length(Length::Em(3.0)));
    assert_eq!(page.element_rect(node).unwrap().w, 74.0); // 60px content plus two 7px paddings.
    let width: Vec<_> = own(&report, "width").collect();
    assert_eq!(width.len(), 3);
    assert_eq!(width[0].status, CascadeStatus::Selected);
    assert!(width[1..].iter().all(|d| d.status == CascadeStatus::Rollback));
    let color = own(&report, "color")
        .find(|d| d.status == CascadeStatus::Selected)
        .unwrap();
    assert_eq!(color.origin, Origin::User);
    assert!(color.important);
    let DeclarationSite::Sheet { source, span, .. } = color.site else {
        panic!()
    };
    assert_eq!(page.sources().get(source).name, "user.css");
    assert!(page.sources().get(source).text[span.start as usize..span.end as usize].contains("color:teal"));
    let padding = own(&report, "padding-left")
        .find(|d| d.status == CascadeStatus::Selected)
        .unwrap();
    assert_eq!(padding.specificity, Some([1, 0, 0]));
    assert!(matches!(padding.authored, Decl::Pending { .. }));
    assert!(matches!(padding.resolved, Decl::Padding(3, Length::Px(7.0))));
    assert!(report.diagnostics.iter().any(|d| d.code == "undefined-variable"));
    assert!(own(&report, "height").any(|d| d.site == DeclarationSite::Inline));
    assert_eq!(page.current().unwrap().display_list, before);
}

#[test]
fn replay_handles_origin_rollback_invalid_variables_and_current_inline_values() {
    let mut page = Document::from_html(
        "cascade.html",
        r#"<style>
#item {width:90px; width:var(--missing); color:red; color:revert}
</style><body><div id=item style="height:1px"></div></body>"#,
    );
    page.set_stylesheet_with_origin("user.css", "#item{color:blue}", Origin::User);
    let node = page.element_by_id("item").unwrap();
    page.set_attr(node, "style", Some("height:43px;height:44px"));
    let report = page.inspect_cascade(node, viewport()).unwrap();
    assert!(page.current().is_none(), "inspection does not update the page");
    let width: Vec<_> = own(&report, "width").collect();
    assert_eq!(width[0].status, CascadeStatus::Overridden);
    assert_eq!(width[1].status, CascadeStatus::Selected);
    assert!(matches!(
        width[1].resolved,
        Decl::Wide("width", crate::style::props::CssWide::Unset)
    ));
    let selected = own(&report, "color")
        .find(|d| d.status == CascadeStatus::Selected)
        .unwrap();
    assert_eq!(selected.origin, Origin::User);
    assert_eq!(report.style.height, Size::Length(Length::Px(44.0)));
    assert!(own(&report, "height").all(|d| d.site == DeclarationSite::Inline));
    page.update(viewport());
    assert_eq!(report.style, *page.current().unwrap().styles.get(node).unwrap());
}

/// What the program set is told from the attribute, which wins over it, on the element and on what inherits it.
#[test]
fn a_style_the_program_set_says_so() {
    let mut page = Document::from_html(
        "cascade.html",
        "<style>#item { height: 5px }</style><body><div id=item style='width: 9px'><i id=in>a</i></div></body>",
    );
    let node = page.element_by_id("item").unwrap();
    let style = crate::style::InlineStyle::parse("width: 8px; height: 7px; color: red").unwrap();
    page.set_style(node, style);
    let report = page.inspect_cascade(node, viewport()).unwrap();
    let sites = |name| -> Vec<_> {
        own(&report, name)
            .map(|d| (d.site.clone(), d.status, d.specificity))
            .collect()
    };
    use CascadeStatus::{Overridden, Selected};
    assert_eq!(
        sites("width"),
        [
            (DeclarationSite::Set, Overridden, None),
            (DeclarationSite::Inline, Selected, None)
        ]
    );
    assert_eq!(sites("height")[1], (DeclarationSite::Set, Selected, None));
    let inner = page.element_by_id("in").unwrap();
    let report = page.inspect_cascade(inner, viewport()).unwrap();
    let color = report
        .declarations
        .iter()
        .find(|d| d.resolved.longhand_name() == "color");
    assert_eq!(color.unwrap().site, DeclarationSite::Set);
}

#[test]
fn a_font_the_page_has_not_drawn_yet_is_measured_for_a_replay() {
    let mut page = Document::from_html(
        "cascade.html",
        "<style>#item{width:10ch; height:2ex}</style><body><div id=item></div></body>",
    );
    let node = page.element_by_id("item").unwrap();
    // Before the first update, and after a change to a weight nothing has.
    for style in ["", "font-weight:900"] {
        page.set_attr(node, "style", Some(style));
        let report = page.inspect_cascade(node, viewport()).unwrap();
        page.update(viewport());
        assert_eq!(report.style, *page.current().unwrap().styles.get(node).unwrap());
    }
}

#[test]
fn a_font_the_page_has_not_drawn_yet_is_measured_for_a_replay() {
    let mut page = Document::from_html(
        "cascade.html",
        "<style>#item{width:10ch; height:2ex}</style><body><div id=item></div></body>",
    );
    let node = page.element_by_id("item").unwrap();
    // Before the first update, and after a change to a weight nothing has.
    for style in ["", "font-weight:900"] {
        page.set_attr(node, "style", Some(style));
        let report = page.inspect_cascade(node, viewport()).unwrap();
        page.update(viewport());
        assert_eq!(report.style, *page.current().unwrap().styles.get(node).unwrap());
    }
}

#[test]
fn media_live_edits_and_worker_updates_agree_with_independent_replays() {
    for jobs in [Pool::serial(), Pool::new(crate::jobs::Scoped(4))] {
        let mut page = Document::from_html(
            "cascade.html",
            r#"<style>
html {font-size:18px} body {--size:2rem} .a {width:var(--size)}
@media (width < 500px) {.a{width:20px}}
</style><body><div id=item class=a></div></body>"#,
        );
        page.set_jobs(jobs);
        let node = page.element_by_id("item").unwrap();
        for (width, inline) in [(800.0, ""), (400.0, ""), (800.0, "width:50px"), (800.0, "")] {
            let vp = Viewport { width, ..viewport() };
            page.set_attr(node, "style", Some(inline));
            page.update(vp);
            let report = page.inspect_cascade(node, vp).unwrap();
            assert_eq!(report.style, *page.current().unwrap().styles.get(node).unwrap());
            assert_eq!(report.style, *page.frame(vp).styles.get(node).unwrap());
        }
    }
}

#[test]
fn generated_boxes_trace_the_authored_owner_instead_of_matching_generated_tags() {
    let mut page = Document::from_html(
        "pseudo.html",
        r#"<style>
li::marker {color:red} li::before{display:list-item;content:'before';color:blue}
li::before::marker{color:green}
</style><ol><li id=item>Text</li></ol>"#,
    );
    page.update(viewport());
    let owner = page.element_by_id("item").unwrap();
    let [before, _, marker, ..] = page.tree().generated(owner);
    let nested = page.tree().generated(before.unwrap())[2].unwrap();
    for (node, kind) in [
        (before.unwrap(), PseudoElement::Before),
        (marker.unwrap(), PseudoElement::Marker),
        (nested, PseudoElement::BeforeMarker),
    ] {
        let report = page.inspect_cascade(node, viewport()).unwrap();
        assert_eq!((report.node, report.owner, report.pseudo), (node, owner, kind));
        let color = own(&report, "color")
            .find(|d| d.status == CascadeStatus::Selected)
            .unwrap();
        assert_eq!(color.origin, Origin::Author);
        assert_eq!(
            report.style.color,
            page.current().unwrap().styles.get(node).unwrap().color
        );
    }
}

#[test]
fn hidden_elements_presentation_hints_and_stale_ids_are_explicit() {
    let mut page = Document::from_html(
        "hidden.html",
        "<body><svg style='display:none'><rect id=item fill='red'/></svg></body>",
    );
    let node = page.element_by_id("item").unwrap();
    let report = page.inspect_cascade(node, viewport()).unwrap();
    assert!(own(&report, "fill").any(|d| d.site == DeclarationSite::Presentation));
    page.remove(node).unwrap();
    assert!(page.inspect_cascade(node, viewport()).is_none());
    assert!(page.inspect_cascade(page.tree().root(), viewport()).is_none());
}
