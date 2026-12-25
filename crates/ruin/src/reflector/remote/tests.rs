use super::*;
use crate::document::{Input, Pointer, User, Viewport};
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
                self.device.follow(name, page, PageFrame::new(true, 1.0));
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
