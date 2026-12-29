use super::*;
use crate::document::Mirror;

fn page(options: Options) -> Page {
    let mut page = Page::new(
        PathBuf::from("game.html"),
        options,
        Document::from_html(
            "game.html",
            "<html><head><style>body {margin:0} button {width:120px;height:60px}</style></head>\
             <body><button id='target'>Target</button></body></html>",
        ),
    );
    page.watched.clear();
    page.doc.set_event_log(true);
    page.input(Input::Resized {
        size: (1200, 800),
        scale: 1.5,
        density: ScreenDensity::UNKNOWN,
    });
    page.update(&mut None);
    page
}

/// A frame as the window's thread makes one: the page's update, then the overlay's part, into `mirror`.
fn frame(page: &mut Page, app: &mut Option<FrameFn>, out: &mut OverlayFrame, mirror: &mut Mirror) {
    let damage = page.update(app);
    page.record_perf(out);
    page.doc.give_back_damage(damage);
    if out.visible {
        if out.fresh {
            *mirror = Mirror::new();
        }
        mirror.apply(&out.delta);
    }
}

fn key(page: &mut Page, key: &str, down: bool, repeat: bool) {
    page.input(Input::Key {
        key: key.into(),
        code: key.into(),
        text: None,
        down,
        repeat,
    });
}

/// The center of the overlay's element `id`, in window pixels.
fn at(page: &Page, id: &str) -> (f32, f32) {
    let doc = page.app.perf.overlay.document().unwrap();
    let r = doc.element_rect(doc.element_by_id(id).unwrap()).unwrap();
    ((r.x + r.w / 2.0) * page.scale, (r.y + r.h / 2.0) * page.scale)
}

fn click(page: &mut Page, (x, y): (f32, f32)) {
    page.input(Input::Cursor(Some((x, y))));
    for down in [true, false] {
        page.input(Input::Button {
            button: Button::Primary,
            down,
        });
    }
}

#[test]
fn the_overlay_starts_hidden_and_its_frames_match_a_fresh_one_when_shown() {
    let mut page = page(Options::default());
    let (mut out, mut mirror) = (OverlayFrame::default(), Mirror::new());
    frame(&mut page, &mut None, &mut out, &mut mirror);
    assert!(!out.visible, "hidden by default");
    assert!(!page.app.perf.overlay.takes_input(), "and it takes no input");

    let mut page = self::page(Options {
        perf_overlay: true,
        ..Options::default()
    });
    for i in 0..6 {
        frame(&mut page, &mut None, &mut out, &mut mirror);
        assert!(out.visible);
        assert_eq!(out.fresh, i == 0, "only its first frame is a new document");
        let doc = page.app.perf.overlay.document_mut().unwrap();
        let viewport = Viewport {
            width: 800.0,
            height: 800.0 / 1.5,
            auto_height: false,
        };
        let fresh = doc.frame(viewport).display_list.scaled(1.5);
        assert_eq!(
            mirror.list, fresh,
            "frame {i}: the overlay's delta differs from a fresh frame"
        );
    }
    assert!(page.app.perf.overlay.recorder().frames().len() >= 6);
}

#[test]
fn an_app_turns_it_on_and_its_hotkey_toggles_it() {
    let mut page = page(Options {
        perf_overlay_key: Some("F3".into()),
        ..Options::default()
    });
    let (mut out, mut mirror) = (OverlayFrame::default(), Mirror::new());
    let mut app: Option<FrameFn> = Some(Box::new(|_, frame| {
        if frame.time > 0.0 && !frame.perf_overlay().is_shown() && frame.perf_overlay().recorder().frames().is_empty() {
            frame.perf_overlay().set_shown(true);
        }
    }));
    frame(&mut page, &mut app, &mut out, &mut mirror);
    page.started -= Duration::from_millis(20);
    frame(&mut page, &mut app, &mut out, &mut mirror);
    assert!(out.visible, "the app showed it");
    // The hotkey hides it; the page hears neither the press nor its release.
    let typed = page.doc.events().len();
    key(&mut page, "F3", true, false);
    key(&mut page, "F3", false, false);
    assert_eq!(page.doc.events().len(), typed);
    frame(&mut page, &mut None, &mut out, &mut mirror);
    assert!(!out.visible && !page.app.perf.overlay.is_shown());
    key(&mut page, "F3", true, false);
    key(&mut page, "F3", false, false);
    assert!(page.app.perf.overlay.is_shown());
}

#[test]
fn its_buttons_take_clicks_and_the_page_keeps_the_rest() {
    let mut page = page(Options {
        perf_overlay: true,
        ..Options::default()
    });
    let (mut out, mut mirror) = (OverlayFrame::default(), Mirror::new());
    for _ in 0..3 {
        page.started -= Duration::from_millis(16);
        frame(&mut page, &mut None, &mut out, &mut mirror);
    }
    let freeze = at(&page, "freeze");
    click(&mut page, freeze);
    assert!(page.app.perf.overlay.is_frozen(), "the overlay took the click");
    frame(&mut page, &mut None, &mut out, &mut mirror);
    assert!(page.doc.focused(User::FIRST).is_none(), "the page didn't");
    // Past the overlay, the page has the pointer: the button there under it is pressed.
    click(&mut page, (1100.0, 700.0));
    assert!(page.app.perf.overlay.is_frozen());
}

#[test]
fn a_renderer_on_another_thread_marks_its_rebuilds_late() {
    let mut page = page(Options {
        perf_overlay: true,
        ..Options::default()
    });
    let (mut out, mut mirror) = (OverlayFrame::default(), Mirror::new());
    for _ in 0..3 {
        page.started -= Duration::from_millis(16);
        frame(&mut page, &mut None, &mut out, &mut mirror);
    }
    let last = page.doc.frame_history().last().unwrap().frame;
    let note = RenderNote {
        path: crate::render::RenderPath::Rebuilt.name(),
        fallback: Some(crate::render::RenderFallback::PageResized.name()),
        ..Default::default()
    };
    page.redraw = false;
    page.perf_rendered(last, note);
    assert!(page.redraw, "a rebuild it's told of is drawn");
    let overlay = &page.app.perf.overlay;
    let report = &overlay.recorder().frames().back().unwrap();
    assert!(report.rebuilt.is_some(), "the frame's report says it was built again");
}
