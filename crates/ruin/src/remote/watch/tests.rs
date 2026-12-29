use super::*;
use crate::document::{Button, Damage, Input, Pointer, RenderNote, TRACE_CAPACITY, Viewport};
use crate::remote::{Device, Line, Link, PageFrame, PickBy, Viewer, ViewerEvent, pipe};
use crate::render::{FrameCosts, RenderFallback};

const VIEW: Viewport = Viewport {
    width: 320.0,
    height: 200.0,
    auto_height: false,
};

struct Both {
    device: Device,
    viewer: Viewer,
    page: Document,
    id: u32,
}

impl Both {
    fn new() -> Both {
        let (a, b) = pipe();
        Both::over(a, b)
    }

    fn over(a: impl Link + 'static, b: impl Link + 'static) -> Both {
        let mut both = Both {
            device: Device::new("Test", a),
            viewer: Viewer::new(b, None),
            page: Document::from_html(
                "hud.html",
                r#"<style>.on { color: red } #bar { width: 100px; height: 20px; background: teal }
                #label { pointer-events: none; position: absolute; left: 0; top: 0 }</style>
                <body style="margin: 0"><div id="bar"></div><p>Ammo</p><span id="label">Hi</span></body>"#,
            ),
            id: 0,
        };
        for _ in 0..20 {
            both.frame();
        }
        both.id = both.viewer.pages()[0].id;
        both
    }

    fn frame(&mut self) -> Vec<ViewerEvent> {
        let damage = self.page.update(VIEW);
        self.device.follow(
            "hud",
            &mut self.page,
            PageFrame::new(1.0).with_changed(damage != Damage::None),
        );
        self.page.give_back_damage(damage);
        self.device.poll();
        self.viewer.poll()
    }

    fn frames(&mut self, n: usize) -> Vec<ViewerEvent> {
        (0..n).flat_map(|_| self.frame()).collect()
    }

    fn watch(&mut self, watch: Watch) {
        self.viewer.watch(&Watch { page: self.id, ..watch });
    }
}

fn reports(events: Vec<ViewerEvent>) -> (Vec<FrameReport>, u32) {
    let (mut all, mut lost) = (Vec::new(), 0);
    for e in events {
        if let ViewerEvent::Frames { missed, reports, .. } = e {
            all.extend(reports);
            lost += missed;
        }
    }
    (all, lost)
}

fn lines(events: Vec<ViewerEvent>) -> Option<Vec<Line>> {
    events.into_iter().rev().find_map(|e| match e {
        ViewerEvent::Elements { lines, .. } => Some(lines),
        _ => None,
    })
}

#[test]
fn every_frame_is_told_of_once_and_some_with_costs() {
    let mut both = Both::new();
    // As many as the page keeps, and more.
    both.frames(HISTORY_CAPACITY);
    both.watch(Watch {
        frames: true,
        costs: 10,
        ..Watch::default()
    });
    let (all, missed) = reports(both.frames(40));
    assert_eq!(missed, 0);
    // The frames before it looked are there too: what a hitch just now was.
    let numbers: Vec<u64> = all.iter().map(|r| r.frame).collect();
    assert!(numbers.windows(2).all(|w| w[1] == w[0] + 1), "{numbers:?}");
    assert!(numbers.len() > HISTORY_CAPACITY, "{}", numbers.len());
    let history: Vec<_> = both.page.frame_history().copied().collect();
    let known = history.iter().find(|r| r.frame == all[60].frame);
    assert_eq!(all[60].record.as_ref(), known);
    let counted: Vec<&FrameReport> = all.iter().filter(|r| r.counted()).collect();
    assert!((3..=5).contains(&counted.len()), "{}", counted.len());
    // They're what the list costs drawn afresh, though the glyphs were kept from the count before.
    let list = both.page.current().unwrap().display_list.clone();
    let costs = FrameCosts::of_list(&list, both.page.engine_mut());
    let fresh = FrameReport::of(&both.page, &costs, CostSource::List, ROWS);
    for r in &counted {
        assert_eq!((r.total, &r.elements), (fresh.total, &fresh.elements));
    }
    // Told to stop, it does.
    both.viewer.watch(&Watch::default());
    both.frames(3);
    assert!(both.frames(20).is_empty());
}

#[test]
fn what_the_renderer_did_comes_with_the_frame() {
    let mut both = Both::new();
    both.watch(Watch {
        frames: true,
        ..Watch::default()
    });
    _ = both.frames(10);
    let bar = both.page.element_by_id("bar").unwrap();
    let mut all = Vec::new();
    for i in 0..10u64 {
        let damage = both.page.update(VIEW);
        both.device
            .follow("hud", &mut both.page, PageFrame::new(1.0).with_changed(false));
        both.page.give_back_damage(damage);
        both.device.poll();
        all.extend(reports(both.viewer.poll()).0);
        // A renderer on another thread, a frame behind.
        let frame = both.page.frame_history().last().unwrap().frame;
        let note = RenderNote {
            path: "patch",
            fallback: (i == 4).then(|| RenderFallback::TransformChanged.name()),
            element: Some(bar),
            ..RenderNote::default()
        };
        let note = both.page.note_render_of(frame, note).unwrap();
        both.device.note_render("hud", &both.page, frame, note);
    }
    // The last frame's comes with no other frame made.
    for _ in 0..4 {
        both.device.poll();
        all.extend(reports(both.viewer.poll()).0);
    }
    let last = both.page.frame_history().last().unwrap().frame;
    assert_eq!(all.last().unwrap().frame, last);
    let noted: Vec<&FrameReport> = all.iter().filter(|r| r.record.unwrap().render.is_some()).collect();
    assert_eq!(noted.len(), 10);
    let hitch: Vec<&&FrameReport> = noted.iter().filter(|r| r.rebuilt.is_some()).collect();
    assert_eq!(hitch.len(), 1);
    let why = hitch[0].rebuilt.as_ref().unwrap();
    assert_eq!(why.element.as_ref().unwrap().label, "div#bar");
}

#[test]
fn a_slow_link_is_told_what_it_missed() {
    let mut both = Both::new();
    // 64 bytes a frame, as a slow serial port takes.
    both.device.set_budget(64);
    both.watch(Watch {
        frames: true,
        ..Watch::default()
    });
    let mut all = Vec::new();
    let mut missed = 0;
    for _ in 0..3000 {
        let (r, m) = reports(both.frame());
        all.extend(r);
        missed += m;
        assert!(both.device.waiting() < 64 * 1024, "what waits to be sent grows");
    }
    assert!(missed > 0 && all.len() > 500, "{} came, {missed} didn't", all.len());
    assert!(all.windows(2).all(|w| w[0].frame < w[1].frame));
}

#[test]
fn the_elements_come_when_they_change() {
    let mut both = Both::new();
    both.watch(Watch {
        elements: true,
        ..Watch::default()
    });
    let first = lines(both.frames(5)).unwrap();
    assert_eq!(first, outline::outline(&both.page));
    // Nothing changed, nothing's sent.
    std::thread::sleep(ELEMENTS_EVERY);
    assert!(both.frames(5).is_empty());
    assert!(!both.device.wants_frame());
    // A page that's idle again is asked for another frame when it's time to look.
    let bar = both.page.element_by_id("bar").unwrap();
    both.page.set_class(bar, "on", true);
    let now = lines(both.frames(3)).unwrap();
    assert!(now.iter().any(|l| l.label == "div#bar.on"), "{now:?}");
    // Changed again too soon, it's told of later: a page that's idle again is asked for another frame for it.
    both.page.set_class(bar, "on", false);
    assert!(both.frames(1).is_empty() && !both.device.wants_frame());
    std::thread::sleep(ELEMENTS_EVERY);
    assert!(both.device.wants_frame());
    let now = lines(both.frames(3)).unwrap();
    assert!(now.iter().any(|l| l.label == "div#bar"), "{now:?}");
}

#[test]
fn an_element_is_picked_and_followed() {
    let mut both = Both::new();
    let picked = |both: &mut Both, painted| {
        let ask = both.viewer.pick(both.id, 4.0, 4.0, painted);
        both.frames(4).into_iter().find_map(|e| match e {
            ViewerEvent::Picked { ask: a, node, .. } if a == ask => Some(node),
            _ => None,
        })
    };
    let (bar, label) = (
        both.page.element_by_id("bar").unwrap(),
        both.page.element_by_id("label").unwrap(),
    );
    assert_eq!(picked(&mut both, PickBy::Pointer), Some(Some(bar)));
    assert_eq!(picked(&mut both, PickBy::Paint), Some(Some(label)));
    let told = |events: Vec<ViewerEvent>| {
        events.into_iter().rev().find_map(|e| match e {
            ViewerEvent::Element { node, details, .. } => Some((node, *details)),
            _ => None,
        })
    };
    both.watch(Watch {
        element: Some(bar),
        ..Watch::default()
    });
    let first = told(both.frames(4)).unwrap();
    assert_eq!(first, (bar, outline::details(&both.page, bar)));
    assert_eq!(first.1.rect.map(|r| (r.w, r.h)), Some((100.0, 20.0)));
    // Gone, there's nothing to say of it.
    both.page.remove(bar).unwrap();
    both.frame();
    std::thread::sleep(ELEMENT_EVERY);
    assert_eq!(told(both.frames(4)).unwrap().1.selector, "");
}

#[test]
fn a_page_that_isnt_there_cant_be_watched() {
    let mut both = Both::new();
    let ask = both.viewer.watch(&Watch {
        page: 99,
        frames: true,
        ..Watch::default()
    });
    let said = both.frames(3);
    assert!(
        matches!(&said[..], [ViewerEvent::Failed { ask: a, .. }] if *a == ask),
        "{said:?}"
    );
}

#[test]
fn where_a_style_comes_from_and_what_moves_it_are_said_in_words() {
    let mut both = Both::new();
    both.page.set_stylesheet(
        "more.css",
        "body { color: teal } p { opacity: 1; transition: opacity 5s linear } p.gone { opacity: 0 }",
    );
    let p = both
        .page
        .tree()
        .descendants(both.page.tree().root())
        .find(|&n| both.page.selector(n) == "p")
        .unwrap();
    both.watch(Watch {
        element: Some(p),
        cascade: Some(CascadeAsk {
            property: "color".to_owned(),
            ..CascadeAsk::default()
        }),
        motion: true,
        ..Watch::default()
    });
    let said = |events: Vec<ViewerEvent>| {
        let (mut cascade, mut motion) = (None, None);
        for e in events {
            match e {
                ViewerEvent::Cascade { node, text, links, .. } if node == p => cascade = Some((text, links)),
                ViewerEvent::Motion { node, text, .. } if node == p => motion = Some(text),
                _ => {}
            }
        }
        (cascade, motion)
    };
    let (cascade, motion) = said(both.frames(8));
    let (text, links) = cascade.unwrap();
    assert!(text.contains("more.css:1"), "{text}");
    let body = both.page.body().unwrap();
    assert!(
        links.iter().any(|(n, how)| *n == body && how.contains("declared here")),
        "{links:?}"
    );
    assert!(motion.is_some());
    // A transition it starts is told of with what started it, as it is in the inspector over the page.
    both.page.set_class(p, "gone", true);
    std::thread::sleep(WORDS_EVERY);
    let (_, motion) = said(both.frames(4));
    assert!(motion.as_deref().is_some_and(|m| m.contains("opacity")), "{motion:?}");
    // The element gone, nothing's said of it, or asked for.
    both.page.remove(p).unwrap();
    both.frames(3);
    std::thread::sleep(WORDS_EVERY);
    both.frames(4);
    assert!(!both.device.wants_frame());
}

#[test]
fn what_happens_is_told_of_once_and_what_was_lost_is_counted() {
    let mut both = Both::new();
    let bar = both.page.element_by_id("bar").unwrap();
    let click = |page: &mut Document| {
        let pointer = Pointer::mouse(4.0, 4.0);
        let button = Button::Primary;
        page.input(User::FIRST, Input::PointerDown { pointer, button });
        page.input(User::FIRST, Input::PointerUp { pointer, button });
    };
    let told = |events: Vec<ViewerEvent>| {
        let (mut all, mut lost) = (Vec::new(), 0);
        for e in events {
            if let ViewerEvent::Events { missed, events, .. } = e {
                all.extend(events);
                lost += missed;
            }
        }
        (all, lost)
    };
    let events = Watch {
        events: true,
        ..Watch::default()
    };
    click(&mut both.page);
    both.watch(events.clone());
    assert_eq!(told(both.frames(4)), (Vec::new(), 0), "what was before isn't told of");
    assert!(!both.device.wants_frame());
    click(&mut both.page);
    assert!(
        both.device.wants_frame(),
        "an app that draws nothing makes a frame to tell of it"
    );
    let (all, lost) = told(both.frames(4));
    let presses = all.iter().filter(|e| e.text.contains("Press ")).collect::<Vec<_>>();
    assert_eq!((presses.len(), lost), (1, 0), "{all:?}");
    assert_eq!(presses[0].node, Some(bar));
    assert!(presses[0].text.ends_with("div#bar"), "{presses:?}");
    assert!(told(both.frames(4)).0.is_empty() && !both.device.wants_frame());
    // More in a frame than a history holds.
    let each = all.len();
    for _ in 0..TRACE_CAPACITY {
        click(&mut both.page);
    }
    let (all, lost) = told(both.frames(4));
    assert_eq!(all.len(), TRACE_CAPACITY);
    assert_eq!(lost as usize, (each - 1) * TRACE_CAPACITY);
    // Not watched, nothing's told of.
    both.watch(Watch::default());
    both.frames(2);
    click(&mut both.page);
    assert!(!both.device.wants_frame());
    assert_eq!(told(both.frames(4)), (Vec::new(), 0));
}
