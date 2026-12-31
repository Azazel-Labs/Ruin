//! What an engine does with [`PageInspector`]: input first, the frame after, and the panel's document over the page's.
use super::*;
use crate::document::{Button, Damage, Pointer, Viewport};
use crate::render::{RenderFallback, RenderPath};

const VIEW: Viewport = Viewport {
    width: 900.0,
    height: 700.0,
    auto_height: false,
};

const PAGE: &str = r#"<html><head><style>body { margin: 0 } button { width: 100px; height: 32px }</style></head>
<body><button id=target>Target</button><p id=note>Note</p></body></html>"#;

/// A page a host draws itself, without a render core at hand.
struct Host {
    page: Document,
    inspector: PageInspector,
}

impl Host {
    fn new() -> Host {
        let mut host = Host {
            page: Document::from_html("hud.html", PAGE),
            inspector: PageInspector::default(),
        };
        host.frame();
        host
    }

    fn frame(&mut self) {
        let damage = self.page.update(VIEW);
        self.inspector
            .follow(&mut self.page, PageFrame::new(1.0).with_changed(damage != Damage::None));
        self.page.give_back_damage(damage);
        if let Some(doc) = self.inspector.document_mut() {
            doc.update(VIEW);
        }
    }

    fn key(&mut self, key: &str, code: &str, down: bool, chord: bool) -> bool {
        let event = if down {
            KeyEvent::down(key, code)
        } else {
            KeyEvent::up(key, code)
        };
        let event = event.with_mods(Modifiers::NONE.with_shift(chord).with_ctrl(chord));
        self.inspector.input(&mut self.page, Input::Key(event))
    }

    fn open(&mut self) {
        assert!(self.key("W", "KeyW", true, true));
        assert!(self.inspector.wants_input(), "its key is still down");
        assert!(self.key("W", "KeyW", false, false));
        self.frame();
    }

    /// Clicks at a place of the page. Returns whether the inspector took all of it.
    fn click(&mut self, x: f32, y: f32) -> bool {
        let pointer = Pointer::mouse(x, y);
        let button = Button::Primary;
        let taken = [
            Input::PointerMove(pointer),
            Input::PointerDown { pointer, button },
            Input::PointerUp { pointer, button },
        ]
        .map(|i| self.inspector.input(&mut self.page, i));
        !taken.contains(&false)
    }

    /// Clicks the panel's button that says `label`, and shows what came of it.
    fn press(&mut self, label: &str) {
        let doc = self.inspector.document().expect("it's open");
        let tree = doc.tree();
        let at = tree
            .descendants(tree.root())
            .filter(|&n| doc.selector(n).starts_with("button"))
            .find(|&n| {
                let text = tree.descendants(n).filter_map(|t| tree.get(t)?.text());
                text.collect::<String>().trim() == label
            })
            .and_then(|n| doc.element_rect(n))
            .unwrap_or_else(|| panic!("a {label} button"));
        assert!(at.w > 0.0 && at.h > 0.0, "{label} shows");
        assert!(self.click(at.x + at.w / 2.0, at.y + at.h / 2.0));
        self.frame();
    }
}

#[test]
fn an_engine_records_frames_and_captures_one() {
    let mut host = Host::new();
    host.open();
    assert!(host.click(10.0, 10.0), "it opens picking");
    host.frame();
    let target = host.page.element_by_id("target");
    assert_eq!(host.inspector.panel().unwrap().selected(), target);

    host.inspector.panel_mut().unwrap().show_section("Cost");
    host.frame();
    host.press("Record");
    let note = host.page.element_by_id("note").unwrap();
    for i in 0..5 {
        host.page.set_text(note, &format!("Note {i}"));
        host.frame();
    }
    host.press("Stop");
    let frames = host.inspector.panel().unwrap().recorder().frames().len();
    assert!(frames >= 5, "{frames} frames kept");
    assert!(host.inspector.panel().unwrap().cost_report().is_some());
    // Counting is for the frames that are looked at: recording asked for none, but what the section showed live.
    let panel = host.inspector.panel_mut().unwrap();
    let counted = |p: &InspectorPanel| p.recorder().frames().iter().filter(|f| f.counted()).count();
    let before = counted(panel);
    assert!(before < frames, "{before} of {frames} counted");
    let at = panel.recorder().frames().iter().position(|f| !f.counted()).unwrap();
    panel.reflector.show_recorded(Some(at));
    host.frame();
    let panel = host.inspector.panel_mut().unwrap();
    assert_eq!(counted(panel), before + 1);
    let shown = panel.reflector.recorded_frame().unwrap();
    assert!(shown.counted() && !shown.drawn);
    let labels = shown.elements.iter().filter_map(|e| e.element.as_ref());
    assert!(
        labels.map(|e| e.label.as_str()).any(|l| l == "button#target"),
        "{shown:?}"
    );
    assert_eq!(panel.cost_report(), panel.reflector.recorded_frame());
    panel.reflector.show_recorded(None);
    host.frame();

    host.inspector.panel_mut().unwrap().show_section("Draw");
    host.frame();
    assert!(host.inspector.panel().unwrap().capture().is_none());
    host.press("Capture frame");
    // The page stands still: its next updates are frames too.
    host.frame();
    host.frame();
    let capture = host.inspector.panel().unwrap().capture();
    assert!(
        capture.is_some_and(|c| !c.page.history.is_empty()),
        "a frame is captured"
    );
}

#[test]
fn a_renderer_on_another_thread_says_later_what_it_did() {
    let mut host = Host::new();
    host.open();
    let panel = host.inspector.panel_mut().unwrap();
    panel.show_section("Cost");
    panel.set_recording(true);
    host.frame();
    let frame = host.page.frame_history().last().unwrap().frame;
    let note = RenderNote {
        path: RenderPath::Rebuilt.name(),
        fallback: Some(RenderFallback::TransformZoomed.name()),
        ..Default::default()
    };
    assert!(host.inspector.note_render(&mut host.page, frame, note));
    assert_eq!(host.page.frame_history().last().unwrap().render, Some(note));
    let frames = host.inspector.panel().unwrap().recorder().frames();
    assert!(frames.back().unwrap().rebuilt.is_some(), "the recording says so too");
    assert!(!host.inspector.note_render(&mut host.page, frame + 1000, note));
}

#[test]
fn the_panel_s_close_button_and_the_host_close_it() {
    let mut host = Host::new();
    host.open();
    let first = host.inspector.generation();
    host.press("Close");
    assert!(!host.inspector.is_open());
    assert!(!host.click(10.0, 10.0), "the page has its input again");

    host.inspector.set_open(&mut host.page, true);
    host.frame();
    assert_ne!(host.inspector.generation(), first, "it's another document");
    assert!(host.inspector.has_pointer(), "it picks");
    host.inspector.set_open(&mut host.page, true);
    assert!(host.inspector.is_open(), "it was open already");
    host.inspector.set_open(&mut host.page, false);
    assert!(!host.inspector.is_open() && !host.inspector.wants_input());
}

#[test]
fn a_page_that_took_another_s_place_keeps_what_was_picked() {
    let mut host = Host::new();
    host.open();
    host.click(10.0, 10.0);
    host.frame();
    let mut page = Document::from_html("hud.html", &PAGE.replace("Target", "Other"));
    page.update(VIEW);
    host.inspector.replace_page(Some(&host.page), &mut page);
    host.page = page;
    host.frame();
    let target = host.page.element_by_id("target");
    assert_eq!(host.inspector.panel().unwrap().selected(), target);
    // One without that element has nothing picked.
    let mut page = Document::from_html("hud.html", "<body><p>Gone</p></body>");
    page.update(VIEW);
    host.inspector.replace_page(Some(&host.page), &mut page);
    assert_eq!(host.inspector.panel().unwrap().selected(), None);
}

/// The page's files are saved again and again while the inspector is open, often its CSS alone.
#[test]
fn a_page_that_took_another_s_place_keeps_the_rows_closed() {
    const MENU: &str = "<style>button { color: red }</style>
        <body><div id=menu><button id=play>Play</button><button>Quit</button></div><button id=note>Note</button></body>";
    let mut host = Host::new();
    host.page = Document::from_html("hud.html", MENU);
    host.open();
    let shown = |host: &Host| -> Vec<String> {
        let rows = host.inspector.panel().unwrap().reflector.rows();
        rows.into_iter().map(|l| l.label).collect()
    };
    let id = |host: &Host, id: &str| host.page.element_by_id(id).unwrap();
    let (menu, note) = (id(&host, "menu"), id(&host, "note"));
    host.page
        .focus(User::FIRST, Some(note), crate::document::FocusFrom::Script);
    let panel = host.inspector.panel_mut().unwrap();
    _ = panel.reflector.set_open(menu, false);
    _ = panel.reflector.set_follow_focus(true);
    host.frame();
    assert_eq!(
        host.inspector.panel().unwrap().selected(),
        Some(note),
        "it has the focus"
    );
    host.inspector.panel_mut().unwrap().select(Some(menu));
    host.frame();
    let closed = shown(&host);
    assert!(!closed.iter().any(|l| l.contains("Play")), "{closed:?}");

    let reload = |host: &mut Host, html: &str| {
        let mut page = Document::from_html("hud.html", html);
        page.keep_state_from(&host.page);
        host.inspector.replace_page(Some(&host.page), &mut page);
        host.page = page;
        host.frame();
    };
    // Twice, so that what's carried over is the new page's.
    for color in ["blue", "green"] {
        reload(&mut host, &MENU.replace("red", color));
        assert_eq!(shown(&host), closed, "{color}");
        assert_eq!(
            host.inspector.panel().unwrap().selected(),
            Some(id(&host, "menu")),
            "the focus was followed already"
        );
    }
    // Another kind of element in the row's place is open, and so is all of a page that isn't this one.
    reload(&mut host, &MENU.replace("div", "nav"));
    assert!(shown(&host).iter().any(|l| l.contains("Play")));
    let menu = id(&host, "menu");
    _ = host.inspector.panel_mut().unwrap().reflector.set_open(menu, false);
    let mut page = Document::from_html("hud.html", MENU);
    host.inspector.replace_page(None, &mut page);
    host.page = page;
    host.frame();
    assert!(shown(&host).iter().any(|l| l.contains("Play")));
}

/// Whoever goes through the outline with the arrow keys goes on where they were.
#[test]
fn a_page_that_took_another_s_place_leaves_the_keyboard_in_the_outline() {
    let mut host = Host::new();
    host.open();
    let overlay = host.inspector.document_mut().unwrap();
    let (_, row) = crate::reflector::tree::outline(overlay)
        .and_then(|_| crate::reflector::tree::row(overlay, 2))
        .unwrap();
    overlay.focus(User::FIRST, row, crate::document::FocusFrom::Keyboard);
    host.frame();
    let mut page = Document::from_html("hud.html", &PAGE.replace("100px", "120px"));
    host.inspector.replace_page(Some(&host.page), &mut page);
    host.page = page;
    host.frame();
    assert!(row.is_some());
    assert_eq!(host.inspector.document().unwrap().focused(User::FIRST), row);
}
