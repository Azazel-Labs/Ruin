use super::*;
use crate::document::{ElementState, EventKind, Mirror, RenderNote};

/// A page whose inspector docks in its window.
fn page() -> Page {
    page_with(Options {
        inspector_window: false,
        ..Options::default()
    })
}

pub(super) fn page_with(options: Options) -> Page {
    let mut page = Page::new(
        PathBuf::from("inspected.html"),
        options,
        Document::from_html(
            "inspected.html",
            "<html><head><style>body {margin:0} button {width:120px;height:60px}</style></head><body><button id='target'>Target</button></body></html>",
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

pub(super) fn key(page: &mut Page, key: &str, code: &str, down: bool, repeat: bool) {
    page.input(Input::Key {
        key: key.into(),
        code: code.into(),
        text: None,
        down,
        repeat,
    });
}

pub(super) fn toggle(page: &mut Page) {
    page.input(Input::Modifiers(ModifiersState::CONTROL | ModifiersState::SHIFT));
    key(page, "W", "KeyW", true, false);
    key(page, "W", "KeyW", false, false);
    page.input(Input::Modifiers(ModifiersState::empty()));
}

/// Escape: the inspector opens picking, and the first Escape stops it.
pub(super) fn stop_picking(page: &mut Page) {
    key(page, "Escape", "Escape", true, false);
    key(page, "Escape", "Escape", false, false);
    assert!(page.inspector.as_ref().is_some_and(|i| !i.panel.picking()));
}

pub(super) fn frame(page: &mut Page, out: &mut InspectorFrame, mirror: &mut Mirror) {
    let damage = page.update(&mut None);
    page.record_inspector(&damage, out);
    page.doc.give_back_damage(damage);
    if out.visible {
        if out.fresh {
            *mirror = Mirror::new();
        }
        mirror.apply(&out.delta);
    }
}

pub(super) fn click(page: &mut Page, x: f32, y: f32) {
    page.input(Input::Cursor(Some((x * page.scale, y * page.scale))));
    page.input(Input::Button {
        button: Button::Primary,
        down: true,
    });
    page.input(Input::Button {
        button: Button::Primary,
        down: false,
    });
}

#[test]
fn shortcut_is_latched_and_closing_does_not_close_the_app() {
    let mut page = page();
    let nodes = page.doc.tree().descendants(page.doc.tree().root()).count();
    page.input(Input::Modifiers(ModifiersState::CONTROL | ModifiersState::SHIFT));
    key(&mut page, "W", "KeyW", true, false);
    assert!(page.inspector.is_some());
    key(&mut page, "W", "KeyW", true, true);
    assert!(page.inspector.is_some());
    // The shortcut's release remains consumed after releasing the modifier keys first.
    page.input(Input::Modifiers(ModifiersState::empty()));
    key(&mut page, "w", "KeyW", false, false);
    assert_eq!(page.doc.tree().descendants(page.doc.tree().root()).count(), nodes);
    assert!(page.inspector.as_ref().unwrap().panel.picking(), "it opens picking");
    stop_picking(&mut page);
    key(&mut page, "Escape", "Escape", true, false);
    assert!(page.inspector.is_none());
    assert!(!page.exit);
    key(&mut page, "Escape", "Escape", true, true);
    assert!(
        !page.exit,
        "holding Escape must not close the application after closing the inspector"
    );
    key(&mut page, "Escape", "Escape", false, false);
    toggle(&mut page);
    assert!(page.inspector.is_some());
    toggle(&mut page);
    assert!(page.inspector.is_none());
    assert!(!page.exit);
}

/// The panel's Close button closes the inspector as the shortcut does, and its Float button floats the panel as a
/// window that keeps the page's input outside it.
#[test]
fn the_panel_floats_and_its_close_button_closes_it() {
    let mut page = page();
    toggle(&mut page);
    let mut packet = InspectorFrame::default();
    let mut mirror = Mirror::new();
    frame(&mut page, &mut packet, &mut mirror);
    let rect = |page: &Page, id: &str| {
        let doc = &page.inspector.as_ref().unwrap().doc;
        doc.element_rect(doc.element_by_id(id).unwrap()).unwrap()
    };
    stop_picking(&mut page);
    let float = rect(&page, "inspector-place");
    click(&mut page, float.x + float.w / 2.0, float.y + float.h / 2.0);
    frame(&mut page, &mut packet, &mut mirror);
    frame(&mut page, &mut packet, &mut mirror);
    let window = rect(&page, "inspector");
    assert!(
        matches!(page.inspector.as_ref().unwrap().panel.place(), PanelPlace::Floating(_)),
        "floating"
    );
    assert!(window.right() < 1200.0 / 1.5, "off the right edge: {window:?}");
    // Outside the window, the page takes the pointer.
    click(&mut page, 20.0, 20.0);
    assert!(page.doc.events().iter().any(|e| e.kind == EventKind::Activated));
    let close = rect(&page, "inspector-close");
    click(&mut page, close.x + close.w / 2.0, close.y + close.h / 2.0);
    frame(&mut page, &mut packet, &mut mirror);
    assert!(page.inspector.is_none(), "closed");
    assert!(!page.exit);
    frame(&mut page, &mut packet, &mut mirror);
    assert!(!packet.visible, "its scene is dropped");
}

#[test]
fn picking_is_isolated_and_overlay_deltas_survive_resize_close_and_reopen() {
    let mut page = page();
    toggle(&mut page);
    let mut packet = InspectorFrame::default();
    let mut mirror = Mirror::new();
    frame(&mut page, &mut packet, &mut mirror);
    assert!(packet.visible && packet.fresh && packet.delta.is_full());
    let i = page.inspector.as_ref().unwrap();
    let diagnostics = i.doc.diagnostics();
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    assert!(
        i.doc.current().unwrap().diagnostics.is_empty(),
        "{:?}",
        i.doc.current().unwrap().diagnostics
    );
    assert!(i.panel.picking(), "it opens picking");
    click(&mut page, 20.0, 20.0);
    let target = page.doc.element_by_id("target").unwrap();
    assert_eq!(page.inspector.as_ref().unwrap().panel.selected(), Some(target));
    assert!(!page.doc.events().iter().any(|e| e.kind == EventKind::Activated));
    frame(&mut page, &mut packet, &mut mirror);
    assert!(!packet.fresh);
    assert!(page.inspector.as_ref().unwrap().panel.highlight_rect().is_some());
    // Let the theme's button transitions finish; retiring a track can repaint its commands once.
    page.started -= Duration::from_secs(1);
    frame(&mut page, &mut packet, &mut mirror);
    frame(&mut page, &mut packet, &mut mirror);
    assert!(!packet.delta.is_full() && packet.delta.ranges().is_empty());
    page.input(Input::Resized {
        size: (1440, 900),
        scale: 2.0,
        density: ScreenDensity::UNKNOWN,
    });
    frame(&mut page, &mut packet, &mut mirror);
    assert!(packet.delta.is_full());
    assert_eq!(mirror.list.size, (1440.0, 900.0));
    toggle(&mut page);
    frame(&mut page, &mut packet, &mut mirror);
    assert!(!packet.visible);
    toggle(&mut page);
    frame(&mut page, &mut packet, &mut mirror);
    assert!(packet.visible && packet.fresh && packet.delta.is_full());
    assert_eq!(page.inspector.as_ref().unwrap().panel.selected(), None);
}

#[test]
fn inspector_frames_cross_the_page_thread_in_order() {
    use crate::window::pipeline::{ToPage, page_thread};
    use std::sync::mpsc;
    let (send, recv) = mpsc::channel();
    let (frames, drawn) = mpsc::channel();
    let thread = std::thread::spawn(move || page_thread(page(), &recv, &|f| frames.send(f).is_ok(), &|_| {}));
    send.send(ToPage::Input(Input::Modifiers(
        ModifiersState::CONTROL | ModifiersState::SHIFT,
    )))
    .unwrap();
    send.send(ToPage::Input(Input::Key {
        key: "W".into(),
        code: "KeyW".into(),
        text: None,
        down: true,
        repeat: false,
    }))
    .unwrap();
    let mut page_mirror = Mirror::new();
    let mut overlay = Mirror::new();
    let mut opened = false;
    for _ in 0..8 {
        let frame = drawn.recv_timeout(Duration::from_secs(20)).unwrap();
        page_mirror.apply(&frame.delta);
        if frame.inspector.visible {
            if !opened {
                assert!(frame.inspector.fresh && frame.inspector.delta.is_full());
            }
            overlay.apply(&frame.inspector.delta);
            opened = true;
        }
        send.send(ToPage::Spare(frame)).unwrap();
        if opened {
            break;
        }
    }
    assert!(opened);
    assert!(!overlay.list.cmds.is_empty());
    // It opens picking: the first Escape stops that, the second closes it.
    for down in [true, false, true] {
        send.send(ToPage::Input(Input::Key {
            key: "Escape".into(),
            code: "Escape".into(),
            text: None,
            down,
            repeat: false,
        }))
        .unwrap();
    }
    let mut closed = false;
    for _ in 0..8 {
        let frame = drawn.recv_timeout(Duration::from_secs(20)).unwrap();
        page_mirror.apply(&frame.delta);
        if frame.inspector.visible {
            overlay.apply(&frame.inspector.delta);
        } else {
            closed = true;
        }
        send.send(ToPage::Spare(frame)).unwrap();
        if closed {
            break;
        }
    }
    assert!(
        closed,
        "Escape closes only the inspector; the page thread keeps sending frames"
    );
    send.send(ToPage::Close).unwrap();
    thread.join().unwrap();
}

#[test]
fn pointer_presses_keep_their_owner_when_crossing_the_panel() {
    let mut page = page();
    toggle(&mut page);
    let mut packet = InspectorFrame::default();
    let mut mirror = Mirror::new();
    frame(&mut page, &mut packet, &mut mirror);
    let button = Button::Primary;
    for (from, to) in [((20.0, 20.0), (700.0, 40.0)), ((700.0, 40.0), (20.0, 20.0))] {
        page.input(Input::Cursor(Some((from.0 * page.scale, from.1 * page.scale))));
        page.input(Input::Button { button, down: true });
        page.input(Input::Cursor(Some((to.0 * page.scale, to.1 * page.scale))));
        page.input(Input::Button { button, down: false });
        assert!(!page.doc.events().iter().any(|e| e.kind == EventKind::Activated));
        assert!(page.doc.pointers(User::FIRST).all(|(_, down)| !down));
        let i = page.inspector.as_ref().unwrap();
        assert!(i.doc.pointers(User::FIRST).all(|(_, down)| !down));
    }
    // A release outside the native window still ends the inspector's captured press.
    page.input(Input::Cursor(Some((700.0 * page.scale, 40.0 * page.scale))));
    page.input(Input::Button { button, down: true });
    page.input(Input::Cursor(None));
    page.input(Input::Button { button, down: false });
    let i = page.inspector.as_ref().unwrap();
    assert!(i.doc.pointers(User::FIRST).all(|(_, down)| !down));
    click(&mut page, 20.0, 20.0);
    assert!(page.doc.events().iter().any(|e| e.kind == EventKind::Activated));
}

#[test]
#[cfg(feature = "window")]
fn inspector_gpu_deltas_match_fresh_frames_and_keep_the_page_visible() {
    use crate::gpu::{Renderer, headless_device, wgpu};
    let Some((device, queue)) = headless_device() else {
        assert!(
            std::env::var_os("RUIN_REQUIRE_GPU").is_none(),
            "inspector GPU validation requires an adapter"
        );
        return;
    };
    let page_renderer = Renderer::new(&device, wgpu::TextureFormat::Rgba8Unorm);
    let mut page = page();
    toggle(&mut page);
    let target = page.doc.element_by_id("target").unwrap();
    page.inspector.as_mut().unwrap().panel.select(Some(target));
    let mut packet = InspectorFrame::default();
    let mut mirror = Mirror::new();
    let mut slot = None;
    for step in 0..4 {
        if step == 1 {
            page.doc.set_attr(target, "style", Some("width:180px;background:#df5"));
            click(&mut page, 10.0, 10.0);
            let inspector = page.inspector.as_mut().unwrap();
            let tree = inspector.doc.tree();
            let cascade = tree
                .descendants(tree.root())
                .find(|&n| {
                    inspector.doc.selector(n).starts_with("button")
                        && tree
                            .descendants(n)
                            .filter_map(|n| tree.node(n).text())
                            .collect::<String>()
                            .contains("Cascade")
                })
                .unwrap();
            inspector
                .doc
                .focus(User::FIRST, Some(cascade), crate::document::FocusFrom::Script);
            inspector.doc.input(
                User::FIRST,
                crate::document::Input::Nav {
                    key: crate::document::Key::Enter,
                    down: true,
                    shift: false,
                },
            );
        }
        if step == 2 {
            let inspector = page.inspector.as_mut().unwrap();
            let tree = inspector.doc.tree();
            let field = tree
                .descendants(tree.root())
                .find(|&n| {
                    inspector.doc.selector(n).starts_with("input")
                        && tree
                            .ancestors(n)
                            .any(|a| inspector.doc.selector(a).contains("rf-cascade"))
                })
                .unwrap();
            inspector
                .doc
                .focus(User::FIRST, Some(field), crate::document::FocusFrom::Script);
            inspector.doc.input(User::FIRST, crate::document::Input::Text("color"));
        }
        if step == 3 {
            page.scroll = 12.0;
            page.inspector.as_mut().unwrap().replace_page(None, &mut page.doc);
        }
        frame(&mut page, &mut packet, &mut mirror);
        gpu::OverlayGpu::prepare(
            &mut slot,
            (&packet.delta, packet.visible, packet.fresh),
            (&device, &queue, &page_renderer),
            "ruin inspector",
        );
        let renderer = &mut slot.as_mut().unwrap().renderer;
        renderer.set_view(page.size, (0.0, 0.0));
        let drawn = renderer.capture(&device, &queue, page.size);
        let mut fresh = renderer.sibling();
        let expected = fresh.render_image(&device, &queue, &mirror.list, &mut mirror.glyphs);
        assert!(
            drawn.pixels == expected.pixels,
            "inspector delta differs from a fresh GPU scene at step {step}"
        );
        assert_eq!(
            drawn.pixels[(400 * 1200 + 100) * 4 + 3],
            0,
            "outside the inspector stays transparent"
        );
        assert_eq!(
            drawn.pixels[(750 * 1200 + 1100) * 4 + 3],
            255,
            "the panel has its own opaque background"
        );
        let i = page.inspector.as_mut().unwrap();
        let f = i.doc.current().unwrap().clone();
        let cpu = i.doc.render(&f, page.scale);
        let off = cpu
            .pixels
            .as_chunks::<4>()
            .0
            .iter()
            .zip(drawn.pixels.as_chunks::<4>().0.iter())
            .filter(|(a, b)| (0..4).any(|c| a[c].abs_diff(b[c]) > 4))
            .count();
        assert!(
            off < (drawn.width * drawn.height) as usize / 1000,
            "{off} inspector pixels differ from CPU"
        );
        if step == 0
            && let Some(path) = std::env::var_os("RUIN_INSPECTOR_IMAGE")
        {
            std::fs::write(path, &drawn.pixels).unwrap();
        }
    }
    toggle(&mut page);
    frame(&mut page, &mut packet, &mut mirror);
    gpu::OverlayGpu::prepare(
        &mut slot,
        (&packet.delta, packet.visible, packet.fresh),
        (&device, &queue, &page_renderer),
        "ruin inspector",
    );
    assert!(slot.is_none(), "closing releases the renderer");
}

#[test]
fn picking_follows_the_pointer_and_escape_stops_it_without_closing() {
    let mut page = page();
    toggle(&mut page);
    let mut packet = InspectorFrame::default();
    let mut mirror = Mirror::new();
    frame(&mut page, &mut packet, &mut mirror);
    let i = page.inspector.as_ref().unwrap();
    assert!(i.panel.picking(), "it opens picking");
    // Moving over the page selects what's under the pointer, and the page isn't hovered.
    let target = page.doc.element_by_id("target").unwrap();
    page.input(Input::Cursor(Some((20.0 * page.scale, 20.0 * page.scale))));
    frame(&mut page, &mut packet, &mut mirror);
    let i = page.inspector.as_ref().unwrap();
    assert_eq!(i.panel.selected(), Some(target));
    assert!(i.panel.picking());
    assert!(i.panel.highlight_rect().is_some());
    assert!(!page.doc.tree().node(target).state.contains(ElementState::HOVER));
    // Over nothing of the page's, the last element pointed at stays.
    assert!(page.doc.hit_test(300.0, 300.0).is_none());
    page.input(Input::Cursor(Some((300.0 * page.scale, 300.0 * page.scale))));
    frame(&mut page, &mut packet, &mut mirror);
    assert_eq!(page.inspector.as_ref().unwrap().panel.selected(), Some(target));
    let body = target;
    // Escape stops picking and keeps the pick; a second one closes the inspector.
    key(&mut page, "Escape", "Escape", true, false);
    key(&mut page, "Escape", "Escape", false, false);
    let i = page.inspector.as_ref().expect("still open");
    assert!(!i.panel.picking());
    assert_eq!(i.panel.selected(), Some(body));
    page.input(Input::Cursor(Some((20.0 * page.scale, 20.0 * page.scale))));
    assert_eq!(page.inspector.as_ref().unwrap().panel.selected(), Some(body));
    key(&mut page, "Escape", "Escape", true, false);
    key(&mut page, "Escape", "Escape", false, false);
    assert!(page.inspector.is_none());
}

/// The renderer on another thread says what it did with a frame after the inspector took the frame in: the Cost
/// section says why it was built again all the same, a recording keeps it, and a capture has the renderer's side.
#[test]
fn a_renderer_on_another_thread_says_why_it_built_a_frame_again() {
    let mut page = page();
    let (mut out, mut mirror) = (InspectorFrame::default(), Mirror::new());
    toggle(&mut page);
    let panel = &mut page.inspector.as_mut().unwrap().panel;
    panel.show_section("Cost");
    panel.set_recording(true);
    for _ in 0..3 {
        page.started -= Duration::from_millis(16);
        frame(&mut page, &mut out, &mut mirror);
    }
    let last = page.doc.frame_history().last().unwrap().frame;
    let target = page.doc.element_by_id("target").unwrap();
    let cmd = page
        .doc
        .command_owners()
        .iter()
        .position(|o| *o == Some(target))
        .unwrap();
    let note = RenderNote {
        path: crate::render::RenderPath::Rebuilt.name(),
        fallback: Some(crate::render::RenderFallback::TransformZoomed.name()),
        cmd: Some(cmd as u32),
        ..Default::default()
    };
    // The page has moved on by then, its list's commands where they were.
    frame(&mut page, &mut out, &mut mirror);
    page.redraw = false;
    page.perf_rendered(last, note);
    assert!(page.redraw, "what it's told of is drawn");
    let inspector = page.inspector.as_ref().unwrap();
    let frames = inspector.panel.recorder().frames();
    let recorded = frames.iter().find(|f| f.frame == last).unwrap();
    let why = recorded
        .rebuilt
        .as_ref()
        .expect("the recording says it was built again");
    assert_eq!(why.element.as_ref().unwrap().label, "button#target");
    frame(&mut page, &mut out, &mut mirror);
    let tree = page.inspector.as_ref().unwrap().doc.tree();
    let text: String = tree
        .descendants(tree.root())
        .filter_map(|n| tree.get(n)?.text())
        .collect();
    assert!(text.contains("transform-zoomed · button#target"), "{text}");
    // One the history no longer has is nothing to say.
    page.redraw = false;
    page.perf_rendered(last + 1000, note);
    assert!(!page.redraw);
}

/// `ruin view` reads the page again when a file of it is saved.
#[test]
fn a_page_read_again_keeps_the_rows_closed_and_what_was_picked() {
    let html = |color: &str| {
        format!("<style>p {{ color: {color} }}</style><body><div id=menu><p>Play</p></div><p id=note>Note</p></body>")
    };
    let mut page = page();
    page.path = std::env::temp_dir().join(format!("ruin-inspected-{}.html", std::process::id()));
    let save = |page: &mut Page, color: &str| {
        std::fs::write(&page.path, html(color)).unwrap();
        // As if it had been saved at another time than when it was read.
        page.watched = vec![(page.path.clone(), None)];
        page.poll_files();
    };
    save(&mut page, "red");
    toggle(&mut page);
    let (mut packet, mut mirror) = (InspectorFrame::default(), Mirror::new());
    frame(&mut page, &mut packet, &mut mirror);
    let (menu, note) = (page.doc.element_by_id("menu"), page.doc.element_by_id("note"));
    let panel = &mut page.inspector.as_mut().unwrap().panel;
    _ = panel.reflector.set_open(menu.unwrap(), false);
    panel.select(note);
    frame(&mut page, &mut packet, &mut mirror);
    let rows = |page: &Page| -> Vec<String> {
        let rows = page.inspector.as_ref().unwrap().panel.reflector.rows();
        rows.into_iter().map(|l| l.label).collect()
    };
    let closed = rows(&page);
    assert!(!closed.iter().any(|l| l.contains("Play")), "{closed:?}");
    save(&mut page, "blue");
    _ = std::fs::remove_file(&page.path);
    frame(&mut page, &mut packet, &mut mirror);
    assert_ne!(page.doc.element_by_id("note"), note, "it was read again");
    assert_eq!(rows(&page), closed);
    let panel = &page.inspector.as_ref().unwrap().panel;
    assert_eq!(panel.selected(), page.doc.element_by_id("note"));
}
