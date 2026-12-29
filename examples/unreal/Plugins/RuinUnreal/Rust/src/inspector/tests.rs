use super::*;
use crate::Page;
use crate::files::Files;
use crate::host::Host;
use ruin::{KeyEvent, Modifiers, User};

#[test]
fn page_adapter_consumes_inspector_input_and_releases_only_its_own_slot() {
    let base = Host::default();
    base.slots.borrow_mut().push(crate::SHOWN);
    base.write("test.html", "<body><input id='field' value='seed'></body>");
    let (doc, files) = Files::open(&base, "test.html", |_| {}).unwrap();
    let mut page = Page {
        doc: doc.into(),
        files,
        changed: false,
        filled: false,
        surface: Surface::new(),
        inspector: Inspector::default(),
        size: (800, 600),
        scale: 1.0,
        clicks: 0,
        told: false,
        shapes: Default::default(),
        language: Default::default(),
    };
    page.doc.update(Viewport {
        width: 800.0,
        height: 600.0,
        auto_height: false,
    });
    let field = page.doc.element_by_id("field").unwrap();
    page.doc.focus(User::FIRST, Some(field), ruin::FocusFrom::Keyboard);
    assert!(!page.inspector.visible());
    assert_eq!(*base.slots.borrow(), [crate::SHOWN]);
    let chord = KeyEvent::down("W", "KeyW").with_mods(Modifiers::SHIFT | Modifiers::CTRL);
    assert!(page.input(&base, Input::Key(chord)).is_none());
    assert!(page.input(&base, Input::Key(chord.repeated(true))).is_none());
    assert!(page.input(&base, Input::Key(KeyEvent::up("w", "KeyW"))).is_none());
    page.inspector
        .frame(&base, &mut page.doc, None, page.size, page.scale, false);
    assert!(base.slots.borrow().contains(&SLOT));
    assert!(page.input(&base, Input::Text("inspector")).is_none());
    assert_eq!(page.doc.value(field), Some("seed"));
    // It opens picking: the first Escape stops that, the second closes it. The page hears neither.
    for open in [true, false] {
        assert!(
            page.input(&base, Input::Key(KeyEvent::down("Escape", "Escape")))
                .is_none()
        );
        assert_eq!(page.inspector.visible(), open);
        assert_eq!(base.slots.borrow().contains(&SLOT), open);
        assert!(
            page.input(&base, Input::Key(KeyEvent::up("Escape", "Escape")))
                .is_none()
        );
    }
    assert_eq!(*base.slots.borrow(), [crate::SHOWN]);
    assert!(page.input(&base, Input::Key(chord)).is_none());
    page.inspector
        .frame(&base, &mut page.doc, None, page.size, page.scale, false);
    assert!(page.inspector.visible());
    assert!(base.slots.borrow().contains(&SLOT));
}
