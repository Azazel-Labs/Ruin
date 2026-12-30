use ruin::{Input, Key, Viewport};

use crate::buttons::Buttons;

use super::*;

struct Couch {
    doc: Document,
    tv: Tv,
    /// The finger on the remote, which comes each frame, as from an Apple TV.
    finger: Swipe,
    /// An Apple TV's buttons.
    buttons: Buttons,
}

impl Couch {
    fn new() -> Couch {
        Couch::open(None)
    }

    fn open(kept: Option<&str>) -> Couch {
        let mut doc = page();
        doc.set_platform(Some(ruin::document::Platform::Android));
        let tv = Tv::new(&mut doc, kept);
        let mut couch = Couch {
            doc,
            tv,
            finger: Swipe::lifted(),
            buttons: Buttons::default(),
        };
        couch.wait(1.0);
        couch
    }

    /// Presses a key of the remote, as the window gives it to the app and then to the page. Returns whether the app
    /// goes on.
    fn press(&mut self, name: &str) -> bool {
        let on = self.tv.key(&mut self.doc, name);
        let key = match name {
            "ArrowLeft" => Some(Key::Left),
            "ArrowRight" => Some(Key::Right),
            "ArrowUp" => Some(Key::Up),
            "ArrowDown" => Some(Key::Down),
            "Enter" => Some(Key::Enter),
            _ => None,
        };
        for (key, down) in key.into_iter().flat_map(|k| [(k, true), (k, false)]) {
            self.doc.input(
                User::FIRST,
                Input::Nav {
                    key,
                    down,
                    shift: false,
                },
            );
        }
        self.wait(0.6);
        on
    }

    /// A finger goes along the remote's surface from one place to another in `seconds`, and lifts.
    fn swipe(&mut self, from: (f32, f32), to: (f32, f32), seconds: f64) {
        let moves = (seconds * 60.0) as u32;
        for k in 0..=moves {
            let part = k as f32 / moves as f32;
            let at = Swipe::at(from.0 + (to.0 - from.0) * part, from.1 + (to.1 - from.1) * part);
            self.finger = at;
            self.wait(1.0 / 60.0);
        }
        self.finger = Swipe::lifted();
        self.wait(1.5);
    }

    fn wait(&mut self, seconds: f64) {
        for _ in 0..(seconds * 60.0).round() as u32 {
            self.doc.set_time(self.doc.time() + 1.0 / 60.0);
            self.buttons.frame(&mut self.doc, &mut self.tv, 1.0 / 60.0);
            self.tv.swipe(&mut self.doc, self.finger);
            self.tv.frame(&mut self.doc, 1.0 / 60.0);
            self.doc.update(TV);
        }
    }

    /// Holds a button of an Apple TV's remote for some `seconds`. Returns whether the app took it.
    fn hold(&mut self, key: &'static str, seconds: f64) -> bool {
        let down = self.buttons.press(&mut self.doc, &mut self.tv, key, true);
        self.wait(seconds);
        let up = self.buttons.press(&mut self.doc, &mut self.tv, key, false);
        assert_eq!(down, up, "the system gets both halves of {key} or neither");
        self.wait(0.7);
        down
    }

    /// The screen as `apple/Remote.swift` sees it.
    fn seen(&mut self) -> Vec<[u8; 4]> {
        let frame = self.doc.frame(TV);
        self.doc.render(&frame, 1.0).pixels.as_chunks::<4>().0.to_vec()
    }

    /// How many pixels of the player's bar are filled, as `apple/Remote.swift` counts them.
    fn bar(&mut self) -> usize {
        let full = |p: &&[u8; 4]| [0xff, 0xcf, 0x7a].iter().zip(*p).all(|(a, b)| b.abs_diff(*a) <= 8);
        let seen = self.seen();
        let rows = seen[480 * 960..516 * 960].chunks(960);
        rows.map(|row| row.iter().filter(full).count()).max().unwrap()
    }

    fn text(&self, id: &str) -> String {
        let node = self.doc.element_by_id(id).unwrap();
        let children = self.doc.tree().children(node);
        children.filter_map(|n| self.doc.tree().get(n)?.text()).collect()
    }

    /// Checks the page as it is, and keeps its picture in the folder PICTURES names, to look at.
    fn look(&mut self, name: &str) {
        let wrong = self.doc.diagnostics();
        assert!(wrong.is_empty(), "{wrong:#?}");
        let frame = self.doc.frame(TV);
        for text in &frame.layout.texts {
            for run in text.content.runs.iter() {
                assert!(
                    run.size >= 14.0,
                    "{name}: small text from the couch: {:?}",
                    text.content.text
                );
            }
        }
        if let Some(folder) = std::env::var_os("PICTURES") {
            let image = self.doc.render(&frame, 2.0);
            let mut ppm = format!("P6\n{} {}\n255\n", image.width, image.height).into_bytes();
            ppm.extend(image.pixels.as_chunks::<4>().0.iter().flat_map(|p| [p[0], p[1], p[2]]));
            std::fs::write(std::path::Path::new(&folder).join(format!("tv-{name}.ppm")), ppm).unwrap();
        }
    }
}

/// A TV's screen, whatever its resolution, in the page's pixels.
const TV: Viewport = Viewport {
    width: 960.0,
    height: 540.0,
    auto_height: false,
};

#[test]
fn the_remote_reaches_every_show() {
    let mut couch = Couch::new();
    couch.look("first");
    for (row, (_, shows)) in ROWS.iter().enumerate() {
        for (at, show) in shows.iter().enumerate() {
            assert_eq!(couch.text("name"), SHOWS[*show].name);
            let (node, _) = couch.tv.rows[row][at];
            assert_eq!(couch.doc.focused(User::FIRST), Some(node));
            let place = couch.doc.element_rect(node).unwrap();
            assert!(
                place.x >= 47.9 && place.right() <= 912.1 && place.y >= 270.0 && place.bottom() <= 513.0,
                "{:?} is off the screen, or where a TV may cut it off: {place:?}",
                SHOWS[*show].name
            );
            couch.look(&format!("{row}-{at}"));
            couch.press("ArrowRight");
        }
        couch.press("ArrowDown");
    }
    assert_eq!(couch.tv.at, Some((2, 5)), "there's nothing below the last row");
    couch.press("ArrowUp");
    assert_eq!(couch.tv.at, Some((1, 5)), "a row is where it was left");
    assert!(couch.press("BrowserBack") && couch.tv.at == Some((1, 0)));
    assert!(couch.press("BrowserBack") && couch.tv.at == Some((0, 0)));
    assert!(!couch.press("BrowserBack"), "Back closes it from the top");
}

#[test]
fn a_show_plays() {
    let mut couch = Couch::new();
    couch.press("Enter");
    assert!(couch.tv.is_playing());
    assert_eq!(
        (couch.text("playing"), couch.text("time")),
        ("The Last Lighthouse".to_owned(), "0:40:12".to_owned())
    );
    couch.look("playing");
    couch.press("Enter");
    assert!(!couch.tv.is_playing(), "the same key pauses it");
    let still = couch.text("time");
    couch.wait(5.0);
    assert_eq!(couch.text("time"), still);
    couch.look("paused");
    couch.press("MediaFastForward");
    couch.press("ArrowLeft");
    assert_eq!(couch.text("time"), "0:41:02");
    couch.press("MediaPlayPause");
    couch.wait(4.0);
    let player = couch.doc.element_by_id("player").unwrap();
    assert!(
        couch.doc.attr(player, "class").unwrap().contains("quiet"),
        "the controls go away"
    );
    couch.look("quiet");
    assert!(couch.press("BrowserBack"));
    assert!(couch.tv.playing.is_none() && couch.tv.at == Some((0, 0)));
    let kept = couch.tv.kept();
    assert!(kept.starts_with("246") && kept.lines().count() == SHOWS.len(), "{kept}");
    assert_eq!(
        Tv::new(&mut page(), Some(&kept)).kept(),
        kept,
        "it goes on where it was"
    );
    assert_eq!(Tv::new(&mut page(), Some("x\n99999999\n")).watched[1], SHOWS[1].length);
    couch.tv.watched[0] = SHOWS[0].length - 1.0;
    couch.press("MediaPlayPause");
    couch.wait(2.0);
    assert!(couch.tv.playing.is_none(), "it ends by itself");
}

#[test]
fn a_finger_on_the_remote_does_what_the_arrows_do() {
    let mut couch = Couch::new();
    couch.swipe((0.0, 0.0), (0.45, 0.05), 0.6);
    assert_eq!(couch.tv.at, Some((0, 1)));
    couch.swipe((0.0, 0.0), (0.05, 0.4), 0.6);
    assert_eq!(couch.tv.at, Some((1, 0)));
    couch.swipe((0.0, 0.0), (0.0, -0.4), 0.6);
    assert_eq!(couch.tv.at, Some((0, 1)), "a row is where it was left");
    // Flicked, it goes on to the end of the row.
    couch.swipe((-0.6, 0.0), (0.6, 0.0), 0.1);
    assert_eq!(couch.tv.at, Some((0, ROWS[0].1.len() - 1)));
    // The show leans before it lets go.
    couch.finger = Swipe::at(0.0, 0.0);
    couch.wait(0.1);
    couch.finger = Swipe::at(-0.15, 0.0);
    couch.wait(0.1);
    let node = couch.doc.focused(User::FIRST).unwrap();
    let style = |couch: &Couch| couch.doc.attr(node, "style").unwrap_or_default().to_owned();
    assert!(style(&couch).starts_with("translate: -"), "{}", style(&couch));
    couch.finger = Swipe::lifted();
    couch.wait(0.1);
    assert_eq!(style(&couch), "translate: 0.0px 0.0px");
}

#[test]
fn a_finger_moves_the_bar_while_it_is_paused() {
    let mut couch = Couch::new();
    couch.press("Enter");
    couch.wait(4.0);
    let before = couch.tv.watched[0];
    couch.swipe((-0.5, 0.0), (0.5, 0.0), 1.0);
    assert!(couch.tv.watched[0] < before + 5.0, "it plays on");
    assert!(couch.tv.playing.as_ref().unwrap().controls > 0.0, "with its controls");
    couch.finger = Swipe::at(0.3, 0.0);
    couch.wait(4.0);
    assert!(
        couch.tv.playing.as_ref().unwrap().controls <= 0.0,
        "a finger that rests on the remote doesn't keep them"
    );
    couch.finger = Swipe::lifted();
    couch.press("Enter");
    let before = couch.tv.watched[0];
    couch.swipe((-0.5, 0.0), (0.5, 0.1), 1.0);
    let part = (couch.tv.watched[0] - before) / SHOWS[0].length;
    assert!((0.2..0.3).contains(&part), "{part}");
    couch.look("scrubbed");
    couch.swipe((0.0, -0.5), (0.0, 0.5), 0.5);
    let bar = couch.doc.element_by_id("bar");
    assert_eq!(couch.doc.focused(User::FIRST), bar, "down doesn't reach the rows");
    couch.press("BrowserBack");
    assert!(couch.tv.playing.is_none() && couch.tv.at == Some((0, 0)));
    assert!(
        couch
            .doc
            .focused(User::FIRST)
            .is_some_and(|n| n == couch.tv.rows[0][0].0)
    );
}

/// What `apple/Remote.swift` does in the simulator, with what it looks for on the screen.
#[test]
fn an_apple_tvs_remote_does_it_all() {
    let mut couch = Couch::new();
    for (key, at) in [
        ("ArrowRight", (0, 1)),
        ("ArrowDown", (1, 0)),
        ("ArrowUp", (0, 1)),
        ("ArrowLeft", (0, 0)),
    ] {
        assert!(couch.hold(key, 0.1));
        assert_eq!(couch.tv.at, Some(at), "{key}");
    }
    couch.hold("ArrowRight", 1.5);
    couch.hold("ArrowLeft", 0.1);
    assert_eq!(
        couch.tv.at,
        Some((0, ROWS[0].1.len() - 2)),
        "held, it goes on to the end"
    );
    assert!(couch.hold("BrowserBack", 0.1));
    assert_eq!(couch.tv.at, Some((0, 0)));

    couch.hold("Enter", 0.1);
    let began = couch.bar();
    assert!(began > 0);
    couch.wait(4.0);
    assert_eq!(couch.bar(), 0, "the controls go away by themselves");
    for _ in 0..5 {
        couch.hold("ArrowRight", 0.1);
    }
    assert!(couch.bar() > began + 5, "{began} to {}", couch.bar());
    couch.hold("MediaPlayPause", 0.1);
    couch.wait(1.0);
    let still = couch.seen();
    couch.wait(4.0);
    assert!(
        couch.bar() > 0 && couch.seen() == still,
        "nothing moves while it's stopped"
    );
    assert!(couch.hold("BrowserBack", 0.1), "Back leaves the player");
    assert!(couch.tv.playing.is_none() && couch.tv.at == Some((0, 0)));
    assert!(!couch.hold("BrowserBack", 0.1), "and then the app");

    // Another app came to the front with an arrow held.
    couch.buttons.press(&mut couch.doc, &mut couch.tv, "ArrowRight", true);
    couch.buttons.let_go();
    couch.wait(2.0);
    assert_eq!(couch.tv.at, Some((0, 1)));

    let mut again = Couch::open(Some(&couch.tv.kept()));
    again.hold("Enter", 0.1);
    assert!(again.bar() > began + 5, "it goes on where it was");
}
