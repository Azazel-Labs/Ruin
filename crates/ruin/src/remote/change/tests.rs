use super::*;
use crate::document::{Damage, Viewport};
use crate::remote::{Abilities, Device, PageFrame, Viewer, ViewerEvent, Watch, pipe};

const VIEW: Viewport = Viewport {
    width: 200.0,
    height: 100.0,
    auto_height: false,
};

struct Both {
    device: Device,
    viewer: Viewer,
    page: Document,
    /// Whether the app updates its page when nothing changed.
    idle: bool,
}

impl Both {
    fn new(read_only: bool) -> Both {
        let (a, b) = pipe();
        let mut device = Device::new("Test", a);
        device.set_read_only(read_only);
        let page = Document::from_html(
            "hud.html",
            r#"<style>.off { width: 10px }</style><body style="margin: 0"><div id="bar" class="big"
            style="width: 100px; height: 20px;"></div></body>"#,
        );
        let mut both = Both {
            device,
            viewer: Viewer::new(b, None),
            page,
            idle: false,
        };
        both.frames(4);
        both.idle = true;
        both
    }

    fn frames(&mut self, n: usize) -> Vec<ViewerEvent> {
        let mut events = Vec::new();
        for _ in 0..n {
            if !self.idle || self.device.wants_frame() {
                let damage = self.page.update(VIEW);
                let frame = PageFrame::new(1.0).with_changed(damage != Damage::None);
                self.device.follow("hud", &mut self.page, frame);
                self.page.give_back_damage(damage);
            }
            self.device.poll();
            events.extend(self.viewer.poll());
        }
        events
    }

    fn bar(&self) -> NodeId {
        self.page.element_by_id("bar").unwrap()
    }

    fn change(&mut self, change: Change) -> Result<(), String> {
        let ask = self.viewer.change(1, self.bar(), &change);
        self.answer(ask)
    }

    fn answer(&mut self, ask: u32) -> Result<(), String> {
        for e in self.frames(6) {
            match e {
                ViewerEvent::Changed { ask: a, .. } if a == ask => return Ok(()),
                ViewerEvent::Failed { ask: a, why } if a == ask => return Err(why),
                _ => {}
            }
        }
        panic!("no answer");
    }

    /// The bar's size, and its `class` and `style`.
    fn now(&self) -> (f32, f32, Option<String>, Option<String>) {
        let r = self.page.element_rect(self.bar()).unwrap();
        let get = |name| attr(&self.page, self.bar(), name);
        (r.w, r.h, get("class"), get("style"))
    }
}

fn style(text: &str) -> Change {
    Change::Style(text.to_owned())
}

#[test]
fn what_is_tried_shows_and_is_put_back() {
    let mut both = Both::new(false);
    let before = both.now();
    both.change(style("height: 50px; opacity: 0.5")).unwrap();
    assert_eq!((both.now().0, both.now().1), (100.0, 50.0));
    both.change(style("height: 60px")).unwrap();
    assert_eq!(both.now().1, 60.0);
    let class = |name: &str, on| Change::Class {
        name: name.to_owned(),
        on,
    };
    both.change(class("off", true)).unwrap();
    assert_eq!(both.now().2.as_deref(), Some("big off"));
    both.change(class("big", false)).unwrap();
    assert_eq!(both.now().2.as_deref(), Some("off"));
    both.change(Change::Attr {
        name: "Title".to_owned(),
        value: Some("A bar".to_owned()),
    })
    .unwrap();
    assert_eq!(attr(&both.page, both.bar(), "title").as_deref(), Some("A bar"));
    let ask = both.viewer.undo(1);
    both.answer(ask).unwrap();
    assert_eq!(both.now(), before);
    assert_eq!(attr(&both.page, both.bar(), "title"), None);
    // The app's own change since is left alone.
    both.change(style("height: 50px")).unwrap();
    let bar = both.bar();
    both.page.set_attr(bar, "style", Some("width: 30px; height: 30px"));
    let ask = both.viewer.undo(1);
    both.answer(ask).unwrap();
    assert_eq!((both.now().0, both.now().1), (30.0, 30.0));
}

#[test]
fn what_makes_no_sense_is_turned_down_and_says_why() {
    let mut both = Both::new(false);
    let before = both.now();
    let wrong = [
        style("heigth: 50px"),
        style("height: tall"),
        style("  "),
        Change::Class {
            name: "two words".to_owned(),
            on: true,
        },
        Change::Attr {
            name: "a b".to_owned(),
            value: None,
        },
    ];
    for change in wrong {
        assert!(!both.change(change).unwrap_err().is_empty());
    }
    assert_eq!(both.now(), before);
    let gone = both.bar();
    both.page.remove(gone).unwrap();
    let ask = both.viewer.change(1, gone, &style("height: 1px"));
    assert_eq!(both.answer(ask), Err("the element is gone".to_owned()));
}

#[test]
fn an_app_can_keep_its_pages_as_they_are() {
    let mut both = Both::new(true);
    assert!(!both.viewer.device().unwrap().can.has(Abilities::CHANGE));
    let before = both.now();
    assert!(both.change(style("height: 50px")).is_err());
    assert_eq!(both.now(), before);
}

#[test]
fn an_element_is_outlined_while_the_viewer_looks() {
    let mut both = Both::new(false);
    let pixel = |both: &mut Both| {
        let frame = both.page.frame(VIEW);
        let image = both.page.render(&frame, 1.0);
        let i = (20 * image.width as usize + 50) * 4;
        [image.pixels[i], image.pixels[i + 1], image.pixels[i + 2]]
    };
    let plain = pixel(&mut both);
    let bar = both.bar();
    let watch = Watch {
        page: 1,
        element: Some(bar),
        mark: true,
        ..Watch::default()
    };
    both.viewer.watch(&watch);
    let events = both.frames(6);
    assert_ne!(pixel(&mut both), plain);
    // The viewer isn't told of the mark as if the page had it.
    for e in events {
        if let ViewerEvent::Element { details, .. } = e {
            assert!(details.attrs.iter().all(|(n, _)| n != MARK), "{:?}", details.attrs);
        }
    }
    assert_eq!(both.page.element_rect(bar).unwrap().h, 20.0);
    // It goes when the viewer does, though the app is idle.
    let (_, b) = pipe();
    both.viewer = Viewer::new(b, None);
    both.frames(6);
    assert_eq!(pixel(&mut both), plain);
    assert!(!both.device.wants_frame());
}
