use crate::document::{Button, Input, KeyEvent, Pointer, User, Viewport};

use super::*;

const PAGE: &str = r#"<html><head><style>body { margin: 0 } .card { padding: 4px; colr: red }</style></head>
<body><main id=app><h1 id=title>Hello</h1><div class="card"><p>A long paragraph of text that goes on past where a label stops</p><span>a</span></div></main></body></html>"#;

fn viewport() -> Viewport {
    Viewport {
        width: 800.0,
        height: 600.0,
        auto_height: false,
    }
}

fn page() -> Document {
    let mut page = Document::from_html("app.html", PAGE);
    page.update(viewport());
    page
}

fn panel() -> (Document, Reflector) {
    let mut panel = Document::from_html(
        "reflector.html",
        "<body style='margin:0'><div id=panel style='height:100vh'></div></body>",
    );
    let root = panel.element_by_id("panel").unwrap();
    let r = Reflector::mount(&mut panel, root).unwrap();
    (panel, r)
}

#[test]
fn the_outline_is_every_element_in_order() {
    let page = page();
    let lines = outline(&page);
    let labels: Vec<(u16, &str)> = lines.iter().map(|l| (l.depth, l.label.as_str())).collect();
    let at = |sel: &str| labels.iter().find(|(_, l)| l.starts_with(sel)).copied().unwrap();
    assert_eq!(labels[0].1, "html");
    assert_eq!(at("main#app").0 + 1, at("h1#title").0);
    assert_eq!(at("h1#title").1, "h1#title \u{201c}Hello\u{201d}");
    let p = at("p");
    assert!(p.1.ends_with("\u{2026}\u{201d}"), "cut short: {}", p.1);
    assert_eq!(at("div.card").0, at("h1#title").0);
    let order: Vec<&str> = labels.iter().map(|(_, l)| *l).collect();
    let pos = |s: &str| order.iter().position(|l| l.starts_with(s)).unwrap();
    assert!(pos("h1#title") < pos("div.card") && pos("div.card") < pos("p") && pos("p") < pos("span"));
}

#[test]
fn details_of_an_element() {
    let page = page();
    let card = outline(&page)
        .into_iter()
        .find(|l| l.label.starts_with("div.card"))
        .unwrap()
        .node;
    let d = details(&page, card);
    assert_eq!(d.selector, "div.card");
    assert_eq!(d.attrs, [("class".to_owned(), "card".to_owned())]);
    let r = d.rect.unwrap();
    assert!(r.w > 700.0 && r.h > 0.0, "{r:?}");
    // Computed values read as CSS: borders without a style are zero wide.
    let value = |name: &str| d.style.iter().find(|(k, _)| *k == name).unwrap().1.as_str();
    assert_eq!(value("padding"), "4px");
    assert_eq!(value("display"), "block");
    assert_eq!(value("margin"), "0");
    assert_eq!(value("border-width"), "0");
    assert_eq!(value("color"), "#000000");
    assert!(d.text.starts_with("A long paragraph"));
}

#[test]
fn problems_are_listed() {
    let page = page();
    let found = problems(&page);
    assert!(found.iter().any(|p| p.contains("colr")), "{found:?}");
}

#[test]
fn the_panel_shows_what_is_picked() {
    let page = page();
    let (mut panel, mut r) = panel();
    r.update(&mut panel);
    r.inspect(&page);
    r.update(&mut panel);
    panel.update(viewport());
    let title = page.element_by_id("title").unwrap();
    let rect = page.element_rect(title).unwrap();
    assert_eq!(r.pick(&page, rect.x + 2.0, rect.y + 2.0), Some(title));
    assert_eq!(r.highlight(&page), Some(rect));
    r.inspect(&page);
    r.update(&mut panel);
    let shown = |panel: &Document, what: &str| {
        let tree = panel.tree();
        tree.descendants(tree.root())
            .any(|n| tree.get(n).and_then(|n| n.text()).is_some_and(|t| t.contains(what)))
    };
    assert!(shown(&panel, "h1#title"));
    assert!(shown(&panel, "Authored at app.html:2:"));
    assert!(shown(&panel, "<h1 id=title>"));
    assert!(shown(&panel, "problem"));
    // Clicking a line of the outline in the panel picks its element.
    panel.update(viewport());
    let tree = panel.tree();
    let line = tree
        .descendants(tree.root())
        .find(|&n| {
            panel.selector(n).contains("rf-pick")
                && tree.descendants(n).any(|t| {
                    tree.get(t)
                        .and_then(|t| t.text())
                        .is_some_and(|t| t.starts_with("main#app"))
                })
        })
        .unwrap();
    let at = panel.element_rect(line).unwrap();
    let p = Pointer::mouse(at.x + 4.0, at.y + at.h / 2.0);
    panel.input(User::FIRST, Input::PointerMove(p));
    let button = Button::Primary;
    panel.input(User::FIRST, Input::PointerDown { pointer: p, button });
    panel.input(User::FIRST, Input::PointerUp { pointer: p, button });
    r.update(&mut panel);
    assert_eq!(r.selected(), page.element_by_id("app"));
    assert!(
        panel
            .selector(panel.tree().get(line).and_then(|n| n.parent()).unwrap())
            .contains("on")
    );
    r.inspect(&page);
    r.update(&mut panel);
    assert!(shown(&panel, "main#app"));
}

#[test]
fn a_picked_element_that_goes_is_let_go() {
    let mut page = page();
    let (mut panel, mut r) = panel();
    let title = page.element_by_id("title").unwrap();
    r.select(Some(title));
    r.inspect(&page);
    page.remove(title).unwrap();
    page.update(viewport());
    r.inspect(&page);
    r.update(&mut panel);
    assert_eq!(r.selected(), None);
    assert_eq!(r.highlight(&page), None);
}

/// A pick from the page scrolls the outline to the picked element's line, and its box reads to a tenth of a pixel.
#[test]
fn a_pick_shows_its_line_in_the_outline() {
    let rows: String = (0..80).map(|i| format!("<p>row {i}</p>")).collect();
    let html = format!(
        "<style>body{{margin:0}}p{{margin:0;height:10px}}#last{{width:33.333px;height:12.25px}}</style>{rows}<div id=last></div>"
    );
    let mut page = Document::from_html("long.html", &html);
    page.update(viewport());
    let (mut overlay, mut panel) = InspectorPanel::create(&mut page);
    let frame = |overlay: &mut Document, panel: &mut InspectorPanel, page: &Document| {
        panel.sync(overlay, page, PageUpdate::Unchanged, 0.0);
        overlay.update(viewport());
    };
    frame(&mut overlay, &mut panel, &page);
    frame(&mut overlay, &mut panel, &page);
    let last = page.element_by_id("last").unwrap();
    let at = page.element_rect(last).unwrap();
    panel.pick(&page, at.x + 1.0, at.y + 1.0);
    assert_eq!(panel.selected(), Some(last));
    for _ in 0..3 {
        frame(&mut overlay, &mut panel, &page);
    }
    let tree = overlay.tree();
    let find = |class: &str| {
        tree.descendants(tree.root())
            .find(|&n| overlay.selector(n).contains(class))
            .unwrap()
    };
    let (outline, line) = (find("rf-outline"), find("rf-line.on"));
    let (view, row) = (
        overlay.element_rect(outline).unwrap(),
        overlay.element_rect(line).unwrap(),
    );
    assert!(
        row.y >= view.y && row.bottom() <= view.bottom() + 0.5,
        "the picked line {row:?} is inside the outline {view:?}"
    );
    let shown = tree.descendants(tree.root()).any(|n| {
        tree.get(n)
            .and_then(|n| n.text())
            .is_some_and(|t| t == "33.3 \u{d7} 12.3 at 0, 800")
    });
    assert!(shown, "the box reads to a tenth");
}

/// The panel's bar tears it off the edge as a window, which moves by its bar and sizes by any edge or corner, docks
/// again from its button, sizes by its left edge docked, fills the window, goes to a window of its own and asks
/// the host to close it.
#[test]
fn the_panel_floats_as_a_window_and_docks_again() {
    let mut page = page();
    let (mut overlay, mut panel) = InspectorPanel::create(&mut page);
    let frame = |overlay: &mut Document, panel: &mut InspectorPanel, page: &Document| {
        panel.sync(overlay, page, PageUpdate::Unchanged, 0.0);
        overlay.update(viewport());
    };
    frame(&mut overlay, &mut panel, &page);
    let rect = |overlay: &Document, id: &str| overlay.element_rect(overlay.element_by_id(id).unwrap()).unwrap();
    let drag = |overlay: &mut Document, from: (f32, f32), to: (f32, f32)| {
        let button = Button::Primary;
        let at = |p: (f32, f32)| Pointer::mouse(p.0, p.1);
        overlay.input(User::FIRST, Input::PointerMove(at(from)));
        overlay.input(
            User::FIRST,
            Input::PointerDown {
                pointer: at(from),
                button,
            },
        );
        let mid = ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0);
        overlay.input(User::FIRST, Input::PointerMove(at(mid)));
        overlay.input(User::FIRST, Input::PointerMove(at(to)));
        overlay.input(
            User::FIRST,
            Input::PointerUp {
                pointer: at(to),
                button,
            },
        );
    };
    let click = |overlay: &mut Document, id: &str| {
        let r = rect(overlay, id);
        let p = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        drag(overlay, p, p);
    };
    assert_eq!(panel.place(), PanelPlace::Docked);
    let docked = rect(&overlay, "inspector");
    assert_eq!(docked.right(), 800.0, "docked down the right edge");

    let bar = rect(&overlay, "inspector-bar");
    let grab = (bar.x + 30.0, bar.y + 10.0);
    drag(&mut overlay, grab, (grab.0 - 300.0, grab.1 + 120.0));
    frame(&mut overlay, &mut panel, &page);
    frame(&mut overlay, &mut panel, &page);
    let PanelPlace::Floating(r) = panel.place() else {
        panic!("the bar tears the panel off")
    };
    assert_eq!(
        overlay.page_selection(User::FIRST),
        None,
        "dragging the bar selects no text"
    );
    let drawn = rect(&overlay, "inspector");
    assert_eq!(
        (drawn.x, drawn.y, drawn.w, drawn.h),
        (r.x, r.y, r.w, r.h),
        "drawn where it floats"
    );
    let bar = rect(&overlay, "inspector-bar");
    assert!(
        (bar.x + 30.0 - (grab.0 - 300.0)).abs() < 1.0,
        "the bar stays under the pointer"
    );
    assert!(
        overlay
            .selector(overlay.element_by_id("inspector").unwrap())
            .contains("floating")
    );

    // Each edge and corner sizes it, the sides it doesn't move staying put.
    let edge = |overlay: &Document, class: &str| {
        let tree = overlay.tree();
        let n = tree
            .descendants(overlay.element_by_id("inspector").unwrap())
            .find(|&n| overlay.selector(n) == format!("div.ru-edge.{class}"))
            .unwrap();
        let r = overlay.element_rect(n).unwrap();
        (r.x + r.w / 2.0, r.y + r.h / 2.0)
    };
    let corner = edge(&overlay, "se");
    drag(&mut overlay, corner, (corner.0 + 50.0, corner.1 - 400.0));
    frame(&mut overlay, &mut panel, &page);
    frame(&mut overlay, &mut panel, &page);
    let PanelPlace::Floating(sized) = panel.place() else {
        panic!("still floating")
    };
    assert_eq!(sized.w, r.w + 50.0);
    assert_eq!(sized.h, 180.0, "no smaller than its least height");
    let corner = edge(&overlay, "nw");
    drag(&mut overlay, corner, (corner.0 - 20.0, corner.1 - 30.0));
    frame(&mut overlay, &mut panel, &page);
    let PanelPlace::Floating(grown) = panel.place() else {
        panic!("still floating")
    };
    assert_eq!(
        (grown.x, grown.y, grown.right(), grown.bottom()),
        (sized.x - 20.0, sized.y - 30.0, sized.right(), sized.bottom()),
        "the top left corner moves its own sides"
    );
    let side = edge(&overlay, "w");
    drag(&mut overlay, side, (side.0 + 2000.0, side.1));
    frame(&mut overlay, &mut panel, &page);
    let PanelPlace::Floating(thin) = panel.place() else {
        panic!("still floating")
    };
    assert_eq!(
        (thin.w, thin.right()),
        (260.0, grown.right()),
        "no narrower than its least width"
    );

    // Off the screen's edge, it keeps enough of its bar on screen to grab.
    let bar = rect(&overlay, "inspector-bar");
    drag(&mut overlay, (bar.x + 30.0, bar.y + 10.0), (2000.0, -500.0));
    frame(&mut overlay, &mut panel, &page);
    let PanelPlace::Floating(off) = panel.place() else {
        panic!("still floating")
    };
    assert!(off.x <= 800.0 - 48.0 && off.y >= 0.0, "{off:?} keeps its bar on screen");

    click(&mut overlay, "inspector-place");
    frame(&mut overlay, &mut panel, &page);
    frame(&mut overlay, &mut panel, &page);
    assert_eq!(panel.place(), PanelPlace::Docked);
    assert_eq!(rect(&overlay, "inspector"), docked, "docked where it was");
    assert!(!panel.take_close_request());

    // Docked, its left edge sizes it.
    let side = edge(&overlay, "w");
    drag(&mut overlay, side, (side.0 - 120.0, side.1));
    frame(&mut overlay, &mut panel, &page);
    frame(&mut overlay, &mut panel, &page);
    let wider = rect(&overlay, "inspector");
    assert_eq!(
        (wider.w, wider.right()),
        (docked.w + 120.0, 800.0),
        "wider by its left edge"
    );

    // Expand fills the window with it, as a whole tool, and Restore docks it again.
    click(&mut overlay, "inspector-full");
    frame(&mut overlay, &mut panel, &page);
    frame(&mut overlay, &mut panel, &page);
    assert_eq!(panel.place(), PanelPlace::Full);
    assert_eq!(rect(&overlay, "inspector"), Rect::new(0.0, 0.0, 800.0, 600.0));
    assert!(
        panel.contains(&overlay, 10.0, 10.0),
        "it takes the whole window's pointer"
    );
    click(&mut overlay, "inspector-full");
    frame(&mut overlay, &mut panel, &page);
    frame(&mut overlay, &mut panel, &page);
    assert_eq!(panel.place(), PanelPlace::Docked);
    assert_eq!(rect(&overlay, "inspector"), wider);

    // Its Window button shows only for a host that can open one.
    let hidden = |overlay: &Document, id: &str| overlay.selector(overlay.element_by_id(id).unwrap()).contains("none");
    assert!(hidden(&overlay, "inspector-window"));
    panel.set_windows(true);
    frame(&mut overlay, &mut panel, &page);
    assert!(!hidden(&overlay, "inspector-window"));
    click(&mut overlay, "inspector-window");
    frame(&mut overlay, &mut panel, &page);
    frame(&mut overlay, &mut panel, &page);
    assert_eq!(panel.place(), PanelPlace::Window);
    assert_eq!(rect(&overlay, "inspector"), Rect::new(0.0, 0.0, 800.0, 600.0));
    assert!(hidden(&overlay, "inspector-place") && hidden(&overlay, "inspector-full"));
    click(&mut overlay, "inspector-window");
    frame(&mut overlay, &mut panel, &page);
    assert_eq!(panel.place(), PanelPlace::Docked, "back into the page");

    click(&mut overlay, "inspector-close");
    frame(&mut overlay, &mut panel, &page);
    assert!(panel.take_close_request());
    assert!(!panel.take_close_request(), "asked once");
}

#[test]
fn widgets_built_in_code_show_the_line_that_built_them_and_their_containers() {
    let mut page = Document::new();
    let mut ui = Ui::new(&mut page);
    let root = ui.root();
    let on = ui.var(false);
    let top = line!();
    ui! { &mut ui, &mut page, root; [on]
        window("Settings") {
            group() {
                checkbox("Muted", on)
            }
        }
    }
    ui.update(&mut page);
    page.update(viewport());
    let tree = page.tree();
    let find = |class: &str| {
        tree.descendants(tree.root())
            .find(|&n| page.selector(n).contains(class))
            .unwrap()
    };
    let check = find(".ru-check");
    let d = details(&page, check);
    assert!(d.built.own);
    let site = d.built.site.as_ref().unwrap();
    assert!(site.file.ends_with("tests.rs"));
    assert_eq!(site.line, top + 4);
    let chain: Vec<u32> = d.built.chain.iter().map(|(_, s)| s.line).collect();
    assert_eq!(chain, [top + 3, top + 2]);
    assert!(d.built.chain[1].0.contains("ru-window"));
    // A widget's part says it's part of the widget, and the outline shows only widgets' own sites.
    let part = tree
        .descendants(check)
        .find(|&n| n != check && tree.element(n).is_some())
        .unwrap();
    let p = details(&page, part);
    assert!(!p.built.own);
    assert_eq!(p.built.site, d.built.site);
    let lines = outline(&page);
    let line = |n: NodeId| lines.iter().find(|l| l.node == n).unwrap().site.clone();
    assert_eq!(line(check), format!("tests.rs:{}:17", top + 4));
    assert_eq!(line(part), "");
    // The panel says so.
    let (mut panel, mut r) = panel();
    r.select(Some(check));
    r.inspect(&page);
    r.update(&mut panel);
    let shown = |what: &str| {
        let t = panel.tree();
        t.descendants(t.root())
            .any(|n| t.get(n).and_then(|n| n.text()).is_some_and(|t| t.contains(what)))
    };
    assert!(shown(&format!("Built at {}", full_site(site))), "{site}");
    assert!(shown("In div.ru-group"));
}

/// The outline folds like a tree: arrows close and open rows, a pick opens the rows it's in, the filter keeps
/// matches and the rows they're in, and the arrow keys walk the rows shown.
#[test]
fn the_outline_folds_filters_and_walks_with_the_arrow_keys() {
    let page = page();
    let (mut panel, mut r) = panel();
    r.inspect(&page);
    r.update(&mut panel);
    panel.update(viewport());
    assert_eq!(r.rows().len(), outline(&page).len(), "every row shows at first");
    let row_of = |panel: &Document, start: &str| {
        let tree = panel.tree();
        tree.descendants(tree.root())
            .find(|&n| {
                panel.selector(n).contains("rf-line")
                    && tree
                        .descendants(n)
                        .any(|t| tree.get(t).and_then(|t| t.text()).is_some_and(|t| t.starts_with(start)))
            })
            .unwrap()
    };
    let click = |panel: &mut Document, node: NodeId| {
        let at = panel.element_rect(node).unwrap();
        let p = Pointer::mouse(at.x + at.w / 2.0, at.y + at.h / 2.0);
        let button = Button::Primary;
        panel.input(User::FIRST, Input::PointerMove(p));
        panel.input(User::FIRST, Input::PointerDown { pointer: p, button });
        panel.input(User::FIRST, Input::PointerUp { pointer: p, button });
    };
    let app = page.element_by_id("app").unwrap();
    let title = page.element_by_id("title").unwrap();
    let arrow = panel
        .tree()
        .children(row_of(&panel, "main#app"))
        .find(|&n| panel.selector(n).contains("rf-arrow"))
        .unwrap();
    click(&mut panel, arrow);
    r.update(&mut panel);
    panel.update(viewport());
    let rows = r.rows();
    assert!(rows.iter().any(|l| l.node == app && !l.open), "main is closed");
    assert!(!rows.iter().any(|l| l.node == title), "what's in it is hidden");
    assert_eq!(r.selected(), None, "the arrow doesn't pick");

    r.select(Some(title));
    r.update(&mut panel);
    assert!(
        r.rows().iter().any(|l| l.node == title),
        "a pick opens the rows it's in"
    );

    r.set_filter("CARD");
    r.update(&mut panel);
    let rows = r.rows();
    let card = rows
        .iter()
        .find(|l| l.label.starts_with("div.card"))
        .expect("the match shows");
    assert!(!card.dim);
    assert!(
        rows.iter().any(|l| l.node == app && l.dim),
        "the rows it's in show dimmed"
    );
    assert!(rows.iter().any(|l| l.node == title), "the picked row stays");
    assert!(
        !rows.iter().any(|l| l.label.starts_with("span")),
        "rows that don't match go"
    );
    r.set_filter("");
    r.update(&mut panel);
    panel.update(viewport());

    // Picking main from the outline, Down picks the row after it and Left goes back out.
    let pick = panel
        .tree()
        .children(row_of(&panel, "main#app"))
        .find(|&n| panel.selector(n).contains("rf-pick"))
        .unwrap();
    click(&mut panel, pick);
    r.update(&mut panel);
    assert_eq!(r.selected(), Some(app));
    let key = |panel: &mut Document, k: &str| {
        panel.input(User::FIRST, Input::Key(KeyEvent::down(k, k)));
        panel.input(User::FIRST, Input::Key(KeyEvent::up(k, k)));
    };
    key(&mut panel, "ArrowDown");
    r.update(&mut panel);
    assert_eq!(r.selected(), Some(title));
    key(&mut panel, "ArrowLeft");
    r.update(&mut panel);
    assert_eq!(r.selected(), Some(app));
    key(&mut panel, "ArrowLeft");
    r.update(&mut panel);
    assert!(
        r.rows().iter().any(|l| l.node == app && !l.open),
        "Left closes an open row"
    );
    key(&mut panel, "ArrowRight");
    r.update(&mut panel);
    assert!(r.rows().iter().any(|l| l.node == title), "Right opens it again");
}

/// Clicking where the picked element was authored asks the host to open it in the developer's editor, once.
#[test]
fn clicking_a_source_line_asks_the_host_to_open_it() {
    let page = page();
    let (mut panel, mut r) = panel();
    let title = page.element_by_id("title").unwrap();
    r.select(Some(title));
    r.inspect(&page);
    r.update(&mut panel);
    panel.update(viewport());
    let tree = panel.tree();
    let line = tree
        .descendants(tree.root())
        .find(|&n| {
            panel.selector(n).contains("rf-site")
                && !panel.selector(n).contains("none")
                && tree.descendants(n).any(|t| {
                    tree.get(t)
                        .and_then(|t| t.text())
                        .is_some_and(|t| t.starts_with("Authored at app.html:2:"))
                })
        })
        .expect("the markup line is a link");
    assert_eq!(r.take_open_request(), None);
    let at = panel.element_rect(line).unwrap();
    let p = Pointer::mouse(at.x + 4.0, at.y + at.h / 2.0);
    let button = Button::Primary;
    panel.input(User::FIRST, Input::PointerMove(p));
    panel.input(User::FIRST, Input::PointerDown { pointer: p, button });
    panel.input(User::FIRST, Input::PointerUp { pointer: p, button });
    r.update(&mut panel);
    let site = r.take_open_request().expect("asked to open");
    assert_eq!((&*site.file, site.line), ("app.html", 2));
    assert!(site.column > 0);
    assert_eq!(r.take_open_request(), None, "asked once");
}

/// With **Widgets only**, the outline is the widgets the code built, nested as they are, and a pick on a part
/// of one selects the widget.
#[test]
fn widgets_only_shows_the_code_built_widgets_and_picks_them_whole() {
    let mut page = Document::new();
    let mut ui = Ui::new(&mut page);
    let root = ui.root();
    let on = ui.var(false);
    ui! { &mut ui, &mut page, root; [on]
        window("Settings") {
            group() {
                checkbox("Muted", on)
            }
        }
    }
    ui.update(&mut page);
    page.update(viewport());
    let (mut panel, mut r) = panel();
    r.inspect(&page);
    r.set_widgets_only(true);
    r.update(&mut panel);
    let rows = r.rows();
    let depths: Vec<u16> = rows.iter().map(|l| l.depth).collect();
    assert_eq!(depths, [0, 1, 2], "window > group > checkbox: {rows:?}");
    assert!(rows.iter().all(|l| !l.site.is_empty()));
    let widgets: Vec<NodeId> = rows.iter().map(|l| l.node).collect();
    let tree = page.tree();
    let centre = |r: Rect| (r.x + r.w / 2.0, r.y + r.h / 2.0);
    // An element under the pointer that's a part of a widget, not one itself.
    let (part, (x, y)) = tree
        .descendants(widgets[0])
        .filter(|n| tree.element(*n).is_some() && !widgets.contains(n))
        .find_map(|n| {
            let at = centre(page.element_rect(n)?);
            (page.hit_test(at.0, at.1) == Some(n)).then_some((n, at))
        })
        .expect("the window has a part under the pointer");
    let picked = r.pick(&page, x, y).unwrap();
    assert!(widgets.contains(&picked), "the widget, not its part");
    assert!(tree.ancestors(part).any(|a| a == picked));
    r.set_widgets_only(false);
    r.update(&mut panel);
    assert!(r.rows().len() > 3, "every element again");
}

/// A host that scrolls the page itself says how far, and picks land on what's drawn under the pointer.
#[test]
fn picks_add_the_page_offset_the_host_scrolls_by() {
    let mut page = Document::from_html(
        "tall.html",
        "<body style='margin:0'><div id=a style='height:100px'></div><div id=b style='height:100px'></div></body>",
    );
    page.update(viewport());
    let (mut overlay, mut panel) = InspectorPanel::create(&mut page);
    panel.sync(&mut overlay, &page, PageUpdate::Changed, 0.0);
    overlay.update(viewport());
    let mut input = InspectorInput::default();
    input.set_page_offset(0.0, 100.0);
    panel.start_picking();
    let p = Pointer::mouse(20.0, 20.0);
    let route =
        |input: &mut InspectorInput, page: &mut Document, overlay: &mut Document, panel: &mut InspectorPanel, e| {
            input.route(
                page,
                Some(InspectorOverlay {
                    document: overlay,
                    panel,
                }),
                e,
            )
        };
    route(&mut input, &mut page, &mut overlay, &mut panel, Input::PointerMove(p));
    assert_eq!(
        panel.selected(),
        page.element_by_id("b"),
        "hovering picks what's 100 px further down"
    );
    route(
        &mut input,
        &mut page,
        &mut overlay,
        &mut panel,
        Input::PointerDown {
            pointer: p,
            button: Button::Primary,
        },
    );
    route(
        &mut input,
        &mut page,
        &mut overlay,
        &mut panel,
        Input::PointerUp {
            pointer: p,
            button: Button::Primary,
        },
    );
    assert_eq!(panel.selected(), page.element_by_id("b"));
    assert!(!panel.picking());
}

/// Pointing at a row of the outline shows where its element is on the page, dashed, and leaving the outline
/// shows the pick again.
#[test]
fn pointing_at_an_outline_row_shows_its_element_on_the_page() {
    let mut page = Document::from_html(
        "two.html",
        "<body style='margin:0'><div id=a style='height:40px'></div><div id=b style='height:60px'></div></body>",
    );
    page.update(viewport());
    let (a, b) = (page.element_by_id("a").unwrap(), page.element_by_id("b").unwrap());
    let (mut overlay, mut panel) = InspectorPanel::create(&mut page);
    let frame = |overlay: &mut Document, panel: &mut InspectorPanel, page: &Document| {
        panel.sync(overlay, page, PageUpdate::Unchanged, 0.0);
        overlay.update(viewport());
    };
    frame(&mut overlay, &mut panel, &page);
    panel.pick(&page, 5.0, 5.0);
    assert_eq!(panel.selected(), Some(a));
    frame(&mut overlay, &mut panel, &page);
    frame(&mut overlay, &mut panel, &page);
    assert_eq!(panel.highlight_rect(), page.element_rect(a));
    let i = panel.reflector.rows().iter().position(|l| l.node == b).unwrap();
    let (row, _) = tree::row(&overlay, i).unwrap();
    let at = overlay.element_rect(row).unwrap();
    let p = Pointer::mouse(at.x + at.w - 4.0, at.y + at.h / 2.0);
    overlay.input(User::FIRST, Input::PointerMove(p));
    frame(&mut overlay, &mut panel, &page);
    assert_eq!(
        panel.highlight_rect(),
        page.element_rect(b),
        "the pointed row's element"
    );
    let highlight = overlay.element_by_id("highlight").unwrap();
    assert!(overlay.selector(highlight).contains("pointed"));
    assert_eq!(panel.selected(), Some(a), "pointing doesn't pick");
    overlay.input(User::FIRST, Input::PointerLeave(p));
    frame(&mut overlay, &mut panel, &page);
    assert_eq!(panel.highlight_rect(), page.element_rect(a), "the pick again");
    assert!(!overlay.selector(highlight).contains("pointed"));
}

/// A window an app moves with a translate, as `ruin::im`'s are dragged, is outlined where it's drawn, not where it's
/// laid out: the pick's outline, a pointed row's, and the details' position.
#[test]
fn outlines_follow_a_translated_window() {
    let mut page = Document::from_html(
        "windows.html",
        "<body style='margin:0'><div id=w style='width:100px;height:50px'><p id=p style='margin:0'>Title</p></div>\
         <div id=b style='height:20px'></div></body>",
    );
    page.update(viewport());
    let (w, p, b) = (
        page.element_by_id("w").unwrap(),
        page.element_by_id("p").unwrap(),
        page.element_by_id("b").unwrap(),
    );
    let laid = page.element_rect(w).unwrap();
    page.set_translate(w, Some((300.0, 200.0)));
    page.update(viewport());
    let (mut overlay, mut panel) = InspectorPanel::create(&mut page);
    let frame = |overlay: &mut Document, panel: &mut InspectorPanel, page: &Document| {
        panel.sync(overlay, page, PageUpdate::Unchanged, 0.0);
        overlay.update(viewport());
    };
    frame(&mut overlay, &mut panel, &page);
    // A pick where the window is drawn finds it, and its outline is there too.
    panel.pick(&page, 305.0, 205.0);
    assert_eq!(panel.selected(), Some(p));
    frame(&mut overlay, &mut panel, &page);
    frame(&mut overlay, &mut panel, &page);
    let drawn = page.drawn_rect(p).unwrap();
    assert_eq!((drawn.x, drawn.y), (300.0, 200.0));
    assert_eq!(panel.highlight_rect(), Some(drawn));
    assert_eq!(details(&page, p).rect, Some(drawn));
    // Pointing at the window's row outlines where it's drawn.
    let i = panel.reflector.rows().iter().position(|l| l.node == w).unwrap();
    let (row, _) = tree::row(&overlay, i).unwrap();
    let at = overlay.element_rect(row).unwrap();
    overlay.input(
        User::FIRST,
        Input::PointerMove(Pointer::mouse(at.x + at.w - 4.0, at.y + at.h / 2.0)),
    );
    frame(&mut overlay, &mut panel, &page);
    let shown = panel.highlight_rect().unwrap();
    assert_eq!((shown.x, shown.y, shown.w), (laid.x + 300.0, laid.y + 200.0, laid.w));
    // What isn't moved stays where it's laid out.
    assert_eq!(page.drawn_rect(b), page.element_rect(b));
}

/// With **Painted** on, a pick finds a label the pointer passes through; off, what's under it.
#[test]
fn painted_picks_find_what_the_pointer_passes_through() {
    let mut page = Document::from_html(
        "hud.html",
        "<body style='margin:0'><div id=map style='height:200px'></div>\
         <p id=label style='position:absolute;left:0;top:0;margin:0;width:80px;height:20px;pointer-events:none'>N</p></body>",
    );
    page.update(viewport());
    let (mut panel, mut r) = panel();
    r.inspect(&page);
    r.update(&mut panel);
    assert_eq!(r.pick(&page, 10.0, 10.0), page.element_by_id("map"));
    r.set_pick_painted(true);
    assert_eq!(r.pick(&page, 10.0, 10.0), page.element_by_id("label"));
}

/// With **Focus** on, the selection follows the page's keyboard focus; a pick in between holds until focus moves.
#[test]
fn focus_mode_follows_the_page_focus() {
    let mut page = Document::from_html(
        "form.html",
        "<button id=a>A</button><button id=b>B</button><p id=c>text</p>",
    );
    page.update(viewport());
    let (a, b, c) = (
        page.element_by_id("a").unwrap(),
        page.element_by_id("b").unwrap(),
        page.element_by_id("c").unwrap(),
    );
    let (mut panel, mut r) = panel();
    r.set_follow_focus(true);
    page.focus(User::FIRST, Some(a), FocusFrom::Keyboard);
    page.update(viewport());
    r.inspect(&page);
    assert_eq!(r.selected(), Some(a));
    r.select(Some(c));
    r.update(&mut panel);
    assert!(!r.refresh_events(&page), "a pick holds while focus stays");
    assert_eq!(r.selected(), Some(c));
    page.focus(User::FIRST, Some(b), FocusFrom::Keyboard);
    assert!(r.refresh_events(&page), "focus moved");
    assert_eq!(r.selected(), Some(b));
    r.set_follow_focus(false);
    page.focus(User::FIRST, Some(a), FocusFrom::Keyboard);
    assert!(!r.refresh_events(&page));
    assert_eq!(r.selected(), Some(b), "off, the selection stays");
}

/// The details say what an element is right now: focused or focusable, disabled, hidden, clipping, passing the
/// pointer through.
#[test]
fn details_say_the_state_of_an_element() {
    let mut page = Document::from_html(
        "state.html",
        "<button id=a>A</button><button id=b disabled>B</button>\
         <div id=c style='overflow:hidden;pointer-events:none'>c</div><p id=d style='visibility:hidden'>d</p>",
    );
    page.update(viewport());
    let id = |n: &str| page.element_by_id(n).unwrap();
    let (a, b, c, d) = (id("a"), id("b"), id("c"), id("d"));
    assert_eq!(details(&page, a).state, ["focusable"]);
    assert_eq!(details(&page, b).state, ["disabled"]);
    assert_eq!(details(&page, c).state, ["clips", "passes the pointer"]);
    assert_eq!(details(&page, d).state, ["hidden"]);
    page.focus(User::FIRST, Some(a), FocusFrom::Keyboard);
    page.update(viewport());
    assert_eq!(details(&page, a).state, ["focused"]);
}
