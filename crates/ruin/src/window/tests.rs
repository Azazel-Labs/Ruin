//! The page's thread, driven as the window's thread drives it, with a mirror standing in for the render thread.

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::JoinHandle;

use crate::document::{Contrast, Mirror};

use winit::event::MouseScrollDelta;

use super::*;
use crate::window::gfx::View;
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
            page_thread(page, &page_inbox, &|frame| send.send(frame).is_ok(), &|_| {});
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

/// A page whose only motion is an animated picture sleeps between its frames, and for good once it's scrolled away.
#[test]
fn a_window_sleeps_between_the_frames_of_a_picture() {
    let gif = include_bytes!("../../tests/gpu/smoke/film.gif");
    let mut page = Page::new(
        PathBuf::from("film.html"),
        Options {
            event_driven: true,
            ..Options::default()
        },
        Document::from_html("film.html", "<img src='film.gif'>"),
    );
    page.doc.load_image("film.gif", gif).unwrap();
    page.watched.clear();
    page.size = SIZE;
    page.update(&mut None);
    page.redraw = false;
    // Its first frame lasts half a second.
    assert!(!page.needs_frame());
    let due = page.picture_due().unwrap();
    assert!(due > Duration::ZERO && due <= Duration::from_millis(500), "{due:?}");
    page.started -= Duration::from_millis(500);
    assert!(page.needs_frame());
    page.update(&mut None);
    // The second is its last, and stays.
    assert!(!page.needs_frame());
    assert_eq!(page.picture_due(), None);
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

    // The window's close button: the page's thread ends.
    pipe.send(Input::CloseRequested);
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
        color_scheme: ColorScheme::Dark,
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
fn a_page_with_the_native_style_follows_the_systems_light_or_dark() {
    let native = "<link rel='stylesheet' href='ruin:native'><p>Hi</p>";
    let page = |html: &str, options: Options| {
        let mut doc = Document::from_html("page.html", html);
        doc.load_links_with(|href| Err(href.to_owned()));
        configure(&mut doc, &options);
        Page::new(PathBuf::from("no-such-page"), options, doc)
    };
    let told = |page: &mut Page, scheme| {
        page.input(Input::Scheme(scheme));
        page.update(&mut None);
        page.doc.media_preferences().color_scheme
    };
    let mut follows = page(native, Options::default());
    assert_eq!(told(&mut follows, ColorScheme::Dark), ColorScheme::Dark);
    assert_eq!(told(&mut follows, ColorScheme::Light), ColorScheme::Light);
    // Any other page stays as its host set it, until it takes the native style.
    let mut other = page("<p>Hi</p>", Options::default());
    assert_eq!(told(&mut other, ColorScheme::Dark), ColorScheme::Light);
    other.doc.use_native_style();
    other.update(&mut None);
    assert_eq!(other.doc.media_preferences().color_scheme, ColorScheme::Dark);
    // The options' own preferences and platform win.
    let mut fixed = page(
        native,
        Options {
            media_preferences: Some(MediaPreferences::default()),
            platform: Some(Platform::Ios),
            ..Options::default()
        },
    );
    assert_eq!(told(&mut fixed, ColorScheme::Dark), ColorScheme::Light);
    assert_eq!(fixed.doc.platform(), Some(Platform::Ios));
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

const APP_PAGE: &str = r#"<html><head><style>
    body { margin: 0 }
    canvas { display: block; width: 200px; height: 100px }
    button { display: block; width: 100px; height: 40px; margin: 0; padding: 0; border: 0 }
    input { display: block; width: 100px; height: 20px }
    .hud { position: absolute; top: 0; left: 0; width: 400px; height: 200px; pointer-events: none }
</style></head><body>
    <canvas id="view"></canvas>
    <button id="go">Go</button>
    <input id="field">
    <div class="hud">Score</div>
</body></html>"#;

/// What an app saw in its frames: every input, and what was held after the last.
#[derive(Default)]
struct Seen {
    input: Vec<AppInput>,
    held: Vec<String>,
    frames: usize,
}

/// A page running an app that records what it's given, laid out once; the app closes the window when it hears
/// a close request if `close_on_request`.
fn app_page(options: Options, close_on_request: bool) -> (Page, Option<FrameFn>, Arc<std::sync::Mutex<Seen>>) {
    let seen = Arc::new(std::sync::Mutex::new(Seen::default()));
    let mut page = Page::new(PathBuf::from("app"), options, Document::from_html("app.html", APP_PAGE));
    page.watched.clear();
    let kept = seen.clone();
    page.set_make(Some(Box::new(move |_, _| {
        Box::new(move |_, frame| {
            let mut seen = kept.lock().unwrap();
            seen.input.extend(frame.input().iter().cloned());
            seen.held = frame.held().map(str::to_owned).collect();
            seen.frames += 1;
            if close_on_request && frame.input().contains(&AppInput::CloseRequested) {
                frame.close();
            }
        })
    })));
    page.size = SIZE;
    let mut app = None;
    page.update(&mut app);
    (page, app, seen)
}

fn key(page: &mut Page, key: &str, code: &str, down: bool) {
    page.input(Input::Key {
        key: key.into(),
        code: code.into(),
        text: (down && key.chars().count() == 1).then(|| key.into()),
        down,
        repeat: false,
    });
}

/// The last input of a kind the app saw.
fn last(seen: &Seen, pick: impl Fn(&AppInput) -> bool) -> AppInput {
    seen.input.iter().rev().find(|i| pick(i)).cloned().expect("the input")
}

#[test]
fn an_app_hears_the_keys_the_page_did_not_take_and_what_is_held() {
    let (mut page, mut app, seen) = app_page(Options::default(), false);
    key(&mut page, "w", "KeyW", true);
    page.update(&mut app);
    {
        let seen = seen.lock().unwrap();
        assert!(
            matches!(last(&seen, |i| matches!(i, AppInput::Key { .. })), AppInput::Key { ref code, down: true, taken: false, .. } if code == "KeyW")
        );
        assert_eq!(seen.held, ["KeyW"]);
    }
    // Typed into a field, a key is the page's, and isn't held for the app.
    let field = page.doc.element_by_id("field").unwrap();
    page.doc
        .focus(User::FIRST, Some(field), crate::document::FocusFrom::Keyboard);
    key(&mut page, "a", "KeyA", true);
    page.update(&mut app);
    {
        let seen = seen.lock().unwrap();
        assert!(
            matches!(last(&seen, |i| matches!(i, AppInput::Key { .. })), AppInput::Key { ref code, taken: true, .. } if code == "KeyA")
        );
        assert_eq!(seen.held, ["KeyW"]);
    }
    assert_eq!(page.doc.value(field), Some("a"));
    // A release lets go whoever took the press; losing the keyboard lets go of everything.
    key(&mut page, "a", "KeyA", false);
    key(&mut page, "s", "KeyS", false);
    page.doc.focus(User::FIRST, None, crate::document::FocusFrom::Keyboard);
    key(&mut page, "d", "KeyD", true);
    page.update(&mut app);
    assert_eq!(seen.lock().unwrap().held, ["KeyW", "KeyD"]);
    page.input(Input::Blur);
    page.update(&mut app);
    let seen = seen.lock().unwrap();
    assert!(seen.held.is_empty());
    assert!(seen.input.contains(&AppInput::Focused(false)));
}

#[test]
fn the_pointer_over_a_canvas_or_through_a_hud_is_the_apps() {
    let (mut page, mut app, seen) = app_page(Options::default(), false);
    let view = page.doc.element_by_id("view");
    let go = page.doc.element_by_id("go");
    // Over the canvas, through the HUD with `pointer-events: none` over it.
    page.input(Input::Cursor(Some((50.0, 50.0))));
    page.input(Input::Button {
        button: Button::Primary,
        down: true,
    });
    // Dragged over the button and let go there: the release is the app's, as its press was.
    page.input(Input::Cursor(Some((50.0, 120.0))));
    page.input(Input::Button {
        button: Button::Primary,
        down: false,
    });
    // A click on the button is the page's.
    page.input(Input::Button {
        button: Button::Primary,
        down: true,
    });
    page.input(Input::Cursor(Some((50.0, 50.0))));
    page.input(Input::Button {
        button: Button::Primary,
        down: false,
    });
    page.input(Input::Cursor(None));
    page.update(&mut app);
    let seen = seen.lock().unwrap();
    let pointer: Vec<_> = seen
        .input
        .iter()
        .filter_map(|i| match i {
            AppInput::PointerMove { taken, .. } => Some(("move", *taken, None)),
            AppInput::Button {
                down, taken, target, ..
            } => Some((if *down { "down" } else { "up" }, *taken, Some(*target))),
            AppInput::PointerLeft => Some(("left", false, None)),
            _ => None,
        })
        .collect();
    assert_eq!(
        pointer,
        [
            ("move", false, None),
            ("down", false, Some(view)),
            ("move", false, None),
            ("up", false, Some(go)),
            ("down", true, Some(go)),
            // Dragged off the button while pressed on it: still the page's.
            ("move", true, None),
            ("up", true, Some(view)),
            ("left", false, None),
        ]
    );
}

#[test]
fn escape_and_the_close_button_close_the_window_as_the_options_say() {
    let (mut page, mut app, seen) = app_page(Options::default(), false);
    key(&mut page, "Escape", "Escape", true);
    page.update(&mut app);
    assert!(!page.exit, "an app has Escape");
    assert!(matches!(
        last(&seen.lock().unwrap(), |i| matches!(i, AppInput::Key { .. })),
        AppInput::Key { taken: false, .. }
    ));
    let options = Options {
        escape_closes: true,
        ..Options::default()
    };
    let (mut page, _, _) = app_page(options, false);
    key(&mut page, "Escape", "Escape", true);
    assert!(page.exit);

    // The close button closes the window, unless the app's asked first; then the app closes it.
    let (mut page, _, _) = app_page(Options::default(), false);
    page.input(Input::CloseRequested);
    assert!(page.exit);
    let asks = Options {
        confirm_close: true,
        ..Options::default()
    };
    let (mut page, mut app, seen) = app_page(asks.clone(), false);
    page.input(Input::CloseRequested);
    page.update(&mut app);
    assert!(!page.exit);
    assert!(seen.lock().unwrap().input.contains(&AppInput::CloseRequested));
    let (mut page, mut app, _) = app_page(asks, true);
    page.input(Input::CloseRequested);
    assert!(!page.exit);
    page.update(&mut app);
    assert!(page.exit);
}

#[test]
fn an_app_hears_the_mouse_move_resizes_and_wheels() {
    let (mut page, mut app, seen) = app_page(Options::default(), false);
    page.input(Input::Motion(3.0, -2.0));
    // Still taller than the page, so nothing scrolls.
    page.input(Input::Resized {
        size: (960, 720),
        scale: 2.0,
        density: ScreenDensity::UNKNOWN,
    });
    // (50, 50) on the page: over the canvas.
    page.input(Input::Cursor(Some((100.0, 100.0))));
    page.input(Input::Wheel(MouseScrollDelta::LineDelta(0.0, -1.0)));
    page.update(&mut app);
    let seen = seen.lock().unwrap();
    assert!(seen.input.contains(&AppInput::MouseMotion { dx: 3.0, dy: -2.0 }));
    assert!(seen.input.contains(&AppInput::Resized {
        width: 960,
        height: 720,
        scale: 2.0
    }));
    // Over the canvas, on a page with nothing to scroll.
    assert!(matches!(
        last(&seen, |i| matches!(i, AppInput::Wheel { .. })),
        AppInput::Wheel { taken: false, .. }
    ));
    // Without an app nothing's kept.
    let mut page = Page::new(
        PathBuf::from("page"),
        Options::default(),
        Document::from_html("page.html", PAGE),
    );
    page.input(Input::Motion(1.0, 1.0));
    assert!(page.app.input.is_empty());
}

#[test]
fn a_close_request_ends_the_page_thread() {
    let mut pipeline = Pipeline::start();
    pipeline.frame();
    pipeline.send(Input::CloseRequested);
    let deadline = Instant::now() + Duration::from_secs(20);
    while !pipeline.thread.is_finished() {
        assert!(Instant::now() < deadline, "the page's thread kept running");
        // Frames handed back keep it going until it reads the request.
        if let Ok(frame) = pipeline.frames.recv_timeout(Duration::from_millis(50)) {
            _ = pipeline.inbox.send(ToPage::Spare(frame));
        }
    }
}

/// A page whose style problems go away while it runs goes on: they're told as they come, not kept.
#[test]
fn a_page_may_lose_its_diagnostics() {
    let html = "<html><body><div id='d' style='width: var(--gone)'>x</div><p style='height: 1vh'></p></body></html>";
    let mut page = Page::new(
        PathBuf::from("told.html"),
        Options::default(),
        Document::from_html("told.html", html),
    );
    page.size = SIZE;
    page.update(&mut None);
    assert_eq!(page.printed, 1);
    let d = page.doc.element_by_id("d").unwrap();
    for (style, told) in [("width: 10px", 0), ("height: var(--gone)", 1)] {
        page.doc.set_attr(d, "style", Some(style));
        // A new size styles the whole page again, and tells only what's wrong now.
        page.size.1 += 100;
        page.update(&mut None);
        assert_eq!(page.printed, told, "{style}");
    }
}

/// A page's own bar keeps its place in the window as the page scrolls, at a scale that isn't whole too, and is pressed
/// where it's seen.
#[test]
fn a_fixed_bar_stays_put_as_the_page_scrolls() {
    let html = r#"<html><head><style>
        body { margin: 0; height: 2000px }
        input { position: fixed; left: 0; bottom: 0; width: 40px; height: 40px; margin: 0 }
    </style></head><body><input type="checkbox" id="c"></body></html>"#;
    let mut page = Page::new(
        PathBuf::from("bar.html"),
        Options::default(),
        Document::from_html("bar.html", html),
    );
    (page.size, page.scale) = (SIZE, SCALE);
    page.update(&mut None);
    let c = page.doc.element_by_id("c").unwrap();
    let top = |page: &Page| page.doc.drawn_rect(c).unwrap().y * SCALE - page.view().1.1;
    let at = top(&page);
    assert_eq!(at, SIZE.1 as f32 - 40.0 * SCALE);
    for dy in [33.3, 100.1, 5000.0, -70.7, 9000.0, -9000.0, 50.0] {
        page.wheel(MouseScrollDelta::PixelDelta((0.0, -dy).into()));
        page.update(&mut None);
        assert!((top(&page) - at).abs() < 0.01, "{dy}: {} for {at}", top(&page));
        assert!(page.doc.page_scroll().1 <= page.page_height);
    }
    let press = (20.0 * SCALE, at + 20.0 * SCALE);
    page.touch(1, TouchPhase::Started, press, None);
    page.update(&mut None);
    page.touch(1, TouchPhase::Ended, press, None);
    assert_eq!(page.doc.checked(c), Some(true));
}

/// A page flung to its end in the window stops there, rather than going on with nothing to scroll: a tap soon after is
/// a tap.
#[test]
fn a_page_flung_to_its_end_takes_the_next_tap() {
    let html = r#"<html><head><style>
        body { margin: 0 }
        div { height: 500px }
        input { display: block; width: 40px; height: 40px; margin: 0 }
    </style></head><body><div></div><input type="checkbox" id="c"></body></html>"#;
    let mut page = Page::new(
        PathBuf::from("fling.html"),
        Options::default(),
        Document::from_html("fling.html", html),
    );
    page.size = SIZE;
    page.update(&mut None);
    // The clock moves on without sleeping.
    let step = |page: &mut Page| {
        page.started -= Duration::from_millis(16);
        page.update(&mut None);
    };
    page.touch(1, TouchPhase::Started, (200.0, 280.0), None);
    for k in 1..=10 {
        step(&mut page);
        page.touch(1, TouchPhase::Moved, (200.0, 280.0 - 20.0 * k as f32), None);
    }
    page.touch(1, TouchPhase::Ended, (200.0, 80.0), None);
    assert!(page.doc.is_animating(), "it flings on");
    for _ in 0..20 {
        step(&mut page);
    }
    assert_eq!(page.scroll, page.page_height - SIZE.1 as f32);
    assert!(!page.doc.is_animating(), "and ends with the page");
    let c = page.doc.element_by_id("c").unwrap();
    let r = page.doc.element_rect(c).unwrap();
    let at = (r.x + 20.0, r.y + 20.0 - page.scroll);
    page.touch(2, TouchPhase::Started, at, None);
    step(&mut page);
    page.touch(2, TouchPhase::Ended, at, None);
    assert_eq!(page.doc.checked(c), Some(true));
}

#[test]
fn an_iphones_text_size_is_over_its_usual_one() {
    use crate::window::system::text_scale;
    assert_eq!(text_scale("UICTContentSizeCategoryL"), 1.0);
    assert_eq!(text_scale("UICTContentSizeCategoryXS"), 14.0 / 17.0);
    assert_eq!(text_scale("UICTContentSizeCategoryAccessibilityXXXL"), 53.0 / 17.0);
    assert_eq!(text_scale("_UICTContentSizeCategoryUnspecified"), 1.0);
}

#[test]
fn the_systems_bars_cover_what_its_content_rectangle_leaves_out() {
    use crate::window::system::covered;
    let inset = |top, right, bottom, left| EdgeInsets {
        top,
        right,
        bottom,
        left,
    };
    assert_eq!(covered((1080, 2400), (0, 63, 1080, 2337)), inset(63.0, 0.0, 63.0, 0.0));
    // On its side, with the camera's cutout on the left.
    assert_eq!(
        covered((2400, 1080), (128, 63, 2274, 1080)),
        inset(63.0, 126.0, 0.0, 128.0)
    );
    // Before the system says, and while the window is smaller than what it said last.
    assert_eq!(covered((1080, 2400), (0, 0, 0, 0)), EdgeInsets::default());
    assert_eq!(covered((1080, 1200), (0, 63, 1080, 2337)), inset(63.0, 0.0, 0.0, 0.0));
}

#[test]
fn the_page_hears_only_what_changed_about_the_system() {
    use crate::window::system::{Heard, Now};
    let kinds = |inputs: [Option<Input>; 5]| inputs.map(|i| i.is_some());
    let mut heard = Heard::default();
    let mut now = Now {
        size: (1080, 2400),
        scale: 2.625,
        covered: EdgeInsets::default(),
        scheme: Some(ColorScheme::Light),
        text_scale: 1.0,
        round: true,
        dimmed: false,
    };
    let density = ScreenDensity::UNKNOWN;
    assert_eq!(kinds(heard.changes(now, density)), [true, true, true, true, true]);
    assert_eq!(kinds(heard.changes(now, density)), [false, false, false, false, false]);
    now.scheme = Some(ColorScheme::Dark);
    assert_eq!(kinds(heard.changes(now, density)), [false, false, true, false, false]);
    now.covered.top = 63.0;
    assert_eq!(kinds(heard.changes(now, density)), [false, true, false, false, false]);
    now.size = (2400, 1080);
    assert_eq!(kinds(heard.changes(now, density)), [true, true, false, false, false]);
    now.text_scale = 1.3;
    assert_eq!(kinds(heard.changes(now, density)), [false, false, false, true, false]);
    now.dimmed = true;
    assert_eq!(kinds(heard.changes(now, density)), [false, false, false, false, true]);
}

#[test]
fn a_page_follows_the_users_settings() {
    use crate::document::SystemAccent;
    use crate::style::values::Color;
    use crate::window::settings::Settings;
    let page = |html: &str, options| Page::new(PathBuf::from("no-such-page"), options, Document::from_html("p", html));
    let native = "<link rel='stylesheet' href='ruin:native'><p>Hi</p>";
    let accent = SystemAccent::both(Color::from_hex(0x7a3b00));
    let now = Settings {
        accent: Some(accent),
        text_scale: Some(1.25),
        reduced_motion: Some(true),
        scheme: Some(ColorScheme::Dark),
        more_contrast: Some(true),
    };
    for (html, options, still) in [
        (native, Options::default(), true),
        ("<p>Hi</p>", Options::default(), false),
        (
            native,
            Options {
                media_preferences: Some(MediaPreferences::default()),
                ..Options::default()
            },
            false,
        ),
    ] {
        let mut page = page(html, options);
        page.doc.load_links_with(|_| Err(String::new()));
        page.input(Input::Settings(now));
        page.follow_scheme();
        assert_eq!(page.doc.system_accent(), accent);
        assert_eq!(page.doc.env_variables().text_scale, 1.25);
        let follows = page.doc.media_preferences();
        assert_eq!(follows.reduced_motion, still, "{html}");
        assert_eq!(follows.color_scheme == ColorScheme::Dark, still, "{html}");
        assert_eq!(follows.contrast == Contrast::More, still, "{html}");
    }
    // A preview of another system keeps that system's accent.
    let mut other = page(native, Options::default());
    let platform = Platform::ALL.into_iter().find(|p| Some(*p) != Platform::here());
    other.doc.set_platform(platform);
    let usual = other.doc.system_accent();
    other.input(Input::Settings(now));
    assert_eq!(other.doc.system_accent(), usual);
}

#[cfg(windows)]
#[test]
fn windows_tells_its_settings_once_until_one_changes() {
    let watch = settings::Watch::new(|| ()).expect("every Windows Ruin runs on has them");
    let now = watch.news().expect("not read yet");
    assert!(now.accent.is_some());
    assert!(now.text_scale.is_some_and(|s| (1.0..=2.25).contains(&s)));
    assert!(now.reduced_motion.is_some());
    assert_eq!(watch.news(), None);
}

/// A Mac's are read as the window opens, and again once it's back in front.
#[cfg(target_os = "macos")]
#[test]
fn a_macs_settings_are_read_again_once_its_window_is_back() {
    let watch = settings::Watch::new(|| ()).expect("every Mac has them");
    let now = watch.news().expect("not read yet");
    assert!(now.accent.is_some() && now.reduced_motion.is_some());
    assert_eq!(watch.news(), None);
    watch.back();
    assert_eq!(watch.news(), Some(now));
}

#[cfg(target_os = "linux")]
#[test]
fn a_linux_desktop_with_no_accent_picked_has_the_usual_one() {
    use crate::document::SystemAccent;
    use crate::style::values::Color;
    use crate::window::settings::portal::accent;
    let picked = SystemAccent::both(Color::rgba(1.0, 0.5, 0.0, 1.0));
    assert_eq!(accent((1.0, 0.5, 0.0)), Some(picked));
    assert_eq!(accent((-1.0, -1.0, -1.0)), None);
}

#[test]
fn modifiers_are_told_from_their_keys() {
    let key = |key: &str, down| Input::Key {
        key: key.to_owned(),
        code: String::new(),
        text: None,
        down,
        repeat: false,
    };
    let mut held = ModifiersState::empty();
    for (input, now) in [
        (key("Control", true), Some(ModifiersState::CONTROL)),
        (key("Control", true), None),
        (key("a", true), None),
        (
            key("Shift", true),
            Some(ModifiersState::CONTROL | ModifiersState::SHIFT),
        ),
        (key("Control", false), Some(ModifiersState::SHIFT)),
        (Input::Blur, Some(ModifiersState::empty())),
        (Input::Blur, None),
    ] {
        assert_eq!(input.modifiers(held), now);
        held = now.unwrap_or(held);
    }
}

#[test]
fn a_tap_on_a_field_asks_for_the_keyboard_again() {
    let html = "<style>* { margin: 0 } input, p { display: block; width: 200px; height: 40px }</style><input><p>Hi</p>";
    let mut page = Page::new(
        PathBuf::from("no-such-page"),
        Options::default(),
        Document::from_html("page.html", html),
    );
    page.input(Input::Resized {
        size: SIZE,
        scale: 1.0,
        density: ScreenDensity::UNKNOWN,
    });
    page.update(&mut None);
    let mut touch = |from: (f32, f32), to: (f32, f32)| {
        for (phase, at) in [
            (TouchPhase::Started, from),
            (TouchPhase::Moved, to),
            (TouchPhase::Ended, to),
        ] {
            page.input(Input::Touch {
                id: 1,
                phase,
                at,
                force: None,
            });
        }
        std::mem::take(&mut page.tapped_field)
    };
    let field = (20.0, 20.0);
    assert!(touch(field, field));
    assert!(touch(field, field), "the one being typed into, too");
    assert!(!touch((20.0, 60.0), (20.0, 60.0)), "not a paragraph");
    assert!(!touch(field, (20.0, 90.0)), "nor a drag");
}

/// A Linux phone is a desktop as far as the window knows: what's typed comes from the keyboard on its screen once a
/// finger has pressed the page, until a mouse does.
#[cfg(target_os = "linux")]
#[test]
fn a_finger_means_a_keyboard_on_the_screen() {
    let html = "<style>* { margin: 0 } input { display: block; height: 40px }</style><input type=password>";
    let mut page = Page::new(
        PathBuf::from("no-such-page"),
        Options::default(),
        Document::from_html("page.html", html),
    );
    page.input(Input::Resized {
        size: SIZE,
        scale: 1.0,
        density: ScreenDensity::UNKNOWN,
    });
    page.update(&mut None);
    assert!(!page.types_on_glass());
    for phase in [TouchPhase::Started, TouchPhase::Ended] {
        page.input(Input::Touch {
            id: 1,
            phase,
            at: (20.0, 20.0),
            force: None,
        });
    }
    assert!(page.types_on_glass());
    assert!(page.wanted_ime().is_some_and(|ime| ime.on), "for a password, too");
    page.input(Input::Cursor(Some((20.0, 20.0))));
    page.input(Input::Button {
        button: Button::Primary,
        down: true,
    });
    assert!(!page.types_on_glass());
    assert!(
        page.wanted_ime().is_some_and(|ime| !ime.on),
        "typed with plain keys alone"
    );
}

/// A phone's keyboard makes the window shorter: the page scrolls the field over it, clear of the page's own bar.
#[test]
fn a_keyboard_doesnt_cover_the_field() {
    let html = "<html><head><style>html { scroll-padding-bottom: 40px } body { margin: 0; height: 900px }\
        input { position: absolute; top: 200px; height: 30px; margin: 0; padding: 0; border: 0 }</style></head>\
        <body><input id='f'><div style='position: fixed; top: 0'><input id='search' style='top: 0'></div></body></html>";
    let mut page = Page::new(
        PathBuf::from("no-such-page"),
        Options::default(),
        Document::from_html("page.html", html),
    );
    // The frame that sees to it, and the one that shows it.
    let settle = |page: &mut Page| {
        page.update(&mut None);
        page.keep_typing_in_sight();
        page.update(&mut None);
        page.scroll
    };
    let mut at = |height: u32, focus: bool| {
        page.input(Input::Resized {
            size: (SIZE.0, height),
            scale: 1.0,
            density: ScreenDensity::UNKNOWN,
        });
        let f = page.doc.element_by_id("f").unwrap();
        page.doc
            .focus(User::FIRST, focus.then_some(f), crate::document::FocusFrom::Pointer);
        settle(&mut page)
    };
    assert_eq!(at(400, true), 0.0, "it's in sight");
    assert_eq!(at(220, true), 200.0 + 30.0 + 8.0 + 40.0 - 220.0);
    assert_eq!(at(400, true), 58.0, "it stays once the keyboard's gone");
    assert_eq!(at(220, false), 58.0);
    page.scroll = 300.0;
    let f = page.doc.element_by_id("f");
    page.doc.focus(User::FIRST, f, crate::document::FocusFrom::Pointer);
    assert_eq!(settle(&mut page), 192.0, "from above, too");
    // Scrolled away from, it's left there.
    page.scroll = 500.0;
    assert_eq!(settle(&mut page), 500.0);
    // A keyboard may cover the window's end rather than shorten it.
    page.scroll = 0.0;
    page.input(Input::SafeArea(EdgeInsets {
        bottom: 100.0,
        ..EdgeInsets::default()
    }));
    assert_eq!(settle(&mut page), 200.0 + 30.0 + 8.0 + 100.0 - 220.0);
    // One in a bar that stays put scrolls nothing.
    page.scroll = 150.0;
    let search = page.doc.element_by_id("search");
    page.doc.focus(User::FIRST, search, crate::document::FocusFrom::Pointer);
    assert_eq!(settle(&mut page), 150.0);
}

#[test]
fn a_watchs_page_hears_that_its_screen_is_round_and_when_its_dimmed() {
    let html = "<style>p { width: 10px } @media (shape: round) { p { width: 20px } }
        @media (shape: round) and (update: slow) { p { width: 30px } }</style><p id=p>Hi</p>";
    let mut page = Page::new(
        PathBuf::from("no-such-page"),
        Options::default(),
        Document::from_html("page.html", html),
    );
    let mut width = |round, dimmed| {
        page.input(Input::Screen { round, dimmed });
        page.update(&mut None);
        let p = page.doc.element_by_id("p").unwrap();
        page.doc.element_rect(p).unwrap().w
    };
    assert_eq!(width(false, false), 10.0);
    assert_eq!(width(true, false), 20.0);
    assert_eq!(width(true, true), 30.0);
    assert_eq!(width(true, false), 20.0);
}

#[test]
fn a_watchs_crown_scrolls_the_list_in_the_middle_of_the_screen_or_else_the_page() {
    let page = |html: &str| {
        let mut page = Page::new(
            PathBuf::from("no-such-page"),
            Options::default(),
            Document::from_html("page.html", html),
        );
        page.set_make(Some(Box::new(|_, _| Box::new(|_, _| {}))));
        page.input(Input::Resized {
            size: (400, 400),
            scale: 2.0,
            density: ScreenDensity::UNKNOWN,
        });
        page.update(&mut None);
        page
    };
    let taken = |page: &Page| {
        matches!(
            page.app.input.last(),
            Some(AppInput::Wheel {
                dx: 0.0,
                taken: true,
                ..
            })
        )
    };
    let list = "<style>* { margin: 0 } #list { height: 200px; overflow: auto } #list div { height: 600px }</style>
        <div id=list><div></div></div>";
    let mut on_list = page(list);
    on_list.input(Input::Dial(64.0));
    let node = on_list.doc.element_by_id("list").unwrap();
    assert_eq!(on_list.doc.scroll_offset(node), (0.0, 64.0));
    assert_eq!(on_list.scroll, 0.0);
    assert!(taken(&on_list));
    let mut on_page = page("<style>* { margin: 0 } div { height: 600px }</style><div></div>");
    on_page.input(Input::Dial(64.0));
    assert_eq!(on_page.scroll, 64.0);
    assert!(taken(&on_page));
    // At the end nothing scrolls, and the turn is the app's to use.
    on_page.input(Input::Dial(-64.0));
    on_page.input(Input::Dial(-64.0));
    assert_eq!(on_page.scroll, 0.0);
    assert!(!taken(&on_page));
}

#[test]
fn a_cars_knob_goes_from_control_to_control_and_leaves_the_page() {
    let mut page = Page::new(
        PathBuf::from("no-such-page"),
        Options::default(),
        Document::from_html("page.html", "<button id=a>A</button><button id=b>B</button>"),
    );
    page.update(&mut None);
    let at = |page: &Page, id: &str| page.doc.focused(User::FIRST) == page.doc.element_by_id(id);
    let press = |page: &mut Page, key: &str| {
        for down in [true, false] {
            page.input(Input::Key {
                key: key.to_owned(),
                code: key.to_owned(),
                text: None,
                down,
                repeat: false,
            });
        }
    };
    press(&mut page, "Tab");
    assert!(at(&page, "a"));
    press(&mut page, "Tab");
    assert!(at(&page, "b"));
    page.input(Input::Unfocus);
    assert_eq!(page.doc.focused(User::FIRST), None);
}

#[test]
fn the_page_hears_the_users_text_size() {
    let mut page = Page::new(
        PathBuf::from("no-such-page"),
        Options::default(),
        Document::from_html(
            "page.html",
            "<p id=p style='width: calc(100px * env(preferred-text-scale))'>Hi</p>",
        ),
    );
    let mut width = |scale| {
        page.input(Input::TextScale(scale));
        page.update(&mut None);
        let p = page.doc.element_by_id("p").unwrap();
        page.doc.element_rect(p).unwrap().w
    };
    assert_eq!(width(1.0), 100.0);
    assert_eq!(width(1.5), 150.0);
    // The safe area comes separately, and leaves it alone.
    page.input(Input::SafeArea(EdgeInsets::default()));
    page.update(&mut None);
    assert_eq!(page.doc.env_variables().text_scale, 1.5);
}

#[test]
fn the_page_keeps_clear_of_the_systems_bars() {
    let html = "<style>div { padding-top: env(safe-area-inset-top) } p { margin: 0 }</style><div><p id=p>Hi</p></div>";
    let mut page = Page::new(
        PathBuf::from("no-such-page"),
        Options::default(),
        Document::from_html("page.html", html),
    );
    let mut top = |scale, covered| {
        page.input(Input::Resized {
            size: SIZE,
            scale,
            density: ScreenDensity::UNKNOWN,
        });
        page.input(Input::SafeArea(EdgeInsets {
            top: covered,
            ..EdgeInsets::default()
        }));
        page.update(&mut None);
        let p = page.doc.element_by_id("p").unwrap();
        page.doc.element_rect(p).unwrap().y
    };
    // Device pixels from the system, CSS pixels on the page.
    assert_eq!(top(2.0, 60.0), 30.0);
    assert_eq!(top(3.0, 60.0), 20.0);
    assert_eq!(top(3.0, 0.0), 0.0);
}

/// A window's page that's taller than it has a scrollbar along the window's edge, which the mouse drags.
#[test]
fn a_windows_page_scrolls_by_its_scrollbar() {
    let options = Options::default();
    let mut doc = Document::from_html("tall.html", "<div style='height: 2000px'></div>");
    configure(&mut doc, &options);
    let mut page = Page::new(PathBuf::from("tall.html"), options, doc);
    (page.size, page.scale) = (SIZE, SCALE);
    page.update(&mut None);
    let (x, range) = (SIZE.0 as f32 - 6.0 * SCALE, page.page_height - page.height());
    page.input(Input::Cursor(Some((x, 6.0 * SCALE))));
    page.input(Input::Button {
        button: Button::Primary,
        down: true,
    });
    // Down past the window's end, and back up.
    for (y, to) in [(SIZE.1 as f32 + 50.0, range), (0.0, 0.0)] {
        page.input(Input::Cursor(Some((x, y))));
        page.update(&mut None);
        assert!((page.scroll - to).abs() < 1.0, "{} for {to}", page.scroll);
    }
    page.input(Input::Button {
        button: Button::Primary,
        down: false,
    });
    page.input(Input::Cursor(Some((x, 50.0))));
    page.update(&mut None);
    assert_eq!(page.scroll, 0.0, "let go of");
}

/// Touch controls on the page are a gamepad to the app: told in order, held, and let go with the finger or the window.
#[test]
fn touch_controls_come_as_a_gamepads_news() {
    use crate::document::{PadAxis, PadButton};
    let html = r#"<html><head><style>
        body { margin: 0 }
        div { position: absolute; top: 0; width: 100px; height: 100px }
    </style></head><body>
        <div id="a" touch-control="left-stick" touch-dead-zone="0"></div>
        <div style="left: 150px" touch-control="south"></div></body></html>"#;
    let mut page = Page::new(
        PathBuf::from("touch.html"),
        Options::default(),
        Document::from_html("touch.html", html),
    );
    (page.size, page.scale) = (SIZE, SCALE);
    type Now = (Vec<AppInput>, bool, f32);
    let now = Arc::new(std::sync::Mutex::new(Now::default()));
    let app = now.clone();
    page.app.on = true;
    let mut app: Option<FrameFn> = Some(Box::new(move |_, frame| {
        let pad = frame.is_pad_down(User::FIRST, PadButton::South);
        let news = frame.input().iter().filter(|i| !matches!(i, AppInput::Touch { .. }));
        *app.lock().unwrap() = (
            news.cloned().collect(),
            pad,
            frame.pad_axis(User::FIRST, PadAxis::LeftX),
        );
    }));
    page.update(&mut app);
    let at = |x: f32, y: f32| (x * SCALE, y * SCALE);
    let south = |down| AppInput::PadButton {
        user: User::FIRST,
        button: PadButton::South,
        down,
        taken: false,
    };
    page.touch(1, TouchPhase::Started, at(50.0, 50.0), None);
    page.touch(1, TouchPhase::Moved, at(100.0, 50.0), None);
    page.touch(2, TouchPhase::Started, at(200.0, 50.0), None);
    page.update(&mut app);
    let axis = |value| AppInput::PadAxis {
        user: User::FIRST,
        axis: PadAxis::LeftX,
        value,
        taken: false,
    };
    assert_eq!(*now.lock().unwrap(), (vec![axis(1.0), south(true)], true, 1.0));
    // A tap between two frames is told of whole.
    page.touch(2, TouchPhase::Ended, at(200.0, 50.0), None);
    page.touch(2, TouchPhase::Started, at(200.0, 50.0), None);
    page.touch(2, TouchPhase::Ended, at(200.0, 50.0), None);
    page.update(&mut app);
    let tap = vec![south(false), south(true), south(false)];
    assert_eq!(*now.lock().unwrap(), (tap, false, 1.0));
    // A control that's gone lets go with no input: the app hears of it in the frame after.
    let a = page.doc.element_by_id("a").unwrap();
    page.doc.set_attr(a, "disabled", Some(""));
    page.update(&mut app);
    page.update(&mut app);
    assert_eq!(*now.lock().unwrap(), (vec![axis(0.0)], false, 0.0));
}

/// A page's own title bar: what it's pressed for goes to the window, and neither the page nor its app hears of it.
#[test]
fn a_title_bar_the_page_draws_moves_the_window() {
    use title_bar::Asked;
    let html = "<style>html, body { margin: 0 } #bar { height: 40px; window-drag: move }
        button { width: 40px; height: 40px; window-drag: none }</style>
        <div id='bar'><button id='close'>X</button></div><button id='under'>Under</button>";
    let mut page = Page::new(
        PathBuf::from("bar.html"),
        Options::default(),
        Document::from_html("bar.html", html),
    );
    page.watched.clear();
    page.doc.set_event_log(true);
    page.app.on = true;
    (page.size, page.scale) = (SIZE, SCALE);
    page.update(&mut None);
    let button = |page: &mut Page, button, down| page.input(Input::Button { button, down });
    let at = |page: &mut Page, x: f32, y: f32| page.input(Input::Cursor(Some((x * SCALE, y * SCALE))));
    let heard = |page: &mut Page| {
        let presses = |i: &AppInput| matches!(i, AppInput::Button { .. });
        let n = page.app.input.iter().filter(|i| presses(i)).count();
        page.app.input.clear();
        n
    };
    let asked = |page: &mut Page| std::mem::take(&mut page.title_bar.asked);
    let click = |page: &mut Page| {
        button(page, Button::Primary, true);
        button(page, Button::Primary, false);
    };
    // Pressed, it drags the window once the mouse has moved off the place, once a press.
    at(&mut page, 200.0, 20.0);
    button(&mut page, Button::Primary, true);
    at(&mut page, 202.0, 21.0);
    assert_eq!(asked(&mut page), []);
    at(&mut page, 210.0, 21.0);
    at(&mut page, 230.0, 21.0);
    button(&mut page, Button::Primary, false);
    at(&mut page, 250.0, 21.0);
    assert_eq!(asked(&mut page), [Asked::Drag]);
    // A click right after that isn't a double click with it, and does nothing. Two are, and a third starts over.
    at(&mut page, 200.0, 20.0);
    click(&mut page);
    assert_eq!(asked(&mut page), []);
    click(&mut page);
    click(&mut page);
    assert_eq!(asked(&mut page), [Asked::Maximize]);
    // Elsewhere on it, or later, it isn't one.
    at(&mut page, 260.0, 20.0);
    click(&mut page);
    page.started -= Duration::from_secs(2);
    click(&mut page);
    assert_eq!(asked(&mut page), []);
    // The menu opens as the right button's let go.
    button(&mut page, Button::Secondary, true);
    assert_eq!(asked(&mut page), []);
    button(&mut page, Button::Secondary, false);
    assert_eq!(asked(&mut page), [Asked::Menu(260.0 * SCALE, 20.0 * SCALE)]);
    assert_eq!(heard(&mut page), 0);
    // A drag whose release never came leaves the next click elsewhere whole.
    page.started -= Duration::from_secs(2);
    button(&mut page, Button::Primary, true);
    at(&mut page, 200.0, 20.0);
    assert_eq!(asked(&mut page), [Asked::Drag]);
    // Its button is the page's, and so is a press that began on the page and is let go on the bar.
    at(&mut page, 20.0, 20.0);
    button(&mut page, Button::Primary, true);
    button(&mut page, Button::Primary, false);
    let close = page.doc.element_by_id("close").unwrap();
    let clicked =
        |e: &crate::document::Event| e.node == close && matches!(e.kind, crate::document::EventKind::Activated);
    assert!(page.doc.events().iter().any(clicked));
    at(&mut page, 20.0, 60.0);
    button(&mut page, Button::Primary, true);
    at(&mut page, 200.0, 20.0);
    button(&mut page, Button::Primary, false);
    assert_eq!((asked(&mut page), heard(&mut page)), (vec![], 4));
}

/// A phone's window system has a pointer though no mouse is plugged in: it lights up nothing until it moves.
#[cfg(target_os = "linux")]
#[test]
fn a_mouse_nobody_moves_hovers_nothing_after_a_finger() {
    let html = "<style>* { margin: 0 } p { height: 40px } p:hover { color: red }</style><p id=one>One</p>";
    let mut page = Page::new(
        PathBuf::from("no-such-page"),
        Options::default(),
        Document::from_html("page.html", html),
    );
    page.input(Input::Resized {
        size: SIZE,
        scale: 1.0,
        density: ScreenDensity::UNKNOWN,
    });
    page.update(&mut None);
    let p = page.doc.element_by_id("one").unwrap();
    let lit = |page: &Page| page.doc.hovered(User::FIRST) == Some(p);
    let tap = |page: &mut Page| {
        for phase in [TouchPhase::Started, TouchPhase::Ended] {
            page.input(Input::Touch {
                id: 1,
                phase,
                at: (20.0, 80.0),
                force: None,
            });
        }
    };
    page.input(Input::Cursor(Some((20.0, 20.0))));
    assert!(lit(&page), "a desktop's mouse hovers what opens under it");
    tap(&mut page);
    assert!(!lit(&page), "a finger takes the mouse's hover away");
    page.input(Input::Cursor(Some((20.0, 20.0))));
    page.input(Input::Cursor(None));
    page.input(Input::Cursor(Some((20.0, 20.0))));
    assert!(!lit(&page), "told of again where it lies, it hasn't moved");
    page.input(Input::Cursor(Some((21.0, 20.0))));
    assert!(lit(&page), "moved, it hovers again");
}
