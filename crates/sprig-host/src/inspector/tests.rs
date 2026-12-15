use super::*;
use sprig_document::{ElementState, EventKind, Mirror};

fn page() -> Page {
    let mut page = Page::new(
        PathBuf::from("inspected.html"),
        Options::default(),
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

fn key(page: &mut Page, key: &str, code: &str, down: bool, repeat: bool) {
    page.input(Input::Key {
        key: key.into(),
        code: code.into(),
        text: None,
        down,
        repeat,
    });
}

fn toggle(page: &mut Page) {
    page.input(Input::Modifiers(ModifiersState::CONTROL | ModifiersState::SHIFT));
    key(page, "W", "KeyW", true, false);
    key(page, "W", "KeyW", false, false);
    page.input(Input::Modifiers(ModifiersState::empty()));
}

fn frame(page: &mut Page, out: &mut InspectorFrame, mirror: &mut Mirror) {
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

fn click(page: &mut Page, x: f32, y: f32) {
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
    assert!(!page.inspector_shortcut);
    assert_eq!(page.doc.tree().descendants(page.doc.tree().root()).count(), nodes);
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
    let float = rect(&page, "inspector-place");
    click(&mut page, float.x + float.w / 2.0, float.y + float.h / 2.0);
    frame(&mut page, &mut packet, &mut mirror);
    frame(&mut page, &mut packet, &mut mirror);
    let window = rect(&page, "inspector");
    assert!(
        matches!(
            page.inspector.as_ref().unwrap().panel.place(),
            sprig_reflector::PanelPlace::Floating(_)
        ),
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
    let pick = i
        .doc
        .tree()
        .descendants(i.doc.tree().root())
        .find(|&n| {
            i.doc.selector(n).starts_with("button")
                && i.doc
                    .tree()
                    .descendants(n)
                    .any(|t| i.doc.tree().get(t).and_then(|t| t.text()) == Some("Pick"))
        })
        .unwrap();
    let r = i.doc.element_rect(pick).unwrap();
    click(&mut page, r.x + r.w / 2.0, r.y + r.h / 2.0);
    frame(&mut page, &mut packet, &mut mirror);
    assert!(page.inspector.as_ref().unwrap().panel.picking());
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
    use crate::pipeline::{ToPage, page_thread};
    use std::sync::mpsc;
    let (send, recv) = mpsc::channel();
    let (frames, drawn) = mpsc::channel();
    let thread = std::thread::spawn(move || page_thread(page(), &recv, &frames));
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
    send.send(ToPage::Input(Input::Key {
        key: "Escape".into(),
        code: "Escape".into(),
        text: None,
        down: true,
        repeat: false,
    }))
    .unwrap();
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
        assert!(i.mouse_owner.is_none());
    }
    // A release outside the native window still ends the inspector's captured press.
    page.input(Input::Cursor(Some((700.0 * page.scale, 40.0 * page.scale))));
    page.input(Input::Button { button, down: true });
    page.input(Input::Cursor(None));
    page.input(Input::Button { button, down: false });
    assert!(page.inspector.as_ref().unwrap().mouse_owner.is_none());
    click(&mut page, 20.0, 20.0);
    assert!(page.doc.events().iter().any(|e| e.kind == EventKind::Activated));
}

#[test]
#[cfg(feature = "gpu")]
fn inspector_gpu_deltas_match_fresh_frames_and_keep_the_page_visible() {
    use sprig_wgpu::{Renderer, headless_device, wgpu};
    let Some((device, queue)) = headless_device() else {
        assert!(
            std::env::var_os("SPRIG_REQUIRE_GPU").is_none(),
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
                .focus(User::FIRST, Some(cascade), sprig_document::FocusFrom::Script);
            inspector.doc.input(
                User::FIRST,
                sprig_document::Input::Nav {
                    key: sprig_document::Key::Enter,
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
                .focus(User::FIRST, Some(field), sprig_document::FocusFrom::Script);
            inspector.doc.input(User::FIRST, sprig_document::Input::Text("color"));
        }
        if step == 3 {
            page.scroll = 12.0;
            page.inspector.as_mut().unwrap().reset_selection(&mut page.doc);
        }
        frame(&mut page, &mut packet, &mut mirror);
        InspectorGpu::prepare(&mut slot, &packet, &device, &queue, &page_renderer);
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
            && let Some(path) = std::env::var_os("SPRIG_INSPECTOR_IMAGE")
        {
            std::fs::write(path, &drawn.pixels).unwrap();
        }
    }
    toggle(&mut page);
    frame(&mut page, &mut packet, &mut mirror);
    InspectorGpu::prepare(&mut slot, &packet, &device, &queue, &page_renderer);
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
    let pick = i
        .doc
        .tree()
        .descendants(i.doc.tree().root())
        .find(|&n| {
            i.doc.selector(n).starts_with("button")
                && i.doc
                    .tree()
                    .descendants(n)
                    .any(|t| i.doc.tree().get(t).and_then(|t| t.text()) == Some("Pick"))
        })
        .unwrap();
    let r = i.doc.element_rect(pick).unwrap();
    click(&mut page, r.x + r.w / 2.0, r.y + r.h / 2.0);
    frame(&mut page, &mut packet, &mut mirror);
    assert!(page.inspector.as_ref().unwrap().panel.picking());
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
