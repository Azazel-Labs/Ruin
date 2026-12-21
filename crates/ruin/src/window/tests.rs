//! The page's thread, driven as the window's thread drives it, with a mirror standing in for the render thread.

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::JoinHandle;

use crate::document::Mirror;

use super::*;
use crate::window::pipeline::{Frame, ToPage, page_thread};

const PAGE: &str = r#"<html><head><style>
    body { margin: 0; font-size: 14px }
    .card { height: 300px; margin: 8px; padding: 12px; background: #eee }
    .card:hover { background: #ddf }
</style></head><body>
    <div class="card" id="a">First</div>
    <div class="card" id="b">Second</div>
    <div class="card" id="c">Third</div>
</body></html>"#;

const SIZE: (u32, u32) = (480, 300);
const SCALE: f32 = 1.5;

#[test]
fn select_typeahead_expires_before_the_first_key_after_an_idle_window() {
    let mut page = Page::new(
        PathBuf::from("typeahead.html"),
        Options::default(),
        Document::from_html(
            "typeahead.html",
            "<select id='s'><option>Zero</option><option>Apple</option><option>Banana</option><option>Blueberry</option></select>",
        ),
    );
    page.size = SIZE;
    page.update(&mut None);
    let s = page.doc.element_by_id("s").unwrap();
    page.doc
        .focus(User::FIRST, Some(s), crate::document::FocusFrom::Keyboard);
    let key = |page: &mut Page, text: &str| {
        page.input(Input::Key {
            key: text.into(),
            code: String::new(),
            text: Some(text.into()),
            down: true,
            repeat: false,
        });
    };
    key(&mut page, "b");
    assert_eq!(page.doc.value(s), Some("Banana"));
    // Simulate idle time without sleeping or measuring performance. No intervening update.
    page.started -= Duration::from_secs(2);
    key(&mut page, "a");
    assert_eq!(page.doc.value(s), Some("Apple"));
}

/// The page's thread and the ends of its channels the window's and the render thread's would hold.
struct Pipeline {
    inbox: Sender<ToPage>,
    frames: Receiver<Box<Frame>>,
    thread: JoinHandle<()>,
    mirror: Mirror,
}

impl Pipeline {
    fn start() -> Pipeline {
        Self::with_options(Options::default())
    }

    fn with_options(options: Options) -> Pipeline {
        let (inbox, page_inbox) = mpsc::channel();
        let (send, frames) = mpsc::channel();
        let thread = std::thread::spawn(move || {
            let mut page = Page::new(
                PathBuf::from("no such directory/page.html"),
                options,
                Document::from_html("page.html", PAGE),
            );
            page.watched.clear();
            page.input(Input::Resized {
                size: SIZE,
                scale: SCALE,
                density: ScreenDensity::UNKNOWN,
            });
            page_thread(page, &page_inbox, &send, &|_| {});
        });
        Pipeline {
            inbox,
            frames,
            thread,
            mirror: Mirror::new(),
        }
    }

    fn send(&self, input: Input) {
        self.inbox.send(ToPage::Input(input)).unwrap();
    }

    /// The next frame, applied to the mirror and handed back as the render thread does.
    fn frame(&mut self) -> (bool, View) {
        let frame = self.frames.recv_timeout(Duration::from_secs(20)).expect("a frame");
        if frame.fresh {
            self.mirror = Mirror::new();
        }
        self.mirror.apply(&frame.delta);
        let full = frame.delta.is_full();
        let view = frame.view;
        self.inbox.send(ToPage::Spare(frame)).unwrap();
        (full, view)
    }

    /// The next frame that changes something (frames recorded before the input came in are empty), as
    /// [`Pipeline::frame`].
    fn changed(&mut self, view: View) -> (bool, View) {
        for _ in 0..100 {
            let frame = self.frames.recv_timeout(Duration::from_secs(20)).expect("a frame");
            if frame.fresh {
                self.mirror = Mirror::new();
            }
            self.mirror.apply(&frame.delta);
            let full = frame.delta.is_full();
            let moved = full || !frame.delta.ranges().is_empty() || frame.view != view;
            let view = frame.view;
            self.inbox.send(ToPage::Spare(frame)).unwrap();
            if moved {
                return (full, view);
            }
        }
        panic!("nothing changed");
    }

    /// Whether the next frame changes nothing: the page thread records one each time a delta comes back, as
    /// hosts draw every frame, and when nothing changed it's empty.
    fn unchanged(&mut self) -> bool {
        let frame = self.frames.recv_timeout(Duration::from_secs(20)).expect("a frame");
        let empty = !frame.fresh && !frame.delta.is_full() && frame.delta.ranges().is_empty();
        self.mirror.apply(&frame.delta);
        self.inbox.send(ToPage::Spare(frame)).unwrap();
        empty
    }

    fn quiet(&self) -> bool {
        matches!(
            self.frames.recv_timeout(Duration::from_millis(300)),
            Err(RecvTimeoutError::Timeout)
        )
    }
}

#[test]
fn event_driven_pipeline_sleeps_after_present_and_wakes_for_input_and_repaint() {
    let mut pipe = Pipeline::with_options(Options {
        event_driven: true,
        ..Options::default()
    });
    assert!(pipe.frame().0);
    assert!(pipe.quiet(), "returning a spare must not schedule another idle frame");
    pipe.send(Input::Cursor(Some((20.0, 20.0))));
    assert!(!pipe.frame().0, "hover patches the retained scene");
    let mut reference = Document::from_html("page.html", PAGE);
    reference.set_hovered(User::FIRST, reference.element_by_id("a"));
    check(&pipe.mirror, &mut reference);
    assert!(pipe.quiet());
    pipe.send(Input::Redraw);
    assert!(pipe.unchanged(), "expose presents the retained scene without an upload");
    assert!(pipe.quiet());
    pipe.send(Input::Resized {
        size: (640, 300),
        scale: 2.0,
        density: ScreenDensity::UNKNOWN,
    });
    let (full, view) = pipe.frame();
    assert!(full, "DPI changes rebuild the device-scaled scene");
    assert_eq!(view.0, (640, 300));
    assert!(pipe.quiet());
    pipe.inbox.send(ToPage::Close).unwrap();
    pipe.thread.join().unwrap();
}

#[test]
fn event_driven_scheduler_runs_transitions_until_they_finish() {
    let mut page = Page::new(
        PathBuf::from("transition.html"),
        Options {
            event_driven: true,
            ..Options::default()
        },
        Document::from_html(
            "transition.html",
            "<style>div{width:40px;height:40px;background:red;transition:background-color 1s}div:hover{background:blue}</style><div id='a'></div>",
        ),
    );
    page.watched.clear();
    page.size = SIZE;
    page.update(&mut None);
    page.redraw = false;
    assert!(!page.needs_frame());
    assert!(!page.needs_poll(), "an app without watched files has no polling timer");
    page.doc.set_hovered(User::FIRST, page.doc.element_by_id("a"));
    page.update(&mut None);
    assert!(page.needs_frame(), "a running transition keeps frames coming");
    page.started -= Duration::from_secs(2);
    page.update(&mut None);
    assert!(!page.needs_frame(), "the final transition frame can go to sleep");
    page.input(Input::Redraw);
    assert!(page.needs_frame());
}

/// The page as a document of the test's own draws it after the same changes: the mirror must match.
fn check(mirror: &Mirror, reference: &mut Document) {
    let viewport = Viewport {
        width: SIZE.0 as f32 / SCALE,
        height: SIZE.1 as f32 / SCALE,
        auto_height: true,
    };
    reference.update(viewport);
    let want = reference.current().unwrap().display_list.scaled(SCALE);
    let mut have = mirror.list.clone();
    // The page's clock runs from when the thread started; nothing here animates.
    have.time = want.time;
    assert!(have == want, "the mirror isn't the page's display list");
}

#[test]
fn the_page_thread_sends_what_changed_in_each_frame() {
    let mut pipe = Pipeline::start();
    let mut reference = Document::from_html("page.html", PAGE);

    let (full, view) = pipe.frame();
    assert!(full, "the first frame is the whole list");
    assert_eq!(view, (SIZE, (0.0, 0.0)));
    check(&pipe.mirror, &mut reference);
    assert!(pipe.unchanged(), "nothing changed, so the next frame is empty");

    // The pointer moves onto the second card: a hover color, so a patch.
    let b = reference.element_by_id("b").unwrap();
    let at = reference.element_rect(b).unwrap();
    pipe.send(Input::Cursor(Some(((at.x + 4.0) * SCALE, (at.y + 4.0) * SCALE))));
    let (full, _) = pipe.changed(view);
    assert!(!full, "a hover color patches");
    reference.set_hovered(User::FIRST, Some(b));
    check(&pipe.mirror, &mut reference);

    // Modifiers alone change nothing on the page.
    pipe.send(Input::Modifiers(ModifiersState::SHIFT));
    assert!(pipe.unchanged(), "a modifier key draws nothing");

    // The system asks for the window again (it was uncovered, say): a frame with nothing in it, to present.
    pipe.send(Input::Redraw);
    let (full, _) = pipe.frame();
    assert!(!full, "nothing changed, so nothing is uploaded");
    check(&pipe.mirror, &mut reference);

    // The wheel scrolls the page: the view moves, and the pointer, still where it was on the window, is over
    // whatever scrolled under it.
    pipe.send(Input::Wheel(MouseScrollDelta::LineDelta(0.0, -2.0)));
    let (_, view) = pipe.changed(view);
    assert_eq!(view, (SIZE, (0.0, (2.0 * LINE * SCALE).round())));
    let under = reference.hit_test(at.x + 4.0, at.y + 4.0 + 2.0 * LINE);
    reference.set_hovered(User::FIRST, under);
    check(&pipe.mirror, &mut reference);

    // A bigger window: a new layout at the new size, the same list or not, and the view follows.
    let bigger = (640, 300);
    pipe.send(Input::Resized {
        size: bigger,
        scale: SCALE,
        density: ScreenDensity::UNKNOWN,
    });
    let (_, view) = pipe.changed(view);
    assert_eq!(view.0, bigger);

    // Escape with no field to leave closes the window: the page's thread ends.
    pipe.send(Input::Key {
        key: "Escape".to_owned(),
        code: "Escape".to_owned(),
        text: None,
        down: true,
        repeat: false,
    });
    pipe.thread.join().unwrap();
}

#[test]
fn the_page_thread_waits_for_the_render_thread() {
    let mut pipe = Pipeline::start();
    // Two frames in flight and none handed back: the page's thread waits rather than queue more.
    let first = pipe.frames.recv_timeout(Duration::from_secs(20)).expect("a frame");
    for y in [10.0, 200.0, 400.0] {
        pipe.send(Input::Cursor(Some((20.0, y))));
    }
    let second = pipe
        .frames
        .recv_timeout(Duration::from_secs(20))
        .expect("a second frame");
    assert!(pipe.quiet(), "no third frame before a delta comes back");
    // The render thread takes both in, in order, and hands them back: the page sends what's still changed.
    pipe.mirror.apply(&first.delta);
    pipe.mirror.apply(&second.delta);
    pipe.inbox.send(ToPage::Spare(first)).unwrap();
    pipe.inbox.send(ToPage::Spare(second)).unwrap();
    pipe.inbox.send(ToPage::Close).unwrap();
    pipe.thread.join().unwrap();
}

#[test]
fn host_options_preserve_or_explicitly_override_document_media_preferences() {
    let preferences = MediaPreferences {
        color_scheme: crate::document::ColorScheme::Dark,
        reduced_motion: true,
        ..MediaPreferences::default()
    };
    let mut doc = Document::new();
    doc.set_media_preferences(preferences);
    configure(&mut doc, &Options::default());
    assert_eq!(doc.media_preferences(), preferences);
    configure(
        &mut doc,
        &Options {
            media_preferences: Some(MediaPreferences::default()),
            ..Options::default()
        },
    );
    assert_eq!(doc.media_preferences(), MediaPreferences::default());
    let mut replacement = Document::new();
    configure(&mut replacement, &Options::default());
    doc.set_media_preferences(preferences);
    replacement.keep_state_from(&doc);
    assert_eq!(replacement.media_preferences(), preferences);
}

#[test]
fn window_media_resolution_uses_scale_or_an_explicit_override() {
    let mut page = Page::new(
        PathBuf::from("no-such-page"),
        Options::default(),
        Document::from_html(
            "scale.html",
            "<style>#c {width:10px;height:10px} @media (resolution >= 2x) {#c {width:40px}}</style><div id='c'></div>",
        ),
    );
    let c = page.doc.element_by_id("c").unwrap();
    let mut app = None;
    page.input(Input::Resized {
        size: (800, 600),
        scale: 2.0,
        density: ScreenDensity::UNKNOWN,
    });
    page.update(&mut app);
    assert_eq!(page.doc.media_resolution().value(), 2.0);
    assert_eq!(page.doc.element_rect(c).unwrap().w, 40.0);
    page.options.media_resolution = Some(MediaResolution::default());
    page.update(&mut app);
    assert_eq!(page.doc.media_resolution().value(), 1.0);
    assert_eq!(page.doc.element_rect(c).unwrap().w, 10.0);
    let input = MediaInput {
        any_fine: true,
        ..MediaInput::default()
    };
    configure(
        &mut page.doc,
        &Options {
            media_input: Some(input),
            ..Options::default()
        },
    );
    assert_eq!(page.doc.media_input(), input);
}

/// A runtime for `text/x-show`: each block's text becomes the text of `#out`, and `src` files reload it.
#[cfg(feature = "script")]
struct Show;

#[cfg(feature = "script")]
impl crate::script::Runtime for Show {
    fn load(
        &mut self,
        cx: &mut crate::script::Cx<'_>,
        block: &crate::script::Block,
    ) -> Result<(), crate::script::ScriptError> {
        let out = cx.doc.element_by_id("out").expect("#out");
        cx.doc.set_text(out, block.text.trim());
        Ok(())
    }
}

#[cfg(feature = "script")]
fn shown(page: &Page) -> String {
    let out = page.doc.element_by_id("out").unwrap();
    page.doc
        .tree()
        .descendants(out)
        .filter_map(|n| page.doc.tree().get(n)?.text())
        .collect()
}

#[cfg(feature = "script")]
#[test]
fn a_window_runs_its_pages_scripts_and_reloads_their_files() {
    let dir = std::env::temp_dir().join(format!("ruin-window-scripts-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let html = dir.join("hud.html");
    let code = dir.join("hud.show");
    std::fs::write(&html, "<p id=out>-</p><script type=text/x-show src=hud.show></script>").unwrap();
    std::fs::write(&code, "first").unwrap();
    let options = Options {
        scripts: Some(ScriptSetup::new(|s| s.register(&["text/x-show"], Show))),
        ..Options::default()
    };
    let mut page = Page::new(html.clone(), options, Document::open(&html).unwrap());
    page.size = SIZE;
    page.update(&mut None);
    assert_eq!(shown(&page), "first");
    assert!(page.needs_poll(), "the script's file is watched");

    std::fs::write(&code, "second").unwrap();
    let later = SystemTime::now() + Duration::from_secs(5);
    std::fs::File::options()
        .write(true)
        .open(&code)
        .unwrap()
        .set_modified(later)
        .unwrap();
    page.poll_files();
    page.update(&mut None);
    assert_eq!(shown(&page), "second");
    std::fs::remove_dir_all(&dir).ok();
}
