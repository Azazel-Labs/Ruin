use super::*;
use crate::document::{Button, Input, Pointer, User, Viewport};
use crate::paint::Cmd;
use crate::reflector::{InspectorPanel, PageFrame};

/// A page with one costly gradient, whose button opens a list that has to be laid out.
const PAGE: &str = r#"<style>body { margin: 0 } #glow { height: 300px; background: radial-gradient(red, blue) }
    #list { display: none } #list.open { display: block } button { position: absolute; top: 0; left: 0; width: 80px; height: 30px }
    </style><div id="glow"></div><button id="open">Open bag</button><div id="list">ITEMS</div>"#;

fn viewport() -> Viewport {
    Viewport {
        width: 400.0,
        height: 400.0,
        auto_height: false,
    }
}

struct Host {
    page: Document,
    overlay: Document,
    panel: InspectorPanel,
}

impl Host {
    fn new() -> Host {
        let items: String = (0..80).map(|i| format!("<p>Item {i}</p>")).collect();
        let html = PAGE.replace("ITEMS", &items);
        let mut page = Document::from_html("page.html", &html);
        let (overlay, panel) = InspectorPanel::create(&mut page);
        let mut host = Host { page, overlay, panel };
        host.frame();
        host
    }

    fn frame(&mut self) {
        let damage = self.page.update(viewport());
        let changed = damage != crate::document::Damage::None;
        self.page.give_back_damage(damage);
        self.panel.follow(
            &mut self.overlay,
            &mut self.page,
            PageFrame::new(1.0).with_changed(changed),
        );
        let damage = self.overlay.update(viewport());
        self.overlay.give_back_damage(damage);
    }

    fn fix(&mut self) -> &mut Fix {
        &mut self.panel.reflector.frame.fix
    }

    fn ask(&mut self, ask: Ask) {
        self.fix().ask.set(Some(ask));
        self.frame();
    }

    /// Clicks the button, and lets the app open the list for it.
    fn click(&mut self) {
        let (pointer, button) = (Pointer::mouse(20.0, 10.0), Button::Primary);
        self.page.input(User::FIRST, Input::PointerMove(pointer));
        self.page.input(User::FIRST, Input::PointerDown { pointer, button });
        self.page.input(User::FIRST, Input::PointerUp { pointer, button });
        let list = self.page.element_by_id("list").unwrap();
        self.page.set_attr(list, "class", Some("open"));
        self.frame();
    }

    /// Records some quiet frames with a click among them.
    fn record(&mut self) {
        self.panel.record_to_fix();
        self.frame();
        assert!(self.panel.recorder().is_recording());
        assert!(!self.panel.picking(), "the clicks go to the page");
        for i in 0..8 {
            let glow = self.page.element_by_id("glow").unwrap();
            self.page.set_attr(glow, "title", Some(&format!("{i}")));
            if i == 4 {
                self.click();
            } else {
                self.frame();
            }
        }
        self.panel.stop_recording_to_fix();
        self.frame();
        assert!(!self.panel.recorder().is_recording());
    }
}

#[test]
fn a_recording_ends_at_its_slowest_frame_with_what_to_change() {
    let mut host = Host::new();
    host.record();
    let frames = host.panel.recorder().frames();
    let clicked = frames
        .iter()
        .find(|r| r.record.as_ref().is_some_and(|r| r.relaid >= 80))
        .expect("the click laid the list out")
        .frame;
    let count = frames.len();
    // Which one took longest is the machine's business, but it's shown, and drawn.
    let fix = host.fix();
    assert_eq!(fix.bars.peek().len(), count);
    assert!(fix.slow.peek().is_some());
    assert_eq!(fix.reel.pinned.peek(), fix.slow.peek());
    assert!(fix.drawn.peek());
    assert_eq!(fix.moments.at(clicked).unwrap().words, "your click on Open bag");
    assert!(
        fix.moments.at(clicked - 1).is_none(),
        "the frame before had nothing to do with it"
    );
    assert!(fix.flags.peek().iter().any(|f| f.words == "Click on Open bag"));
    // Gone to, the click says what it did.
    fix.reel.pinned.set(Some(clicked));
    host.frame();
    let fix = host.fix();
    assert!(
        fix.did.peek().starts_with("Your click on Open bag (frame "),
        "{}",
        fix.did.peek()
    );
    let cards = fix.cards.peek();
    // What leads is the machine's times to say.
    let titles = [
        "Stop laying out 81 boxes for this",
        "Stop working out the styles of 81 elements for this",
    ];
    assert!(titles.contains(&&*cards[0].card.title), "{:?}", cards[0].card.title);
    let why = &cards[0].card.why;
    assert!(
        why.starts_with("It began when attribute [class] changed on div#list.open"),
        "{why}"
    );
}

#[test]
fn a_saved_recording_opens_beside_another_page() {
    let mut host = Host::new();
    host.panel.set_saves_to_host(true);
    host.record();
    host.fix().reel.ask.set(Some(Recorder::Save));
    host.frame();
    let saved = host.panel.take_save().expect("the button saves it").bytes;
    let recording = crate::render::Recording::load(&saved).unwrap();
    let n = recording.frames().len();
    assert!((0..n).all(|i| recording.has_drawing(i)));
    // Only the slowest frame, which recording ends at, had its costs counted.
    let uncounted: Vec<usize> = (0..n).filter(|&i| !recording.frames()[i].counted()).collect();
    assert_eq!(uncounted.len(), n - 1);
    // Its elements say what styles them, as they do in the page it was recorded in.
    let glow = |c: &crate::render::capture::FrameCapture| {
        let glow = c.page.elements.iter().find(|e| e.label == "div#glow").unwrap();
        glow.declarations.iter().any(|d| d.text.contains("radial-gradient"))
    };
    assert!(glow(&recording.capture(0, 1.0).unwrap()));

    // Another program, showing another page.
    let mut page = Document::from_html("other.html", "<p id=\"a\">Another</p><p>page</p>");
    let (overlay, panel) = InspectorPanel::create(&mut page);
    let mut other = Host { page, overlay, panel };
    other.frame();
    other.panel.show_recording(recording);
    other.panel.show_section("Draw");
    let first = other.panel.recorder().frames()[0].frame;
    other.fix().reel.pinned.set(Some(first));
    other.frame();
    other.frame();
    let fix = other.fix();
    assert!(fix.drawn.peek(), "{}", fix.did.peek());
    assert_eq!(fix.bars.peek().len(), n);
    let cards = fix.cards.peek();
    let i = cards
        .iter()
        .position(|r| r.card.why.contains("radial-gradient") || r.card.css.contains("radial-gradient"));
    let i = i.expect("the gradient has a card");
    // It's shown on the picture, and has nothing to do with the page there.
    assert!(cards.iter().all(|r| r.card.change.is_none()));
    let before = other.panel.selected();
    other.ask(Ask::Show(i));
    assert!(!other.fix().marks.peek().is_empty());
    assert_eq!(other.panel.selected(), before);

    // A frame's costs are counted from the file when it's gone to, and no other's.
    let &[.., before, last] = &uncounted[..] else {
        panic!("{uncounted:?}")
    };
    other.panel.show_section("Cost");
    other.panel.reflector.show_recorded(Some(last));
    other.frame();
    let frames = other.panel.recorder().frames();
    assert!(frames[last].counted() && !frames[before].counted());
    let glow = frames[last].elements.iter().find(|e| {
        let element = e.element.as_ref();
        element.is_some_and(|e| e.label == "div#glow")
    });
    assert!(
        glow.is_some_and(|g| g.cost.cost > 0.0 && g.rect.is_some()),
        "{:?}",
        frames[last]
    );
    assert_eq!(other.panel.cost_report(), Some(&frames[last]));
}

#[test]
fn a_change_is_tried_on_the_page_weighed_and_undone() {
    let mut host = Host::new();
    host.record();
    let gradient = |fix: &Fix| {
        let cards = fix.cards.peek();
        let change = |r: &&Row| r.card.change.as_ref().is_some_and(|c| c.property == "background-image");
        cards
            .iter()
            .find(change)
            .map(|r| r.index)
            .expect("the gradient has a card")
    };
    let i = gradient(host.fix());
    let glow = host.page.element_by_id("glow").unwrap();
    host.ask(Ask::Show(i));
    assert!(!host.fix().marks.peek().is_empty());
    assert_eq!(host.panel.selected(), Some(glow));
    host.ask(Ask::Try(i));
    assert_eq!(host.page.attr(glow, "style"), Some("background-image: none"));
    assert_eq!(host.fix().tried.peek(), [i]);
    host.frame();
    let left = host.fix().trials.left.expect("weighed after the page's update");
    assert!(left < 0.7, "{left}");
    assert!(host.fix().result.peek().starts_with("Painting the page now costs "));
    host.ask(Ask::Try(i));
    assert_eq!(host.page.attr(glow, "style"), None);
    assert!(host.fix().tried.peek().is_empty());
    assert!(host.fix().result.peek().is_empty());
}

#[test]
fn undoing_a_change_leaves_the_others_and_what_the_page_did_since() {
    let mut page = Document::from_html("page.html", r#"<div id="a" style="left: 4px"></div>"#);
    page.update(viewport());
    let a = page.element_by_id("a").unwrap();
    let change = |property, value| cards::Change {
        node: a.to_bits(),
        property,
        value,
    };
    let (shadow, filter) = (change("box-shadow", "none"), change("filter", "none"));
    let mut trials = Trials::default();
    trials.make(&mut page, 1.0, &shadow).unwrap();
    trials.make(&mut page, 1.0, &filter).unwrap();
    trials.undo(&mut page, &shadow);
    assert_eq!(page.attr(a, "style"), Some("left: 4px; filter: none"));
    trials.undo(&mut page, &filter);
    assert_eq!(page.attr(a, "style"), Some("left: 4px"));
    // The page moved it meanwhile.
    trials.make(&mut page, 1.0, &filter).unwrap();
    page.set_style(a, "left", Some("9px")).unwrap();
    trials.undo(&mut page, &filter);
    assert_eq!(page.attr(a, "style"), Some("left: 9px"));
}

#[test]
fn the_slow_moment_is_told_against_the_usual_frame() {
    let click = Some("your click on Pause");
    assert_eq!(
        headline(48.0, 1.2, click, 7),
        "The slowest moment was your click on Pause: 40 times the usual frame. It took 48 ms."
    );
    assert_eq!(
        headline(48.0, 0.02, click, 7),
        "The slowest moment was your click on Pause: 48 ms, where most frames take under 0.1 ms."
    );
    assert_eq!(
        headline(0.8, 0.5, None, 7),
        "No frame was slow enough to see. The slowest was frame 7: 0.8 ms of the 16.7 ms a 60 Hz screen waits."
    );
    assert_eq!(headline(9.0, 0.0, None, 7), "The slowest moment was frame 7: 9.0 ms.");
    let unknown = headline(0.0, 0.0, None, 7);
    assert!(unknown.starts_with("No times are known here"), "{unknown}");
}

/// An icon is told by its button's words, and what has no words near it by an id or a class.
#[test]
fn a_place_without_a_name_is_told_by_what_is_around_it() {
    let html = "<div id=map><p><i></i></p></div><main><button><span><i id=icon></i></span>Buy</button></main>\
        <p>Words enough that nobody would call the whole page by them</p>";
    let page = Document::from_html("page.html", html);
    let at = |id| moments::place(&page, page.element_by_id(id));
    assert_eq!(at("icon").as_deref(), Some("Buy"));
    assert_eq!(at("map").as_deref(), Some("div#map"));
    let map = page.element_by_id("map").unwrap();
    let bare = page.tree().descendants(map).last();
    assert_eq!(moments::place(&page, bare).as_deref(), Some("div#map"));
}

/// A name over the strip stands at its frame's bar, whichever end of the strip that's at.
#[test]
fn a_moments_name_is_over_its_bar() {
    let mut host = Host::new();
    host.record();
    let bars = host.fix().bars.peek();
    let n = bars.len();
    for i in [0, n / 2, n - 1] {
        let end = i == n - 1;
        let flag = Flag {
            frame: bars[i].frame,
            at: if end { 0.0 } else { 100.0 * i as f64 / n as f64 },
            end,
            words: "Press on something with a long name".to_owned(),
        };
        host.fix().flags.set(vec![flag]);
        host.frame();
        // Too long for its room, it ends in an ellipsis, a run of one letter.
        let list = &host.overlay.current().unwrap().display_list;
        let cut =
            |c: &Cmd| matches!(c, Cmd::Glyphs { glyphs, size, .. } if *size == 10.0 && list.run(*glyphs).len() == 1);
        assert_eq!(list.cmds.iter().filter(|c| cut(c)).count(), 1);
        let find = |class: &str, nth: usize| {
            let tree = host.overlay.tree();
            let has = |n: &NodeId| {
                let classes = host.overlay.attr(*n, "class").unwrap_or_default();
                classes.split(' ').any(|c| c == class)
            };
            let node = tree.descendants(tree.root()).filter(has).nth(nth);
            host.overlay
                .element_rect(node.expect("it's there"))
                .expect("it's shown")
        };
        let (flag, bar) = (find("rf-flag", 0), find("rf-reel-bar", i));
        let edge = |r: &Rect| if end { r.x + r.w } else { r.x };
        assert!((edge(&flag) - edge(&bar)).abs() < 1.0, "bar {i}: {flag:?}, {bar:?}");
    }
}

/// A frame with nothing to fix says so, and what takes the most of it.
#[test]
fn a_frame_where_nothing_stands_out_says_what_costs_most() {
    let boxes: String = (0..12)
        .map(|i| format!("<div id=b{i} style='height: 20px; background: linear-gradient(red, blue)'></div>"))
        .collect();
    let mut page = Document::from_html("page.html", &format!("<style>body {{ margin: 0 }}</style>{boxes}"));
    page.update(viewport());
    page.update(viewport());
    let o = Opened::new(crate::render::capture::FrameCapture::current(&mut page, 1.0).unwrap());
    let cards = cards::of(&o);
    let [card] = &cards[..] else { panic!("{cards:?}") };
    assert!(card.why.starts_with("Nothing stands out in this frame"), "{}", card.why);
    assert!(card.title.starts_with("The gradient of div#b"), "{}", card.title);
}
