use ruin::{Input, Key, Viewport};

use super::*;

struct Couch {
    doc: Document,
    tv: Tv,
}

impl Couch {
    fn new() -> Couch {
        let mut doc = page();
        doc.set_platform(Some(ruin::document::Platform::Android));
        let tv = Tv::new(&mut doc, None);
        let mut couch = Couch { doc, tv };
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

    fn wait(&mut self, seconds: f64) {
        for _ in 0..(seconds * 60.0) as u32 {
            self.doc.set_time(self.doc.time() + 1.0 / 60.0);
            self.tv.frame(&mut self.doc, 1.0 / 60.0);
            self.doc.update(TV);
        }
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
