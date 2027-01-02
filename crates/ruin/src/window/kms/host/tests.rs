//! On a real screen of the kernel's, which a simulated one (vkms) is too: CI loads it, and runs these as root with
//! `RUIN_TEST_CARD` saying which it is. They take the screen, so they're not for a desktop.

use std::path::PathBuf;

use super::*;
use crate::document::{Damage, Document, FrameDelta, User, Viewport};
use crate::window::{Kms, KmsHost, Options, ScreenMode, run_app};

fn options() -> Kms {
    Kms {
        host: KmsHost::Always,
        card: Some(PathBuf::from(
            std::env::var_os("RUIN_TEST_CARD").expect("RUIN_TEST_CARD: a card with a screen to use"),
        )),
        scale: Some(1.0),
        ..Kms::default()
    }
}

/// Shows `drawing` and waits for the screen to have it.
fn show(screen: &mut Screen, drawing: &mut Drawing, arrow: Option<(&Arrow, (f32, f32))>) {
    loop {
        while !screen.ready(Instant::now()) {
            let mut fds = [PollFd::from_borrowed_fd(screen.fd(), PollFlags::IN)];
            let soon = Timespec {
                tv_sec: 0,
                tv_nsec: 5_000_000,
            };
            if poll(&mut fds, Some(&soon)).unwrap() > 0 {
                screen.hear();
            }
        }
        if screen.show(drawing.picture(), &drawing.shown, arrow).unwrap() {
            break;
        }
    }
    drawing.shown.clear();
    // Shown at the screen's next picture.
    while screen.waiting() {
        let mut fds = [PollFd::from_borrowed_fd(screen.fd(), PollFlags::IN)];
        poll(&mut fds, None).unwrap();
        screen.hear();
    }
}

#[test]
#[ignore = "takes a screen: CI runs it on a simulated one"]
fn the_page_is_on_the_screen_piece_by_piece_as_it_would_be_whole() {
    let seat = Seat::open().unwrap();
    let mut screen = Screen::open(&seat, &options()).unwrap();
    let size = screen.size;
    let mut doc = Document::from_html(
        "screen.html",
        "<html><body><style>body { margin: 0; background: #204060 } #box { width: 90px; height: 40px; background: red }
         #box:hover { background: lime }</style><div id='box'>Box</div></body></html>",
    );
    let mut drawing = Drawing {
        mirror: Mirror::new(),
        layers: Layers::new(&crate::window::Options::default()),
        view: Some((size, (0.0, 0.0))),
        scale: 1.0,
        flat: Vec::new(),
        shown: Vec::new(),
    };
    let update = |doc: &mut Document, drawing: &mut Drawing| {
        let damage: Damage = doc.update(Viewport {
            width: size.0 as f32,
            height: size.1 as f32,
            auto_height: false,
        });
        let mut delta = FrameDelta::default();
        doc.record_delta(&damage, 1.0, &mut delta);
        drawing.mirror.apply(&delta);
        let change = change_of(&drawing.mirror.list, &delta);
        drawing.layers.prepare(change).unwrap();
        drawing.draw();
    };
    let expected = |drawing: &Drawing| -> Vec<u32> {
        let pixels = drawing.layers.picture().pixels.as_chunks::<4>().0;
        pixels
            .iter()
            .map(|p| u32::from_be_bytes([0, p[0], p[1], p[2]]))
            .collect()
    };
    update(&mut doc, &mut drawing);
    show(&mut screen, &mut drawing, None);
    let first = screen.on_screen().expect("our buffer on the screen");
    assert!(first == expected(&drawing));
    let last = (size.0 * size.1) as usize - 1;
    assert_eq!((first[5], first[last]), (0xff0000, 0x204060));

    // The box changes color under the mouse: only it is copied, into each buffer in turn.
    let mouse = crate::document::Pointer::mouse(50.0, 20.0);
    doc.input(User::FIRST, crate::document::Input::PointerMove(mouse));
    update(&mut doc, &mut drawing);
    let copied: u32 = drawing.shown.iter().map(|r| r.2 * r.3).sum();
    assert!(copied <= 100 * 50, "{:?}", drawing.shown);
    for _ in 0..3 {
        show(&mut screen, &mut drawing, None);
        let now = screen.on_screen().unwrap();
        assert_eq!(now[5], 0x00ff00);
        assert!(now == expected(&drawing));
    }

    // The arrow comes, moves and goes, and what it was over is as it was.
    let arrow = Arrow::new(1.0);
    for at in [(200.0, 100.0), (210.0, 105.0), (10.0, 10.0)] {
        show(&mut screen, &mut drawing, Some((&arrow, at)));
        let now = screen.on_screen().unwrap();
        let (x, y) = (at.0 as usize, at.1 as usize);
        let white = (y + 9) * size.0 as usize + x + 3;
        assert_eq!(now[white], 0xffffff, "the arrow at {at:?}");
        let page = expected(&drawing);
        let changed = now.iter().zip(&page).filter(|(a, b)| a != b).count();
        assert!(
            changed < 400,
            "only one arrow is on the screen, not {changed} pixels of them"
        );
    }
    show(&mut screen, &mut drawing, None);
    assert!(screen.on_screen().unwrap() == expected(&drawing));
}

#[test]
#[ignore = "takes a screen: CI runs it on a simulated one"]
fn an_app_runs_on_the_screen_until_it_closes() {
    let sizes = Arc::new(std::sync::Mutex::new(Vec::new()));
    let seen = sizes.clone();
    let options = Options {
        kms: options(),
        ..Options::default()
    };
    let doc = Document::from_html("app.html", "<p id='n'>0</p>");
    let make: crate::window::MakeApp = Box::new(move |_, _| {
        let mut n = 0;
        Box::new(move |doc, frame| {
            n += 1;
            let p = doc.element_by_id("n").unwrap();
            doc.set_text(p, &n.to_string());
            assert!(frame.window().is_none());
            assert!(
                frame
                    .set_keyboard_names(&super::super::KeyboardNames::layout("nowhere"))
                    .failed()
            );
            assert!(
                frame
                    .set_keyboard_names(&super::super::KeyboardNames::layout("fr"))
                    .changed()
            );
            seen.lock().unwrap().push(frame.size());
            if n == 30 {
                frame.close();
            }
        })
    });
    run_app("app", doc, options, make).unwrap();
    let sizes = sizes.lock().unwrap();
    assert_eq!(sizes.len(), 30);
    assert!(sizes.iter().all(|s| s.0 >= 640 && *s == sizes[0]), "{sizes:?}");
}

#[test]
#[ignore = "takes a screen: CI runs it on a simulated one"]
fn a_page_that_panics_gives_the_screen_back() {
    let doc = Document::from_html("app.html", "<p>Hello</p>");
    let options = Options {
        kms: options(),
        ..Options::default()
    };
    let make: crate::window::MakeApp = Box::new(|_, _| Box::new(|_, _| panic!("on purpose")));
    let error = run_app("app", doc, options, make).unwrap_err();
    assert!(error.contains("panic"), "{error}");
    // Which the next program can have.
    let seat = Seat::open().unwrap();
    Screen::open(&seat, &self::options()).unwrap();
}

#[test]
#[ignore = "takes a screen: CI runs it on a simulated one"]
fn asking_for_what_there_is_none_of_says_what_there_is() {
    let seat = Seat::open().unwrap();
    let error = |kms: Kms| Screen::open(&seat, &kms).err().expect("no such screen");
    let output = error(Kms {
        output: Some("HDMI-A-9".into()),
        ..options()
    });
    assert!(
        output.contains("HDMI-A-9 isn't plugged in") && output.contains("(plugged in)"),
        "{output}"
    );
    let mode = error(Kms {
        mode: Some(ScreenMode {
            width: 7,
            height: 7,
            hz: Some(1),
        }),
        ..options()
    });
    assert!(mode.contains("no 7x7 at 1 Hz") && mode.contains(" Hz,"), "{mode}");
    let card = error(Kms {
        card: Some("/dev/dri/card99".into()),
        ..options()
    });
    assert!(card.contains("/dev/dri/card99"), "{card}");
}
