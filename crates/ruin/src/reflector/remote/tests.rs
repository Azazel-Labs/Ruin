use super::*;
use crate::document::{FocusFrom, Input, KeyEvent, Pointer, User, Viewport};
use crate::reflector::outline;
use crate::remote::{Device, PageFrame, pipe};

const PAGE: Viewport = Viewport {
    width: 400.0,
    height: 300.0,
    auto_height: false,
};
const WINDOW: Viewport = Viewport {
    width: 1200.0,
    height: 700.0,
    auto_height: false,
};

/// An app, and the inspector of it in a window.
struct Both {
    device: Device,
    pages: Vec<(&'static str, Document)>,
    doc: Document,
    inspector: RemoteInspector,
}

impl Both {
    fn new(pages: Vec<(&'static str, Document)>) -> Both {
        let (a, b) = pipe();
        let mut doc = RemoteInspector::document();
        let inspector = RemoteInspector::mount(&mut doc, Viewer::new(b, None));
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        Both {
            device: Device::new("My game", a),
            pages,
            doc,
            inspector,
        }
    }

    fn frames(&mut self, n: usize) {
        for _ in 0..n {
            for (name, page) in &mut self.pages {
                page.update(PAGE);
                self.device.follow(name, page, PageFrame::new(1.0));
            }
            self.device.poll();
            self.inspector.update(&mut self.doc);
            self.doc.update(WINDOW);
        }
    }

    fn text(&self, id: &str) -> String {
        let n = self.doc.element_by_id(id).unwrap();
        text_of(&self.doc, n)
    }

    fn click(&mut self, x: f32, y: f32) {
        let pointer = Pointer::mouse(x, y);
        let button = crate::document::Button::Primary;
        self.doc.input(User::FIRST, Input::PointerMove(pointer));
        self.doc.input(User::FIRST, Input::PointerDown { pointer, button });
        self.doc.input(User::FIRST, Input::PointerUp { pointer, button });
    }
}

fn text_of(doc: &Document, node: NodeId) -> String {
    let tree = doc.tree();
    tree.descendants(node).filter_map(|n| tree.get(n)?.text()).collect()
}

fn page(color: &str) -> Document {
    Document::from_html(
        "hud.html",
        &format!(
            r#"<body style="margin: 0; background: {color}"><div id="box" style="position: absolute; left: 100px; top: 50px;
            width: 80px; height: 40px; background: red"></div></body>"#
        ),
    )
}

#[test]
fn it_shows_the_devices_frame_to_point_at() {
    let mut both = Both::new(vec![("hud", page("teal"))]);
    assert_eq!(both.text("status"), "Waiting for the device to answer.");
    both.frames(8);
    assert_eq!(both.text("app"), "My game");
    assert_eq!(both.text("status"), "hud · 400x300 at 1x");
    let frame = both.doc.element_by_id("frame").unwrap();
    let r = both.doc.element_rect(frame).unwrap();
    assert_eq!((r.w, r.h), (400.0, 300.0));
    // Its picture is the page's.
    let shown = both.doc.frame(WINDOW);
    let image = both.doc.render(&shown, 1.0);
    let at = |x: f32, y: f32| {
        let i = ((r.y + y) as usize * image.width as usize + (r.x + x) as usize) * 4;
        [image.pixels[i], image.pixels[i + 1], image.pixels[i + 2]]
    };
    assert_eq!((at(10.0, 10.0), at(140.0, 70.0)), ([0, 128, 128], [255, 0, 0]));
    // Clicked, the point's draws are listed.
    both.click(r.x + 140.0, r.y + 70.0);
    both.frames(3);
    let side = both.doc.element_by_id("reflector").unwrap();
    let said = text_of(&both.doc, side);
    assert!(said.contains("div#box") && said.contains("Pixel 140, 70"), "{said}");
}

#[test]
fn it_picks_among_the_apps_pages_and_goes_on_when_the_app_is_back() {
    let mut both = Both::new(vec![("hud", page("teal")), ("menu", page("navy"))]);
    both.frames(8);
    let pages = both.doc.element_by_id("pages").unwrap();
    let menu = both.doc.tree().children(pages).nth(1).unwrap();
    assert_eq!(text_of(&both.doc, menu), "menu");
    let r = both.doc.element_rect(menu).unwrap();
    both.click(r.x + 4.0, r.y + 4.0);
    both.frames(8);
    assert_eq!(both.text("status"), "menu · 400x300 at 1x");
    // The app ends.
    let (a, b) = pipe();
    both.device = Device::new("My game", a);
    both.frames(2);
    assert!(matches!(both.inspector.ended(), Some(RemoteEnd::Closed(_))));
    assert!(
        both.text("status").starts_with("Not connected"),
        "{}",
        both.text("status")
    );
    // It's back, and the same page is looked into.
    both.inspector.reconnect(Viewer::new(b, None));
    both.pages.reverse();
    both.pages.insert(0, ("title", page("black")));
    both.frames(8);
    assert_eq!(both.text("status"), "menu · 400x300 at 1x");
}

#[test]
fn it_shows_the_elements_and_what_is_picked_changing() {
    let mut both = Both::new(vec![("hud", page("teal"))]);
    both.frames(10);
    let rows = both.inspector.reflector().rows();
    assert_eq!(rows, outline(&both.pages[0].1));
    // A click on the frame asks the device what's there.
    let frame = both.doc.element_by_id("frame").unwrap();
    let r = both.doc.element_rect(frame).unwrap();
    both.click(r.x + 140.0, r.y + 70.0);
    both.frames(6);
    let hud = &both.pages[0].1;
    let node = hud.element_by_id("box").unwrap();
    assert_eq!(both.inspector.reflector().selected(), Some(node));
    both.inspector.reflector().show_section(sections::PROPERTIES);
    both.frames(3);
    let said = |both: &Both| {
        let side = both.doc.element_by_id("reflector").unwrap();
        text_of(&both.doc, side)
    };
    assert!(said(&both).contains("80 × 40 at 100, 50"), "{}", said(&both));
    // Its outline is drawn over the frame.
    let mark = both.doc.element_by_id("mark").unwrap();
    let m = both.doc.element_rect(mark).unwrap();
    assert_eq!((m.x - r.x, m.y - r.y, m.w, m.h), (100.0, 50.0, 80.0, 40.0));
    // The app moves it.
    both.pages[0].1.set_attr(
        node,
        "style",
        Some("position: absolute; left: 10px; top: 20px; width: 60px; height: 30px"),
    );
    std::thread::sleep(std::time::Duration::from_millis(120));
    both.frames(4);
    assert!(said(&both).contains("60 × 30 at 10, 20"), "{}", said(&both));
    // And takes it away.
    both.pages[0].1.remove(node).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(260));
    both.frames(6);
    assert_eq!(both.inspector.reflector().selected(), None);
    assert!(both.inspector.reflector().rows().iter().all(|l| l.node != node));
}

/// The page's files are saved on the device while it's inspected from here.
#[test]
fn a_page_loaded_again_there_keeps_the_rows_closed_and_what_was_picked() {
    let menu = |color: &str| {
        let html =
            format!("<style>p {{ color: {color} }}</style><body><div id=menu><p>Play</p></div><p id=note>Note</p>");
        Document::from_html("hud.html", &html)
    };
    let mut both = Both::new(vec![("hud", menu("red"))]);
    both.frames(8);
    let id = |both: &Both, id: &str| both.pages[0].1.element_by_id(id);
    let (closed, note) = (id(&both, "menu").unwrap(), id(&both, "note"));
    _ = both.inspector.reflector().set_open(closed, false);
    both.inspector.reflector().select(note);
    both.frames(8);
    let rows = |both: &mut Both| -> Vec<String> {
        let rows = both.inspector.reflector().rows();
        rows.into_iter().map(|l| l.label).collect()
    };
    let before = rows(&mut both);
    assert!(
        before.len() > 2 && !before.iter().any(|l| l.contains("Play")),
        "{before:?}"
    );
    both.pages[0].1 = menu("blue");
    both.frames(8);
    assert_eq!(rows(&mut both), before);
    assert_ne!(id(&both, "note"), note);
    assert_eq!(both.inspector.reflector().selected(), id(&both, "note"));
}

#[test]
fn it_records_the_devices_frames() {
    let mut both = Both::new(vec![("hud", page("teal"))]);
    both.frames(10);
    assert!(both.inspector.reflector().cost_report().is_none());
    both.inspector.reflector().show_section(sections::COST);
    both.frames(10);
    let report = both.inspector.reflector().cost_report().expect("counted").clone();
    let labels: Vec<_> = report
        .elements
        .iter()
        .filter_map(|e| Some(e.element.as_ref()?.label.as_str()))
        .collect();
    assert!(labels.contains(&"div#box"), "{labels:?}");
    // Recording, every frame is kept and some have costs.
    both.inspector.reflector().set_recording(true);
    both.frames(60);
    both.inspector.reflector().set_recording(false);
    both.frames(1);
    let frames = both.inspector.reflector().recorder().frames().clone();
    assert!(frames.len() > 50, "{}", frames.len());
    let numbers: Vec<u64> = frames.iter().map(|f| f.frame).collect();
    assert!(numbers.windows(2).all(|w| w[1] == w[0] + 1), "{numbers:?}");
    let with_costs = frames.iter().position(|f| f.counted()).unwrap();
    both.inspector.reflector().show_recorded(Some(with_costs));
    both.frames(2);
    // Picked on the frame, the element is found in the recorded one.
    let frame = both.doc.element_by_id("frame").unwrap();
    let r = both.doc.element_rect(frame).unwrap();
    both.click(r.x + 140.0, r.y + 70.0);
    both.frames(2);
    let node = both.pages[0].1.element_by_id("box");
    assert_eq!(both.inspector.reflector().selected(), node);
    // One whose costs weren't counted says so.
    let without = frames.iter().position(|f| !f.counted()).unwrap();
    both.inspector.reflector().show_recorded(Some(without));
    both.frames(2);
    let side = both.doc.element_by_id("reflector").unwrap();
    assert!(text_of(&both.doc, side).contains("what it cost wasn't counted"));
    // Closed, the device is asked for nothing more.
    both.inspector.reflector().show_recorded(None);
    both.inspector.reflector().show_section(sections::DRAW);
    both.frames(4);
    assert!(!both.inspector.needs.cost.frames);
}

#[test]
fn it_lists_what_happens_in_the_page_there() {
    let mut both = Both::new(vec![("hud", page("teal"))]);
    both.frames(10);
    let click = |both: &mut Both| {
        let page = &mut both.pages[0].1;
        let pointer = Pointer::mouse(140.0, 70.0);
        let button = crate::document::Button::Primary;
        page.input(User::FIRST, Input::PointerDown { pointer, button });
        page.input(User::FIRST, Input::PointerUp { pointer, button });
        both.frames(4);
    };
    let said = |both: &Both| text_of(&both.doc, both.doc.element_by_id("reflector").unwrap());
    // Nothing is asked for, or told, before the section is shown.
    click(&mut both);
    assert!(!both.inspector.needs.events);
    both.inspector.reflector().show_section(sections::EVENTS);
    both.frames(4);
    assert!(
        said(&both).contains("0 shown / 0 retained; 0 discarded"),
        "{}",
        said(&both)
    );
    click(&mut both);
    assert!(said(&both).contains("user 1 Press"), "{}", said(&both));
    assert!(said(&both).contains("div#box"), "{}", said(&both));
    // It goes on while another section is shown.
    let shown = |both: &mut Both| both.inspector.reflector().trace.listed();
    let first = shown(&mut both);
    both.inspector.reflector().show_section(sections::DRAW);
    click(&mut both);
    both.inspector.reflector().show_section(sections::EVENTS);
    both.frames(2);
    assert!(shown(&mut both) > first);
    // Another page's history is its own.
    both.inspector.reflector().page_gone();
    both.frames(1);
    assert_eq!(shown(&mut both), 0);
}

#[test]
fn while_pick_is_on_what_is_under_the_pointer_is_picked() {
    let mut both = Both::new(vec![(
        "hud",
        Document::from_html(
            "hud.html",
            r#"<body style="margin: 0"><p id="top" style="margin: 0; height: 40px"></p><div id="box" style="height: 60px"></div></body>"#,
        ),
    )]);
    both.frames(10);
    let r = both.doc.element_rect(both.doc.element_by_id("frame").unwrap()).unwrap();
    let point = |both: &mut Both, x: f32, y: f32| {
        let at = Pointer::mouse(r.x + x, r.y + y);
        both.doc.input(User::FIRST, Input::PointerMove(at));
        both.frames(6);
        both.inspector.reflector().selected()
    };
    let there = |both: &Both, id: &str| both.pages[0].1.element_by_id(id);
    assert_eq!(point(&mut both, 140.0, 70.0), None, "Pick is off");
    both.inspector.reflector().start_picking();
    let (page_box, top) = (there(&both, "box"), there(&both, "top"));
    assert_eq!(point(&mut both, 141.0, 70.0), page_box);
    assert_eq!(point(&mut both, 10.0, 10.0), top);
    // Off the frame, what was picked stays.
    assert_eq!(point(&mut both, -10.0, 10.0), top);
    assert!(both.inspector.reflector().picking());
    // A click keeps what's there.
    both.click(r.x + 140.0, r.y + 70.0);
    both.frames(6);
    assert_eq!(point(&mut both, 10.0, 10.0), page_box);
    assert!(!both.inspector.reflector().picking());
}

#[test]
fn only_files_here_are_opened() {
    let site = |file: &str| CodeSite {
        file: file.to_owned().into(),
        line: 3,
        column: 1,
        function: None,
    };
    // Tests run in the crate's folder.
    assert_eq!(file_here(site("src/lib.rs")), Ok(site("src/lib.rs")));
    for file in [
        "--wait",
        "-g",
        r"\\server\share\a.rs",
        "//server/a.rs",
        "src/nowhere.rs",
        "src",
        "",
    ] {
        assert!(file_here(site(file)).is_err(), "{file}");
    }
}

#[test]
fn what_is_typed_changes_the_page_there() {
    let mut both = Both::new(vec![("hud", page("teal"))]);
    both.frames(10);
    let node = both.pages[0].1.element_by_id("box").unwrap();
    assert_eq!(both.text("target"), "Nothing picked");
    both.inspector.reflector().select(Some(node));
    both.frames(6);
    assert_eq!(both.text("target"), "div#box");
    let field = both.doc.element_by_id("change").unwrap();
    let enter = |both: &mut Both, text: &str| {
        both.doc.focus(User::FIRST, Some(field), FocusFrom::Pointer);
        both.doc.set_value(field, text);
        both.doc
            .input(User::FIRST, Input::Key(KeyEvent::down("Enter", "Enter")));
        both.frames(8);
    };
    let shots = both.inspector.shots;
    enter(&mut both, "width: 120px");
    let hud = &both.pages[0].1;
    assert_eq!(hud.element_rect(node).unwrap().w, 120.0);
    // The frame shown is the changed page's.
    assert!(both.inspector.shots > shots);
    enter(&mut both, "widht: 120px");
    assert!(
        both.text("status").starts_with("Not changed: "),
        "{}",
        both.text("status")
    );
    enter(&mut both, ".warm");
    assert!(!both.text("status").starts_with("Not changed"));
    assert_eq!(both.pages[0].1.selector(node), "div#box.warm");
    both.inspector.undo();
    both.frames(4);
    let hud = &both.pages[0].1;
    assert_eq!(
        (hud.selector(node).as_str(), hud.element_rect(node).unwrap().w),
        ("div#box", 80.0)
    );
}

#[test]
fn what_is_typed_is_read_as_a_change() {
    let class = |name: &str, on| Change::Class {
        name: name.to_owned(),
        on,
    };
    let attr = |name: &str, value: &str| Change::Attr {
        name: name.to_owned(),
        value: Some(value.to_owned()),
    };
    assert_eq!(read_change(" .open "), class("open", true));
    assert_eq!(read_change("-.open"), class("open", false));
    assert_eq!(read_change("title=Hi there"), attr("title", "Hi there"));
    assert_eq!(read_change("alt=\"\""), attr("alt", ""));
    for style in ["opacity: 0.5", "background: url(a.png?b=c)", "--gap: 4px"] {
        assert_eq!(read_change(style), Change::Style(style.to_owned()));
    }
}
