use super::*;
use crate::InspectorPanel;
use sprig_document::{FocusFrom, Input, Key, User, Viewport};

fn viewport() -> Viewport {
    Viewport {
        width: 800.0,
        height: 600.0,
        auto_height: false,
    }
}
fn activate(panel: &mut Document, label: &str) {
    panel.update(viewport());
    let tree = panel.tree();
    let button = tree
        .descendants(tree.root())
        .find(|&n| {
            panel.selector(n).starts_with("button")
                && tree
                    .descendants(n)
                    .filter_map(|n| tree.node(n).text())
                    .collect::<String>()
                    .contains(label)
        })
        .unwrap_or_else(|| panic!("missing button {label}"));
    panel.focus(User::FIRST, Some(button), FocusFrom::Script);
    panel.input(
        User::FIRST,
        Input::Nav {
            key: Key::Enter,
            down: true,
            shift: false,
        },
    );
    panel.input(
        User::FIRST,
        Input::Nav {
            key: Key::Enter,
            down: false,
            shift: false,
        },
    );
}

#[test]
fn cascade_opens_lazily_and_refreshes_pending_edits_without_render_damage() {
    let mut page = Document::from_html(
        "menu.html",
        "<style>button{width:40px;width:80px}</style><body><button id=target>Go</button></body>",
    );
    page.update(viewport());
    let node = page.element_by_id("target").unwrap();
    let (mut overlay, mut panel) = InspectorPanel::create(&mut page);
    panel.select(Some(node));
    panel.sync(&mut overlay, &page, true, 0.0);
    assert!(panel.reflector.cascade.last.is_none());
    assert!(panel.reflector.cascade.text.peek().is_empty());
    activate(&mut overlay, "Cascade");
    panel.sync(&mut overlay, &page, false, 0.0);
    let shown = panel.reflector.cascade.text.peek();
    assert!(shown.contains("width: selected"), "{shown}");
    assert!(shown.contains("width: overridden"));
    assert!(shown.contains("menu.html:1:"));
    assert!(!shown.contains("UserAgent"));
    page.set_attr(node, "style", Some("width:123px"));
    activate(&mut overlay, "Refresh cascade");
    panel.sync(&mut overlay, &page, false, 0.0);
    assert!(
        panel
            .reflector
            .cascade
            .text
            .peek()
            .contains("current inline style: Width(Length(Px(123.0)))")
    );
    activate(&mut overlay, "Show defaults");
    panel.sync(&mut overlay, &page, false, 0.0);
    assert!(panel.reflector.cascade.text.peek().contains("UserAgent"));
    overlay.update(viewport());
    assert!(overlay.diagnostics().is_empty(), "{:?}", overlay.diagnostics());
    assert_eq!(
        overlay.current().unwrap().display_list.clone(),
        overlay.frame(viewport()).display_list
    );
}

#[test]
fn ancestry_filters_are_typed_and_replacement_clears_the_selected_page() {
    let mut page = Document::from_html(
        "first.html",
        "<style>body{color:green}button{color:red}</style><body><button id=first>Go</button></body>",
    );
    page.update(viewport());
    let node = page.element_by_id("first").unwrap();
    let (mut overlay, mut panel) = InspectorPanel::create(&mut page);
    panel.select(Some(node));
    panel.reflector.cascade.open.set(true);
    panel.sync(&mut overlay, &page, true, 0.0);
    let before = panel.reflector.cascade.text.peek();
    assert!(!before.contains("color:green"));
    activate(&mut overlay, "Show ancestors");
    panel.sync(&mut overlay, &page, false, 0.0);
    assert!(panel.reflector.cascade.text.peek().contains("color:green"));
    let mut replacement = Document::from_html("second.html", "<body><button id=second>New</button></body>");
    replacement.update(viewport());
    panel.observe(&mut replacement);
    panel.sync(&mut overlay, &replacement, true, 0.0);
    assert_eq!(
        panel.reflector.cascade.text.peek(),
        "Select an element to inspect its cascade."
    );
}

#[test]
fn large_reports_are_explicitly_bounded_only_in_the_panel() {
    let css: String = (0..250).map(|n| format!("button{{--v{n}:{n}}}")).collect();
    let mut page = Document::from_html("large.html", "<body><button id=target>Go</button></body>");
    page.set_stylesheet("large.css", &css);
    page.update(viewport());
    let node = page.element_by_id("target").unwrap();
    let report = page.inspect_cascade(node, viewport()).unwrap();
    assert!(report.declarations.len() >= 250);
    let text = describe(
        &page,
        &report,
        Request {
            node: Some(node),
            ancestors: false,
            defaults: false,
            refresh: 0,
        },
    );
    assert!(text.contains("Showing 200 of 250 declarations"));
}
