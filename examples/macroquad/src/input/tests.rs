//! macroquad's input into a page, without macroquad running: no window, no focus, no real mouse.

use macroquad::math::{Rect, vec2};
use macroquad::miniquad::EventHandler;
use ruin::{EventCursor, EventKind, Viewport};

use super::feed::Collect;
use super::*;

/// A button and a field, each 100 by 40, one under the other.
const PAGE: &str = "<style>body { margin: 0 } button, input { display: block; box-sizing: border-box; margin: 0; \
     width: 100px; height: 40px; cursor: pointer }</style><button id='go'>Go</button><input id='name'>";

const NONE: KeyMods = KeyMods {
    shift: false,
    ctrl: false,
    alt: false,
    logo: false,
};

/// A page on an 800 by 600 screen, with what macroquad would have in its queue.
struct Game {
    doc: Document,
    place: Place,
    takes: PageInput,
    router: Router,
    inspector: Inspector,
    cursor: EventCursor,
    queue: Vec<Event>,
    /// The mouse buttons macroquad has down.
    held: Vec<MouseButton>,
    clicks: usize,
    /// Which of the game's pages it is.
    id: u64,
}

impl Game {
    fn new(dpi: f32, zoom: f32, area: Option<Rect>) -> Game {
        let place = Place::new(area, (800.0 * dpi, 600.0 * dpi), dpi, zoom).expect("a place");
        let mut doc = Document::from_html("page", PAGE);
        doc.set_event_log(true);
        doc.set_media_input(media(false));
        let mut game = Game {
            doc,
            place,
            takes: PageInput::ALL,
            router: Router::new(),
            inspector: Inspector::default(),
            cursor: EventCursor::default(),
            queue: Vec::new(),
            held: Vec::new(),
            clicks: 0,
            id: 0,
        };
        game.lay_out();
        game
    }

    fn lay_out(&mut self) {
        self.doc.update(Viewport {
            width: self.place.size.0 as f32 / self.place.scale,
            height: self.place.size.1 as f32 / self.place.scale,
            auto_height: false,
        });
    }

    /// What macroquad would call.
    fn mq(&mut self) -> Collect<'_> {
        Collect(&mut self.queue)
    }

    fn down(&mut self, x: f32, y: f32) {
        self.held.push(MouseButton::Left);
        self.mq().mouse_button_down_event(MouseButton::Left, x, y);
    }

    fn up(&mut self, x: f32, y: f32) {
        self.held.clear();
        self.mq().mouse_button_up_event(MouseButton::Left, x, y);
    }

    /// A touch, with the mouse event macroquad sends before it.
    fn touch(&mut self, phase: TouchPhase, x: f32, y: f32) {
        let mut mq = self.mq();
        match phase {
            TouchPhase::Started => mq.mouse_button_down_event(MouseButton::Left, x, y),
            TouchPhase::Moved => mq.mouse_motion_event(x, y),
            TouchPhase::Ended => mq.mouse_button_up_event(MouseButton::Left, x, y),
            TouchPhase::Cancelled => {}
        }
        mq.touch_event(phase, 7, x, y);
    }

    fn frame(&mut self) {
        let held = std::mem::take(&mut self.held);
        let takes = (self.takes, self.inspector.begin());
        let page = (&mut self.doc, self.place, &mut self.inspector);
        let mut left = Left::begin(self.id, page.0, self.queue.len());
        let events = (self.queue.as_slice(), &mut left);
        self.router.route(page, takes, 0.0, events, |b| held.contains(&b));
        left.end(self.id, &self.doc, true, &self.queue);
        self.inspector.end();
        self.held = held;
        self.queue.clear();
        let go = self.doc.element_by_id("go").expect("the button");
        let clicked = |e: &&ruin::Event| e.node == go && e.kind == EventKind::Activated;
        self.clicks += self.cursor.read(&self.doc).iter().filter(clicked).count();
        self.lay_out();
    }

    fn has_keyboard(&self) -> bool {
        self.router.has_keys() || typing(&self.doc)
    }

    fn value(&self) -> &str {
        let name = self.doc.element_by_id("name").expect("the field");
        self.doc.value(name).unwrap_or_default()
    }
}

#[test]
fn a_click_on_the_page_is_the_pages() {
    let mut g = Game::new(1.0, 1.0, None);
    g.down(50.0, 20.0);
    g.up(50.0, 20.0);
    g.frame();
    assert_eq!(g.clicks, 1);
    assert!(g.router.has_pointer());

    g.mq().mouse_motion_event(400.0, 300.0);
    g.frame();
    assert!(!g.router.has_pointer(), "nothing of the page is there");
    g.down(400.0, 300.0);
    g.frame();
    assert!(!g.router.has_pointer(), "a press there is the game's");
}

#[test]
fn positions_are_the_pages_at_any_scale_zoom_and_place() {
    // The button is 200 by 80 logical pixels at zoom 2, and those are 1.5 physical ones each.
    let mut g = Game::new(1.5, 2.0, None);
    for (x, clicks) in [(290.0, 1), (310.0, 1)] {
        g.down(x, 110.0);
        g.up(x, 110.0);
        g.frame();
        assert_eq!(g.clicks, clicks, "at {x}");
    }
    let mut g = Game::new(2.0, 1.0, Some(Rect::new(300.0, 100.0, 200.0, 200.0)));
    for (x, y, clicks) in [(620.0, 210.0, 1), (590.0, 210.0, 1), (100.0, 20.0, 1)] {
        g.down(x, y);
        g.up(x, y);
        g.frame();
        assert_eq!(g.clicks, clicks, "at {x}, {y}");
    }
}

#[test]
fn a_drag_from_the_game_stays_the_games() {
    let mut g = Game::new(1.0, 1.0, None);
    g.down(400.0, 300.0);
    g.mq().mouse_motion_event(50.0, 20.0);
    g.frame();
    assert!(!g.router.has_pointer());
    g.up(50.0, 20.0);
    g.frame();
    assert_eq!(g.clicks, 0);
    assert!(!g.router.has_pointer(), "letting go ends the game's drag");
    g.frame();
    assert!(g.router.has_pointer(), "now the mouse is only on the button");
}

#[test]
fn a_press_the_window_loses_clicks_nothing() {
    let mut g = Game::new(1.0, 1.0, None);
    g.down(50.0, 20.0);
    g.frame();
    // The mouse left the window: macroquad lets go of its buttons, and tells nobody.
    g.held.clear();
    g.frame();
    assert!(!g.router.has_pointer());
    // Coming back, it says a button came up.
    g.mq().mouse_button_up_event(MouseButton::Left, 50.0, 20.0);
    g.frame();
    assert_eq!(g.clicks, 0);
}

#[test]
fn a_touch_is_one_press_and_not_a_mouse_too() {
    let mut g = Game::new(1.0, 1.0, None);
    g.touch(TouchPhase::Started, 50.0, 20.0);
    assert_eq!(g.queue, [Event::Touch(TouchPhase::Started, 7, vec2(50.0, 20.0))]);
    g.frame();
    assert!(g.router.has_pointer());
    g.touch(TouchPhase::Ended, 50.0, 20.0);
    g.frame();
    assert!(g.router.has_pointer(), "the frame it's let go too");
    assert_eq!(g.clicks, 1);
    g.frame();
    assert!(!g.router.has_pointer(), "a finger that's gone is on nothing");

    g.touch(TouchPhase::Started, 400.0, 300.0);
    g.touch(TouchPhase::Moved, 50.0, 20.0);
    g.frame();
    assert!(!g.router.has_pointer(), "that one began in the game");
}

#[test]
fn a_cancelled_touch_clicks_nothing() {
    let mut g = Game::new(1.0, 1.0, None);
    g.touch(TouchPhase::Started, 50.0, 20.0);
    g.touch(TouchPhase::Cancelled, 50.0, 20.0);
    g.frame();
    assert_eq!(g.clicks, 0);
}

#[test]
fn typing_goes_to_the_field_and_not_to_the_game() {
    let mut g = Game::new(1.0, 1.0, None);
    g.takes = PageInput::POINTER;
    let w = |g: &mut Game| {
        g.mq().key_down_event(KeyCode::W, NONE, false);
        g.mq().char_event('w', NONE, false);
        g.frame();
    };
    w(&mut g);
    assert!(!g.has_keyboard(), "a HUD leaves keys to the game");
    g.mq().key_up_event(KeyCode::W, NONE);

    g.down(50.0, 60.0);
    g.up(50.0, 60.0);
    g.frame();
    assert!(g.has_keyboard(), "the field has the focus");
    w(&mut g);
    assert_eq!(g.value(), "w");

    let ctrl = KeyMods { ctrl: true, ..NONE };
    g.mq().key_down_event(KeyCode::B, ctrl, false);
    g.mq().char_event('b', ctrl, false);
    g.mq().key_up_event(KeyCode::B, ctrl);
    g.mq().char_event('\u{8}', NONE, false);
    g.frame();
    assert_eq!(g.value(), "w", "a shortcut types nothing");
}

#[test]
fn a_touch_on_a_field_opens_ruins_keyboard_where_there_is_no_other() {
    for own_keyboard in [false, true] {
        let mut g = Game::new(1.0, 1.0, None);
        g.router.own_keyboard = own_keyboard;
        g.touch(TouchPhase::Started, 50.0, 60.0);
        g.touch(TouchPhase::Ended, 50.0, 60.0);
        g.frame();
        assert_eq!(g.doc.keyboard_open(User::FIRST), own_keyboard);
        assert!(g.has_keyboard());
        assert_eq!(g.doc.media_input(), media(true));

        g.mq().key_down_event(KeyCode::A, NONE, false);
        g.mq().char_event('a', NONE, false);
        g.frame();
        assert!(!g.doc.keyboard_open(User::FIRST), "a real key is a real keyboard");
        assert_eq!(g.value(), "a");
    }
}

#[test]
fn a_page_that_takes_nothing_gets_nothing() {
    let mut g = Game::new(1.0, 1.0, None);
    g.mq().mouse_motion_event(50.0, 20.0);
    g.frame();
    assert!(g.router.over());
    g.takes = PageInput::NONE;
    g.down(50.0, 20.0);
    g.up(50.0, 20.0);
    g.mq().key_down_event(KeyCode::Tab, NONE, false);
    g.frame();
    assert_eq!(g.clicks, 0);
    assert!(!g.router.has_pointer() && !g.router.over() && !g.has_keyboard());
    assert_eq!(g.doc.focused(User::FIRST), None);
}

#[test]
fn keys_have_the_webs_names() {
    assert_eq!(names::key(KeyCode::Space, false), (" ", "Space"));
    assert_eq!(names::key(KeyCode::A, true), ("A", "KeyA"));
    assert_eq!(names::key(KeyCode::Key2, true), ("@", "Digit2"));
    assert_eq!(names::key(KeyCode::Down, false), ("ArrowDown", "ArrowDown"));
    assert_eq!(names::key(KeyCode::LeftSuper, false), ("Meta", "MetaLeft"));
    assert_eq!(names::web_char('/', Some(KeyCode::Slash), true), '?');
    assert_eq!(names::web_char('/', Some(KeyCode::Key7), true), '/');
}

#[cfg(feature = "inspector")]
mod inspector {
    use macroquad::miniquad::KeyMods;
    use ruin::Damage;
    use ruin::reflector::PageFrame;

    use super::*;

    impl Game {
        /// What drawing the page does, without a texture.
        fn drawn(&mut self) {
            self.inspector.shown = true;
            let view = Viewport {
                width: 800.0,
                height: 600.0,
                auto_height: false,
            };
            let damage = self.doc.update(view);
            let frame = PageFrame::new(self.place.scale).with_changed(damage != Damage::None);
            self.doc.give_back_damage(damage);
            self.inspector.over.follow(&mut self.doc, frame);
            if let Some(panel) = self.inspector.over.document_mut() {
                panel.update(view);
            }
            self.inspector.end();
        }

        fn step(&mut self) {
            self.frame();
            self.drawn();
        }

        /// Ctrl+Shift+W, pressed and let go in one frame.
        fn shortcut(&mut self) {
            let mods = KeyMods {
                shift: true,
                ctrl: true,
                ..NONE
            };
            self.mq().key_down_event(KeyCode::W, mods, false);
            self.mq().key_up_event(KeyCode::W, mods);
        }

        fn click_panel(&mut self, label: &str) {
            let doc = self.inspector.document().expect("it's open");
            let tree = doc.tree();
            let named = |n: &ruin::NodeId| {
                let text = tree.descendants(*n).filter_map(|t| tree.get(t)?.text());
                doc.selector(*n).starts_with("button") && text.collect::<String>().trim() == label
            };
            let mut buttons = tree.descendants(tree.root()).filter(named);
            let at = buttons.find_map(|n| doc.element_rect(n));
            let at = at.unwrap_or_else(|| panic!("no {label} button"));
            let (x, y) = (at.x + at.w / 2.0, at.y + at.h / 2.0);
            self.down(x, y);
            self.step();
            self.up(x, y);
            self.step();
        }
    }

    #[test]
    fn it_opens_over_the_page_takes_its_input_and_closes() {
        let mut g = Game::new(1.0, 1.0, None);
        g.takes = PageInput::NONE;
        g.drawn();
        g.shortcut();
        g.step();
        assert!(g.inspector.over.is_open(), "whatever input the page takes");
        assert!(g.inspector.has_keyboard());

        // It opens picking.
        g.takes = PageInput::ALL;
        g.down(50.0, 20.0);
        g.step();
        assert!(g.router.has_pointer(), "the press isn't the game's");
        g.up(50.0, 20.0);
        g.step();
        assert_eq!(g.clicks, 0, "a pick isn't a click");
        let picked = g.inspector.over.panel().expect("open").selected();
        assert_eq!(picked, g.doc.element_by_id("go"));

        // What's not over the panel is the page's again.
        g.down(50.0, 20.0);
        g.step();
        g.up(50.0, 20.0);
        g.step();
        assert_eq!(g.clicks, 1);

        g.click_panel("Cost");
        g.click_panel("Record");
        for i in 0..4 {
            let go = g.doc.element_by_id("go").expect("the button");
            g.doc.set_text(go, &format!("Go {i}"));
            g.step();
        }
        g.click_panel("Stop");
        assert!(g.inspector.over.panel().expect("open").recorder().frames().len() >= 4);
        g.click_panel("Draw");
        g.click_panel("Capture frame");
        g.step();
        let capture = g.inspector.over.panel().expect("open").capture();
        assert!(capture.is_some(), "a frame is captured");

        g.click_panel("Close");
        assert!(!g.inspector.over.is_open() && !g.inspector.has_pointer());
    }

    #[test]
    fn one_press_opens_or_closes_one_of_a_games_inspectors() {
        let mut a = Game::new(1.0, 1.0, None);
        let mut b = Game::new(1.0, 1.0, None);
        let both = |a: &mut Game, b: &mut Game| {
            a.shortcut();
            b.shortcut();
            a.frame();
            b.frame();
            a.drawn();
            b.drawn();
        };
        a.drawn();
        b.drawn();
        both(&mut a, &mut b);
        assert!(a.inspector.over.is_open() && !b.inspector.over.is_open());

        // Its panel's input isn't the other page's.
        b.takes = PageInput::ALL;
        a.mq().mouse_motion_event(50.0, 20.0);
        a.step();
        b.down(50.0, 20.0);
        b.frame();
        b.up(50.0, 20.0);
        b.frame();
        assert_eq!(b.clicks, 0, "it's picking on the first page");

        both(&mut a, &mut b);
        assert!(!a.inspector.over.is_open() && !b.inspector.over.is_open());
        // A page that isn't drawn over the screen has nowhere for one.
        a.step();
        b.step();
        a.inspector.shown = false;
        both(&mut a, &mut b);
        assert!(!a.inspector.over.is_open() && b.inspector.over.is_open());
    }
}

/// Two pages over each other, `front` updated first, as the game does.
struct Pages {
    front: Game,
    back: Game,
}

impl Pages {
    fn new() -> Pages {
        let mut pages = Pages {
            front: Game::new(1.0, 1.0, None),
            back: Game::new(1.0, 1.0, Some(Rect::new(50.0, 0.0, 700.0, 600.0))),
        };
        pages.back.id = 1;
        // Both hear Go's key: the one in front has it. The one behind has another for its field.
        for (page, keys) in [(&mut pages.front, "g"), (&mut pages.back, "g h")] {
            let go = page.doc.element_by_id("go").expect("the button");
            page.doc.set_attr(go, "accesskey", Some(keys));
            page.takes = PageInput::POINTER;
        }
        pages.frame();
        pages
    }

    fn both(&mut self, does: impl Fn(&mut Game)) {
        does(&mut self.front);
        does(&mut self.back);
    }

    /// The clicks of each, so far.
    fn frame(&mut self) -> (usize, usize) {
        self.front.frame();
        self.back.frame();
        (self.front.clicks, self.back.clicks)
    }
}

#[test]
fn a_page_has_what_those_over_it_left() {
    let mut p = Pages::new();
    p.both(|g| {
        g.down(75.0, 20.0);
        g.up(75.0, 20.0);
    });
    assert_eq!(p.frame(), (1, 0), "on both buttons");
    assert!(p.front.router.has_pointer() && !p.back.router.has_pointer());
    p.both(|g| {
        g.down(125.0, 20.0);
        g.up(125.0, 20.0);
    });
    assert_eq!(p.frame(), (1, 1), "beside the one in front");
    assert!(!p.front.router.has_pointer() && p.back.router.has_pointer());

    let press = |key: KeyCode| move |g: &mut Game| g.mq().key_down_event(key, NONE, false);
    p.both(press(KeyCode::G));
    assert_eq!(p.frame(), (2, 1));
    p.both(press(KeyCode::H));
    assert_eq!(p.frame(), (2, 2), "what the one in front has no use for");
    p.both(press(KeyCode::X));
    p.both(|g| g.mq().key_up_event(KeyCode::G, NONE));
    p.both(|g| g.mq().key_up_event(KeyCode::H, NONE));
    p.frame();
    p.both(press(KeyCode::X));
    p.frame();
    assert!(!p.front.has_keyboard() && !p.back.has_keyboard(), "the game's");
}

#[test]
fn what_is_typed_in_a_page_is_no_others_key() {
    let mut p = Pages::new();
    p.both(|g| {
        g.down(125.0, 60.0);
        g.up(125.0, 60.0);
    });
    p.frame();
    p.both(|g| {
        g.mq().key_down_event(KeyCode::G, NONE, false);
        g.mq().char_event('g', NONE, false);
    });
    assert_eq!(p.frame(), (0, 0));
    assert_eq!(p.back.value(), "g");
}

#[test]
fn a_page_that_is_a_window_leaves_nothing_to_those_behind() {
    let mut p = Pages::new();
    p.front.doc.set_takes(ruin::Takes::Everywhere);
    let play = |g: &mut Game| {
        g.down(125.0, 20.0);
        g.up(125.0, 20.0);
        g.mq().key_down_event(KeyCode::H, NONE, false);
        g.mq().key_up_event(KeyCode::H, NONE);
    };
    p.both(play);
    assert_eq!(p.frame(), (0, 0));
    assert!(p.front.router.has_pointer(), "nor to the game");
    p.front.doc.set_takes(ruin::Takes::Nothing);
    p.both(play);
    p.both(|g| {
        g.down(75.0, 20.0);
        g.up(75.0, 20.0);
    });
    assert_eq!(p.frame(), (1, 3), "one that watches leaves it all");
    assert!(!p.front.router.has_pointer());
}
