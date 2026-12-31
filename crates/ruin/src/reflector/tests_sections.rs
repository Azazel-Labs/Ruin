//! The panel's sections: tabs in a narrow panel, side by side in a wide one, a toolbar that stays put, and what
//! each says before there's anything to show.
use crate::document::{Button, Input, KeyEvent, Modifiers, Pointer, User, Viewport};

use super::*;
use crate::reflector::{InspectorInput, InspectorOverlay, InspectorRoute};

const PAGE: &str = r#"<html><head><style>body { margin: 0 } .card { padding: 4px; colr: red }</style></head>
<body><main id=app><h1 id=title>Hello</h1><div class="card"><p>Text</p><span>a</span></div></main></body></html>"#;

fn viewport(width: f32, height: f32) -> Viewport {
    Viewport {
        width,
        height,
        auto_height: false,
    }
}

fn page(size: Viewport) -> Document {
    let mut page = Document::from_html("app.html", PAGE);
    page.update(size);
    page
}

fn frame(overlay: &mut Document, panel: &mut InspectorPanel, page: &Document, size: Viewport) {
    for _ in 0..2 {
        panel.sync(overlay, page, PageUpdate::Unchanged, 0.0);
        overlay.update(size);
    }
}

/// Where section `class` (`rf-properties` and so on) is drawn, if it's shown.
fn section(overlay: &Document, class: &str) -> Option<Rect> {
    let tree = overlay.tree();
    let n = tree
        .descendants(tree.root())
        .find(|&n| overlay.selector(n) == format!("div.rf-section.{class}"))?;
    overlay.element_rect(n).filter(|r| r.w > 0.0 && r.h > 0.0)
}

/// The tab named `label`.
fn tab(overlay: &Document, label: &str) -> NodeId {
    let tree = overlay.tree();
    tree.descendants(tree.root())
        .find(|&n| {
            overlay.selector(n).contains("ru-dock-tab")
                && tree
                    .descendants(n)
                    .filter_map(|n| tree.node(n).text())
                    .collect::<String>()
                    == label
        })
        .unwrap_or_else(|| panic!("no {label} tab"))
}

fn click(overlay: &mut Document, n: NodeId) {
    let r = overlay.element_rect(n).unwrap();
    let p = Pointer::mouse(r.x + r.w / 2.0, r.y + r.h / 2.0);
    let button = Button::Primary;
    overlay.input(User::FIRST, Input::PointerMove(p));
    overlay.input(User::FIRST, Input::PointerDown { pointer: p, button });
    overlay.input(User::FIRST, Input::PointerUp { pointer: p, button });
}

/// Whether `what` is in a text that's drawn.
fn has_text(overlay: &Document, what: &str) -> bool {
    let tree = overlay.tree();
    tree.descendants(tree.root()).any(|n| {
        let node = tree.get(n);
        node.and_then(|n| n.text()).is_some_and(|t| t.contains(what))
            && node
                .and_then(|n| n.parent())
                .and_then(|p| overlay.element_rect(p))
                .is_some_and(|r| r.w > 0.0 && r.h > 0.0)
    })
}

#[test]
fn a_narrow_panel_shows_one_section_a_tab_at_a_time() {
    let size = viewport(800.0, 600.0);
    let mut page = page(size);
    let (mut overlay, mut panel) = InspectorPanel::create(&mut page);
    panel.stop_picking();
    frame(&mut overlay, &mut panel, &page, size);
    assert!(!panel.reflector.is_wide());
    assert!(section(&overlay, "rf-elements").is_some(), "the outline shows");
    assert!(
        section(&overlay, "rf-properties").is_some(),
        "Properties is the first tab"
    );
    assert!(section(&overlay, "rf-cascade").is_none());
    // Nothing is picked yet: Properties says how to pick.
    assert!(has_text(&overlay, "Nothing picked"));

    let cascade = tab(&overlay, "Cascade");
    click(&mut overlay, cascade);
    frame(&mut overlay, &mut panel, &page, size);
    assert!(section(&overlay, "rf-cascade").is_some(), "its tab shows it");
    assert!(section(&overlay, "rf-properties").is_none(), "in place of Properties");

    // The problems button in the toolbar shows the Problems tab.
    let count = overlay
        .tree()
        .descendants(overlay.tree().root())
        .find(|&n| overlay.selector(n).contains("rf-count"))
        .unwrap();
    click(&mut overlay, count);
    frame(&mut overlay, &mut panel, &page, size);
    assert!(section(&overlay, "rf-problems").is_some());
    assert!(has_text(&overlay, "colr"), "the page's unknown property is listed");

    // Picking fills Properties in, its attributes and computed style as tables.
    let title = page.element_by_id("title").unwrap();
    panel.select(Some(title));
    panel.show_section("Properties");
    frame(&mut overlay, &mut panel, &page, size);
    assert!(!has_text(&overlay, "Nothing picked"));
    assert!(has_text(&overlay, "h1#title"));
    assert!(has_text(&overlay, "Attributes (1)"));
    assert!(has_text(&overlay, "Computed style"));
    assert_eq!(
        overlay.current().unwrap().display_list.clone(),
        overlay.frame(size).display_list,
        "a fresh frame draws the same"
    );
}

#[test]
fn ctrl_tab_walks_the_sections() {
    let size = viewport(800.0, 600.0);
    let mut page = page(size);
    let (mut overlay, mut panel) = InspectorPanel::create(&mut page);
    panel.stop_picking();
    frame(&mut overlay, &mut panel, &page, size);
    let mut input = InspectorInput::default();
    // The panel takes the keyboard once it's clicked.
    let r = overlay.element_rect(tab(&overlay, "Events")).unwrap();
    let p = Pointer::mouse(r.x - 30.0, r.y + 60.0);
    for e in [
        Input::PointerDown {
            pointer: p,
            button: Button::Primary,
        },
        Input::PointerUp {
            pointer: p,
            button: Button::Primary,
        },
    ] {
        let o = InspectorOverlay {
            document: &mut overlay,
            panel: &mut panel,
        };
        input.route(&mut page, Some(o), e);
    }
    let mut ctrl_tab = |page: &mut Document, overlay: &mut Document, panel: &mut InspectorPanel, shift: bool| {
        let mut down = KeyEvent::down("Tab", "Tab");
        down.mods = Modifiers::CTRL.with_shift(shift);
        let o = InspectorOverlay {
            document: overlay,
            panel,
        };
        assert_eq!(input.route(page, Some(o), Input::Key(down)), InspectorRoute::Consumed);
    };
    ctrl_tab(&mut page, &mut overlay, &mut panel, false);
    frame(&mut overlay, &mut panel, &page, size);
    assert!(
        section(&overlay, "rf-cascade").is_some(),
        "Ctrl+Tab: the tab after Properties"
    );
    ctrl_tab(&mut page, &mut overlay, &mut panel, false);
    frame(&mut overlay, &mut panel, &page, size);
    assert!(section(&overlay, "rf-events").is_some());
    ctrl_tab(&mut page, &mut overlay, &mut panel, true);
    ctrl_tab(&mut page, &mut overlay, &mut panel, true);
    frame(&mut overlay, &mut panel, &page, size);
    assert!(
        section(&overlay, "rf-properties").is_some(),
        "Ctrl+Shift+Tab walks back"
    );
}

#[test]
fn a_wide_panel_lays_its_sections_side_by_side() {
    let size = viewport(1400.0, 800.0);
    let mut page = page(size);
    let (mut overlay, mut panel) = InspectorPanel::create(&mut page);
    panel.stop_picking();
    panel.set_place(PanelPlace::Full);
    frame(&mut overlay, &mut panel, &page, size);
    frame(&mut overlay, &mut panel, &page, size);
    assert!(panel.reflector.is_wide());
    let elements = section(&overlay, "rf-elements").expect("the outline shows");
    let properties = section(&overlay, "rf-properties").expect("Properties shows");
    let problems = section(&overlay, "rf-problems").expect("Problems shows");
    let draw = section(&overlay, "rf-draw").expect("Draw shows");
    assert!(elements.right() <= properties.x, "the outline on the left");
    assert!(properties.bottom() <= problems.y, "the problems under what's picked");
    assert!(properties.right() <= draw.x, "how it's drawn on the right");
    // The toolbar is above every section, which scroll under it.
    let head = overlay
        .tree()
        .descendants(overlay.tree().root())
        .find(|&n| overlay.selector(n) == "div.rf-head")
        .unwrap();
    let head = overlay.element_rect(head).unwrap();
    assert!(head.bottom() <= elements.y && head.bottom() <= properties.y);
    assert_eq!(
        overlay.current().unwrap().display_list.clone(),
        overlay.frame(size).display_list,
        "a fresh frame draws the same"
    );

    // Restored to its narrow dock, it stacks them again.
    panel.set_place(PanelPlace::Docked);
    frame(&mut overlay, &mut panel, &page, size);
    frame(&mut overlay, &mut panel, &page, size);
    assert!(!panel.reflector.is_wide());
    assert!(section(&overlay, "rf-draw").is_none());
}

#[test]
fn the_toolbar_stays_put_as_a_section_scrolls() {
    let size = viewport(800.0, 400.0);
    let mut page = page(size);
    let (mut overlay, mut panel) = InspectorPanel::create(&mut page);
    panel.stop_picking();
    panel.select(page.element_by_id("title"));
    frame(&mut overlay, &mut panel, &page, size);
    let find = |overlay: &Document, sel: &str| {
        overlay
            .tree()
            .descendants(overlay.tree().root())
            .find(|&n| overlay.selector(n) == sel)
            .unwrap()
    };
    let head = overlay.element_rect(find(&overlay, "div.rf-head")).unwrap();
    let properties = find(&overlay, "div.rf-section.rf-properties");
    let body = overlay.tree().get(properties).and_then(|n| n.parent()).unwrap();
    assert!(
        overlay.scroll_by(body, (0.0, 200.0)),
        "the computed style overflows its tab"
    );
    frame(&mut overlay, &mut panel, &page, size);
    assert_eq!(overlay.element_rect(find(&overlay, "div.rf-head")), Some(head));
}

#[test]
fn the_details_say_what_an_app_that_draws_a_control_is_told() {
    let mut page = Document::from_html(
        "page.html",
        r#"<input id="r" type="range" value="25" style="appearance: host(lever)">"#,
    );
    let size = Viewport {
        width: 300.0,
        height: 100.0,
        auto_height: false,
    };
    page.update(size);
    let r = page.element_by_id("r").unwrap();
    let row = |page: &Document, name: &str| {
        let d = details(page, r);
        d.style.iter().find(|(n, _)| *n == name).map(|(_, v)| v.clone())
    };
    assert_eq!(row(&page, "appearance").as_deref(), Some("host(lever)"));
    assert_eq!(row(&page, "the look's value").as_deref(), Some("no app draws it"));
    page.claim_look("lever");
    page.update(size);
    assert_eq!(row(&page, "the look's value").as_deref(), Some("25%"));
    assert!(details(&page, r).state.contains(&"drawn by the app"));
}
