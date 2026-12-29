use super::*;
use crate::document::{FocusFrom, Input, Key, User, Viewport};
use crate::reflector::{InspectorPanel, PageUpdate, Reflector};

fn viewport() -> Viewport {
    Viewport {
        width: 800.0,
        height: 600.0,
        auto_height: false,
    }
}
fn text(doc: &Document) -> String {
    let tree = doc.tree();
    tree.descendants(tree.root())
        .filter_map(|n| tree.node(n).text())
        .collect::<Vec<_>>()
        .join("\n")
}
fn key(page: &mut Document) {
    page.input(
        User::FIRST,
        Input::Nav {
            key: Key::Down,
            down: true,
            shift: false,
        },
    );
}
fn page() -> Document {
    let mut doc = Document::from_html("page.html", "<body><button id=target navkeys=app>Go</button></body>");
    doc.update(viewport());
    doc.focus(User::FIRST, doc.element_by_id("target"), FocusFrom::Script);
    doc
}

#[test]
fn overlay_refreshes_events_without_page_damage_and_closes_its_observer() {
    let mut page = page();
    let (mut overlay, mut panel) = InspectorPanel::create(&mut page);
    panel.sync(&mut overlay, &page, PageUpdate::Changed, 0.0);
    overlay.update(viewport());
    key(&mut page);
    page.update(viewport());
    panel.sync(&mut overlay, &page, PageUpdate::Unchanged, 0.0);
    assert!(text(&overlay).contains("user 1 Key"));
    assert!(text(&overlay).contains("button#target"));
    assert!(page.events().is_empty());
    let own_trace = page.trace_events();
    drop(panel);
    key(&mut page);
    assert_eq!(own_trace.snapshot_since(None).unwrap().records.len(), 1);
}

#[test]
fn history_displays_transition_lifecycle_without_enabling_the_application_log() {
    let mut page = Document::from_html(
        "motion.html",
        "<style>#a{opacity:0;transition:opacity 2s linear 1s}#a.on{opacity:1}</style><div id=a></div>",
    );
    page.set_event_log(false);
    page.update(viewport());
    let (mut overlay, mut panel) = InspectorPanel::create(&mut page);
    panel.sync(&mut overlay, &page, PageUpdate::Changed, 0.0);
    let node = page.element_by_id("a").unwrap();
    page.set_attr(node, "class", Some("on"));
    page.update(viewport());
    panel.sync(&mut overlay, &page, PageUpdate::Changed, 0.0);
    assert!(text(&overlay).contains("transition Run opacity None (0.000s)"));
    page.set_time(1.0);
    assert_eq!(page.update(viewport()), crate::document::Damage::None);
    panel.sync(&mut overlay, &page, PageUpdate::Unchanged, 0.0);
    assert!(text(&overlay).contains("transition Start opacity None (0.000s)"));
    page.set_time(1.5);
    page.remove(node).unwrap();
    page.update(viewport());
    panel.sync(&mut overlay, &page, PageUpdate::Changed, 0.0);
    assert!(text(&overlay).contains("transition Cancel opacity None (0.500s)"));
    assert!(page.transition_events().is_empty());
    overlay.update(viewport());
    assert!(overlay.diagnostics().is_empty());
}

#[test]
fn controls_filter_and_select_targets_without_replaying_events() {
    let mut page = page();
    let node = page.element_by_id("target").unwrap();
    let mut overlay = Document::from_html("panel.html", "<body></body>");
    let root = overlay.body().unwrap();
    let mut reflector = Reflector::mount(&mut overlay, root).unwrap();
    reflector.observe_events(&mut page);
    key(&mut page);
    reflector.inspect(&page);
    assert_eq!(reflector.trace.lines.peek().len(), 1);
    reflector.trace.paused.set(true);
    reflector.refresh_events(&page);
    key(&mut page);
    reflector.refresh_events(&page);
    assert_eq!(reflector.trace.lines.peek().len(), 1);
    reflector.trace.clear.set(1);
    reflector.refresh_events(&page);
    assert!(reflector.trace.lines.peek().is_empty());
    reflector.trace.paused.set(false);
    reflector.refresh_events(&page);
    key(&mut page);
    reflector.trace.selected_only.set(true);
    reflector.refresh_events(&page);
    assert!(reflector.trace.lines.peek().is_empty());
    reflector.select(Some(node));
    reflector.refresh_events(&page);
    assert_eq!(reflector.trace.lines.peek()[0].node, Some(node));
    page.remove(node).unwrap();
    reflector.inspect(&page);
    reflector.trace.selected_only.set(false);
    reflector.refresh_events(&page);
    assert_eq!(reflector.trace.lines.peek()[0].node, None);
    assert!(reflector.trace.lines.peek()[0].label.contains("(removed)"));
    let mut replacement = Document::from_html("other.html", "<body><button id=other>Other</button></body>");
    reflector.inspect(&replacement);
    assert!(
        reflector.trace.lines.peek().is_empty(),
        "foreign node IDs cannot select a replacement widget"
    );
    reflector.observe_events(&mut replacement);
    reflector.refresh_events(&replacement);
    assert!(reflector.trace.lines.peek().is_empty());
}

#[test]
fn panel_buttons_pause_clear_and_select_the_recorded_widget() {
    let mut page = page();
    let target = page.element_by_id("target").unwrap();
    let (mut overlay, mut panel) = InspectorPanel::create(&mut page);
    key(&mut page);
    panel.show_section("Events");
    panel.sync(&mut overlay, &page, PageUpdate::Changed, 0.0);
    let activate = |overlay: &mut Document, label: &str| {
        overlay.update(viewport());
        let tree = overlay.tree();
        let button = tree
            .descendants(tree.root())
            .find(|&n| {
                overlay.selector(n).starts_with("button")
                    && tree
                        .descendants(n)
                        .filter_map(|n| tree.node(n).text())
                        .collect::<String>()
                        .contains(label)
            })
            .unwrap();
        overlay.focus(User::FIRST, Some(button), FocusFrom::Script);
        overlay.input(
            User::FIRST,
            Input::Nav {
                key: Key::Enter,
                down: true,
                shift: false,
            },
        );
    };
    activate(&mut overlay, "user 1 Key");
    panel.sync(&mut overlay, &page, PageUpdate::Unchanged, 0.0);
    assert_eq!(panel.selected(), Some(target));
    activate(&mut overlay, "Pause");
    panel.sync(&mut overlay, &page, PageUpdate::Unchanged, 0.0);
    key(&mut page);
    panel.sync(&mut overlay, &page, PageUpdate::Unchanged, 0.0);
    assert_eq!(text(&overlay).matches("user 1 Key").count(), 1);
    assert!(text(&overlay).contains("paused"));
    activate(&mut overlay, "Clear");
    panel.sync(&mut overlay, &page, PageUpdate::Unchanged, 0.0);
    assert!(!text(&overlay).contains("user 1 Key"));
    activate(&mut overlay, "Resume");
    panel.sync(&mut overlay, &page, PageUpdate::Unchanged, 0.0);
    key(&mut page);
    panel.sync(&mut overlay, &page, PageUpdate::Unchanged, 0.0);
    assert_eq!(text(&overlay).matches("user 1 Key").count(), 1);
}

#[test]
fn a_replacement_page_cannot_reuse_the_old_event_selection() {
    let [mut old, new] = crate::dom::tree::numbered_alike(|| [page(), page()]);
    let target = old.element_by_id("target").unwrap();
    let mut overlay = Document::from_html("panel.html", "<body></body>");
    let root = overlay.body().unwrap();
    let mut reflector = Reflector::mount(&mut overlay, root).unwrap();
    reflector.observe_events(&mut old);
    reflector.select(Some(target));
    assert_eq!(
        target,
        new.element_by_id("target").unwrap(),
        "exercise matching IDs from distinct pages"
    );
    reflector.inspect(&new);
    assert_eq!(reflector.selected(), None);
    assert_eq!(reflector.shown.peek(), crate::reflector::Details::default());
}

#[test]
fn history_shows_where_an_adjusted_touch_landed() {
    let mut page = Document::from_html(
        "touch.html",
        "<body style='margin:0'><button id=small style='position:absolute;left:100px;top:100px;width:8px;\
         height:8px;padding:0;border:0'></button></body>",
    );
    page.update(viewport());
    let (mut overlay, mut panel) = InspectorPanel::create(&mut page);
    panel.sync(&mut overlay, &page, PageUpdate::Changed, 0.0);
    overlay.update(viewport());
    let touch = crate::document::Pointer::touch(1, 104.0, 112.0);
    page.input(
        User::FIRST,
        Input::PointerDown {
            pointer: touch,
            button: crate::document::Button::Primary,
        },
    );
    page.update(viewport());
    panel.sync(&mut overlay, &page, PageUpdate::Unchanged, 0.0);
    let shown = text(&overlay);
    assert!(shown.contains("TouchAdjusted from (104.0, 112.0)"), "{shown}");
    assert!(shown.contains("button#small"), "{shown}");
}
