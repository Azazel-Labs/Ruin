//! The inspector in a window of its own: the page asks the window's thread for one, the panel is recorded for it at
//! its size, its input reaches the panel, and the page's window keeps outlining what's picked.

use super::tests::{click, key, page_with, stop_picking, toggle};
use super::*;
use crate::document::Mirror;

/// What the window's thread would send once it opened the window for `generation`, here without a window.
fn opened(generation: u64, size: (u32, u32), scale: f32) -> InspectorEvent {
    InspectorEvent::Opened {
        generation,
        window: None,
        surface: None,
        opened: Input::Resized {
            size,
            scale,
            density: ScreenDensity::UNKNOWN,
        },
    }
}

/// Records a frame, applying the inspector's deltas: over the page into `over`, in its own window into `own`.
fn frame(page: &mut Page, out: &mut InspectorFrame, over: &mut Mirror, own: &mut Mirror) {
    let damage = page.update(&mut None);
    page.record_inspector(&damage, out);
    page.doc.give_back_damage(damage);
    if out.visible {
        if out.fresh {
            *over = Mirror::new();
        }
        over.apply(&out.delta);
    }
    if out.own.visible {
        if out.own.fresh {
            *own = Mirror::new();
        }
        own.apply(&out.own.delta);
    }
}

/// The inspector's own window, clicked at (`x`, `y`) in CSS pixels.
fn click_own(page: &mut Page, x: f32, y: f32) {
    let scale = page.inspector.as_ref().unwrap().own.as_ref().unwrap().scale;
    page.inspector_event(InspectorEvent::Input(Input::Cursor(Some((x * scale, y * scale)))));
    for down in [true, false] {
        page.inspector_event(InspectorEvent::Input(Input::Button {
            button: Button::Primary,
            down,
        }));
    }
}

/// The panel's sections showing.
fn shown_sections(page: &Page) -> Vec<String> {
    let doc = &page.inspector.as_ref().unwrap().doc;
    let tree = doc.tree();
    tree.descendants(tree.root())
        .filter(|&n| doc.selector(n).starts_with("div.rf-section."))
        .filter(|&n| doc.element_rect(n).is_some_and(|r| r.w > 0.0 && r.h > 0.0))
        .map(|n| doc.selector(n))
        .collect()
}

fn button_rect(page: &Page, id: &str) -> crate::document::Rect {
    let doc = &page.inspector.as_ref().unwrap().doc;
    doc.element_rect(doc.element_by_id(id).unwrap()).unwrap()
}

#[test]
fn the_inspector_opens_in_a_window_of_its_own_by_default() {
    let mut page = page_with(Options::default());
    assert_eq!(page.inspector_window_wish(), None);
    toggle(&mut page);
    assert_eq!(page.inspector.as_ref().unwrap().panel.place(), PanelPlace::Window);
    assert_eq!(page.inspector_window_wish(), Some(1), "it asks for a window");
    assert_eq!(page.inspector_window_wish(), Some(1), "once");
    let (mut out, mut over, mut own) = (InspectorFrame::default(), Mirror::new(), Mirror::new());
    frame(&mut page, &mut out, &mut over, &mut own);
    assert!(out.visible, "the page's window shows the highlight");
    assert!(!out.own.visible, "nothing to show until the window opens");

    page.inspector_event(opened(1, (1000, 750), 1.25));
    frame(&mut page, &mut out, &mut over, &mut own);
    assert!(out.own.visible && out.own.fresh && out.own.delta.is_full());
    assert_eq!(out.own.size, (1000, 750));
    assert_eq!(own.list.size, (1000.0, 750.0));
    frame(&mut page, &mut out, &mut over, &mut own);
    assert!(!out.own.fresh);

    // Picking happens over the page; the panel in its window shows what's picked, the page's window outlines it.
    assert!(page.inspector.as_ref().unwrap().panel.picking());
    click(&mut page, 20.0, 20.0);
    let target = page.doc.element_by_id("target").unwrap();
    assert_eq!(page.inspector.as_ref().unwrap().panel.selected(), Some(target));
    assert!(
        !page
            .doc
            .events()
            .iter()
            .any(|e| e.kind == crate::document::EventKind::Activated),
        "the pick doesn't reach the page"
    );
    frame(&mut page, &mut out, &mut over, &mut own);
    assert!(!over.list.cmds.is_empty(), "the highlight is drawn over the page");
    assert!(
        page.inspector
            .as_ref()
            .unwrap()
            .keyboard_document(&page.inspector_input)
            .is_none(),
        "the page's window keeps its keyboard"
    );

    // The window's input reaches the panel, at its own scale: Ctrl+Tab walks the sections.
    page.inspector_event(InspectorEvent::Input(Input::Modifiers(ModifiersState::CONTROL)));
    let before = shown_sections(&page);
    page.inspector_event(InspectorEvent::Input(Input::Key {
        key: "Tab".into(),
        code: "Tab".into(),
        text: None,
        down: true,
        repeat: false,
    }));
    page.inspector_event(InspectorEvent::Input(Input::Modifiers(ModifiersState::empty())));
    frame(&mut page, &mut out, &mut over, &mut own);
    assert_ne!(shown_sections(&page), before, "Ctrl+Tab shows another section");
    page.inspector_event(InspectorEvent::Input(Input::Resized {
        size: (1300, 900),
        scale: 1.25,
        density: ScreenDensity::UNKNOWN,
    }));
    frame(&mut page, &mut out, &mut over, &mut own);
    assert_eq!(own.list.size, (1300.0, 900.0));
    // The panel reads its width from its last layout, so the wide layout shows a frame later.
    frame(&mut page, &mut out, &mut over, &mut own);
    frame(&mut page, &mut out, &mut over, &mut own);
    assert!(
        page.inspector.as_ref().unwrap().panel.is_wide(),
        "1040 CSS pixels lay it out wide"
    );

    // Incremental frames draw what a fresh one does.
    let mut fresh = Mirror::new();
    let inspector = page.inspector.as_mut().unwrap();
    let view = Viewport {
        width: 1300.0 / 1.25,
        height: 900.0 / 1.25,
        auto_height: false,
    };
    let mut delta = FrameDelta::default();
    record_overlay(&mut inspector.doc, view, 1.25, true, &mut delta);
    fresh.apply(&delta);
    assert!(own.list == fresh.list, "a fresh frame draws the same");
}

#[test]
fn closing_its_window_closes_the_inspector_and_into_page_docks_it() {
    let mut page = page_with(Options::default());
    toggle(&mut page);
    let first = page.inspector_window_wish().unwrap();
    page.inspector_event(opened(first, (1000, 750), 1.0));
    // A window opened for an earlier opening is ignored.
    page.inspector_event(InspectorEvent::Closed(first + 7));
    assert!(page.inspector.is_some());
    page.inspector_event(InspectorEvent::Closed(first));
    assert!(page.inspector.is_none(), "its close button closes the inspector");
    assert_eq!(page.inspector_window_wish(), None, "and its window");

    // It opens where it was: in a window again, a new opening.
    toggle(&mut page);
    let second = page.inspector_window_wish().unwrap();
    assert!(second > first);
    page.inspector_event(opened(first, (1000, 750), 1.0));
    assert!(
        page.inspector.as_ref().unwrap().own.is_none(),
        "a late window of the earlier opening isn't taken"
    );
    page.inspector_event(opened(second, (1000, 750), 1.0));
    let (mut out, mut over, mut own) = (InspectorFrame::default(), Mirror::new(), Mirror::new());
    frame(&mut page, &mut out, &mut over, &mut own);
    stop_picking_own(&mut page);
    let into = button_rect(&page, "inspector-window");
    click_own(&mut page, into.x + into.w / 2.0, into.y + into.h / 2.0);
    frame(&mut page, &mut out, &mut over, &mut own);
    assert_eq!(page.inspector.as_ref().unwrap().panel.place(), PanelPlace::Docked);
    assert_eq!(page.inspector_window_wish(), None, "Into page closes its window");
    frame(&mut page, &mut out, &mut over, &mut own);
    assert!(out.visible && !out.own.visible, "the panel is over the page again");
    assert!(
        page.inspector
            .as_ref()
            .unwrap()
            .keyboard_document(&page.inspector_input)
            .is_some()
            || !page.inspector_input.captures_keyboard()
    );

    // Closed docked, it opens docked.
    toggle(&mut page);
    toggle(&mut page);
    assert_eq!(page.inspector.as_ref().unwrap().panel.place(), PanelPlace::Docked);
}

#[test]
fn a_window_that_fails_to_open_puts_the_panel_in_the_page() {
    let mut page = page_with(Options::default());
    toggle(&mut page);
    let wish = page.inspector_window_wish().unwrap();
    page.inspector_event(InspectorEvent::Failed {
        generation: wish,
        error: "no windows here".into(),
    });
    assert_eq!(page.inspector.as_ref().unwrap().panel.place(), PanelPlace::Docked);
    assert_eq!(page.inspector_window_wish(), None);
}

#[test]
fn options_can_dock_it_in_the_page() {
    let mut page = page_with(Options {
        inspector_window: false,
        ..Options::default()
    });
    toggle(&mut page);
    assert_eq!(page.inspector.as_ref().unwrap().panel.place(), PanelPlace::Docked);
    assert_eq!(page.inspector_window_wish(), None);
    // Escape in the page's window still stops picking there.
    stop_picking(&mut page);
    key(&mut page, "Escape", "Escape", false, false);
}

/// Escape in the inspector's own window stops picking.
fn stop_picking_own(page: &mut Page) {
    for down in [true, false] {
        page.inspector_event(InspectorEvent::Input(Input::Key {
            key: "Escape".into(),
            code: "Escape".into(),
            text: None,
            down,
            repeat: false,
        }));
    }
    assert!(!page.inspector.as_ref().unwrap().panel.picking());
}
