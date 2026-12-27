//! The app on a PC, at the size of a watch: what it shows, and that it changes nothing between minutes. Each picture
//! goes in `target/tmp`, as the round screen would show it.

use jiff::Timestamp;
use jiff::tz::TimeZone;
use ruin::document::{Button, Input, MediaScreen, Pointer, UpdateRate, User};
use ruin::{Damage, Document, Viewport};
use ruin_wear::PAGE;
use ruin_wear::clock::{Choice, Clock, next_minute};

/// A large round watch: 454 pixels across, two to a CSS pixel.
const SIZE: f32 = 227.0;
const SCALE: f32 = 2.0;

struct Watch {
    doc: Document,
    clock: Clock,
    now: Timestamp,
    time: f64,
}

impl Watch {
    /// In New York on 24 December 2026, at 14:52.
    fn new(choice: &str) -> Watch {
        let mut doc = Document::from_html("page.html", PAGE);
        doc.set_media_screen(MediaScreen {
            round: true,
            ..MediaScreen::default()
        });
        let here = TimeZone::get("America/New_York").unwrap();
        let clock = Clock::new(&mut doc, here, Choice::read(choice));
        let mut watch = Watch {
            doc,
            clock,
            now: "2026-12-24T19:52:10Z".parse().unwrap(),
            time: 0.0,
        };
        watch.frame();
        watch.frame();
        watch
    }

    /// What the window does each time it wakes. Returns whether anything is drawn again.
    fn frame(&mut self) -> bool {
        self.time += 1.0;
        self.doc.set_time(self.time);
        self.clock.update(&mut self.doc, self.now);
        let damage = self.doc.update(Viewport {
            width: SIZE,
            height: SIZE,
            auto_height: false,
        });
        !matches!(damage, Damage::None)
    }

    fn dim(&mut self, dimmed: bool) {
        let update = if dimmed { UpdateRate::Slow } else { UpdateRate::Fast };
        let screen = self.doc.media_screen();
        self.doc.set_media_screen(MediaScreen { update, ..screen });
        // The window tells the page, then the app's frame runs.
        self.frame();
    }

    fn text(&self, id: &str) -> String {
        let tree = self.doc.tree();
        let node = self.doc.element_by_id(id).unwrap();
        tree.children(node).filter_map(|n| tree.node(n).text()).collect()
    }

    fn city(&self, id: &str) -> [String; 2] {
        let tree = self.doc.tree();
        let button = self.doc.element_by_id(id).unwrap();
        let line = |i| {
            let part = tree.children(button).nth(i).unwrap();
            tree.children(part).filter_map(|n| tree.node(n).text()).collect()
        };
        [line(1), line(2)]
    }

    fn scroll_to(&mut self, id: &str) {
        let list = self.doc.element_by_id("list").unwrap();
        let city = self.doc.element_by_id(id).unwrap();
        let at = self.doc.element_rect(city).unwrap();
        self.doc.scroll_by(list, (0.0, at.y + at.h / 2.0 - SIZE / 2.0));
        self.frame();
    }

    fn tap(&mut self, id: &str) {
        let node = self.doc.element_by_id(id).unwrap();
        let at = self.doc.element_rect(node).unwrap();
        let pointer = Pointer::touch(1, at.x + at.w / 2.0, at.y + at.h / 2.0).at_time(self.time);
        let button = Button::Primary;
        self.doc.input(User::FIRST, Input::PointerDown { pointer, button });
        self.doc.input(User::FIRST, Input::PointerUp { pointer, button });
        self.frame();
        self.frame();
    }

    /// Draws the screen in `target/tmp`, and returns how much of it is lit: 0 is black, 1 white.
    fn draw(&mut self, name: &str) -> f32 {
        let list = self.doc.current().unwrap().display_list.scaled(SCALE);
        let mut image = ruin::paint::cpu::render(&list, self.doc.engine_mut());
        assert_eq!((image.width, image.height), (454, 454));
        let mut lit = 0.0;
        for (i, p) in image.pixels.chunks_exact_mut(4).enumerate() {
            let (x, y) = ((i % 454) as f32 - 226.5, (i / 454) as f32 - 226.5);
            if x.hypot(y) > 227.0 {
                p.fill(0);
            }
            lit += (f32::from(p[0]) + f32::from(p[1]) + f32::from(p[2])) / 765.0;
        }
        let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        let mut png = png::Encoder::new(std::fs::File::create(path).unwrap(), 454, 454);
        png.set_color(png::ColorType::Rgba);
        png.write_header().unwrap().write_image_data(&image.pixels).unwrap();
        lit / (std::f32::consts::PI * 227.0 * 227.0)
    }
}

fn problems(doc: &Document) -> Vec<String> {
    doc.diagnostics().iter().map(|d| format!("{d:?}")).collect()
}

#[test]
fn the_page_uses_only_what_ruin_has() {
    let watch = Watch::new("");
    assert_eq!(problems(&watch.doc), Vec::<String>::new());
}

#[test]
fn it_tells_the_time_here_and_in_ten_cities() {
    let mut watch = Watch::new("");
    assert_eq!(
        (watch.text("day"), watch.text("time")),
        ("Thu 24 Dec".into(), "2:52".into())
    );
    assert_eq!(watch.city("new-york"), ["Today, same time", "2:52"]);
    assert_eq!(watch.city("honolulu"), ["Today, −5h", "9:52"]);
    assert_eq!(watch.city("london"), ["Today, +5h", "7:52"]);
    assert_eq!(watch.city("mumbai"), ["Tomorrow, +10½h", "1:22"]);
    assert_eq!(watch.city("sydney"), ["Tomorrow, +16h", "6:52"]);
    watch.draw("face.png");
    watch.scroll_to("london");
    watch.draw("cities.png");
    watch.scroll_to("sydney");
    watch.draw("end.png");
}

#[test]
fn a_tap_pins_a_city_or_changes_the_hours_and_both_are_kept() {
    let mut watch = Watch::new("");
    watch.scroll_to("tokyo");
    watch.tap("tokyo");
    assert_eq!(watch.text("pinned"), "Tokyo 4:52");
    watch.draw("pinned.png");
    let list = watch.doc.element_by_id("list").unwrap();
    watch.doc.scroll_to(list, (0.0, 0.0));
    watch.frame();
    watch.tap("face");
    assert_eq!(watch.text("time"), "14:52");
    assert_eq!(watch.text("pinned"), "Tokyo 04:52");
    watch.draw("face-pinned.png");
    let kept = watch.clock.choice().line();
    assert_eq!(kept, "24 tokyo");
    assert_eq!(Watch::new(&kept).text("pinned"), "Tokyo 04:52");
    // Another tap lets go of it.
    watch.scroll_to("tokyo");
    watch.tap("tokyo");
    assert_eq!(watch.text("pinned"), "");
    assert_eq!(
        Choice::read("24 atlantis"),
        Choice {
            hours_24: true,
            pinned: None
        }
    );
}

#[test]
fn nothing_is_drawn_again_until_the_minute_turns() {
    let mut watch = Watch::new("24 paris");
    for _ in 0..49 {
        assert!(!watch.frame());
        watch.now += std::time::Duration::from_secs(1);
    }
    assert_eq!(next_minute(watch.now).as_millis(), 1020);
    watch.now += next_minute(watch.now);
    assert!(watch.frame());
    assert_eq!(watch.text("time"), "14:53");
    assert!(!watch.frame());
}

#[test]
fn a_dimmed_screen_is_nearly_black_and_nothing_moves() {
    let mut watch = Watch::new("24 tokyo");
    let lit = watch.draw("face-lit.png");
    let place = |watch: &Watch| {
        watch
            .doc
            .element_rect(watch.doc.element_by_id("time").unwrap())
            .unwrap()
    };
    let was = place(&watch);
    watch.dim(true);
    let dimmed = watch.draw("face-dimmed.png");
    assert!(dimmed < lit && dimmed < 0.05, "{dimmed} of {lit}");
    let now = place(&watch);
    assert_eq!((was.y, was.h), (now.y, now.h));
    assert!(!watch.doc.is_animating());
    watch.scroll_to("london");
    assert!(watch.draw("cities-dimmed.png") < 0.08);
    watch.dim(false);
    watch.scroll_to("sao-paulo");
    assert!(watch.draw("cities-lit.png") > 0.08);
}
