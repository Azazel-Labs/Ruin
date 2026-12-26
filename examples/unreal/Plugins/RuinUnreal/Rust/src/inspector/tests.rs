use super::*;
use crate::Page;
use ruin::{KeyEvent, Modifiers, User};
use std::cell::RefCell;

#[derive(Default)]
struct Host {
    slots: RefCell<Vec<i32>>,
}
impl ViewBase for Host {
    fn begin_frame(&self, slot: i32, _: i32, _: i32, _: &[u32], _: i32, _: i32, _: i32, _: &[u32]) {
        let mut slots = self.slots.borrow_mut();
        if !slots.contains(&slot) {
            slots.push(slot);
        }
    }
    fn write_buffer(&self, _: i32, _: u32, _: &[u8]) {}
    fn write_texels(&self, _: bool, _: i32, _: i32, _: i32, _: i32, _: i32, _: &[u8]) {}
    fn write_picture(&self, _: u32, _: i32, _: i32, _: i32, _: u64, _: &[u8]) {}
    fn drop_pictures(&self, _: &[u32]) {}
    fn write_view_buffer(&self, _: u32, _: u32, _: bool, _: u32, _: &[u8]) {}
    fn set_views(&self, _: &[u32], _: &[f32], _: &[u32]) {}
    fn views_drawn(&self, _: i32) -> u32 {
        0
    }
    fn reads_blocks(&self) -> bool {
        false
    }
    fn image_textures(&self, _: bool) -> String {
        String::new()
    }
    fn test_texture(&self, _: &str, _: i32, _: i32, _: i32, _: &[u8]) {}
    fn set_passes(&self, _: &[u32]) {}
    fn submit_frame(&self) {}
    fn read_pixels(&self, _: i32) -> Vec<u8> {
        Vec::new()
    }
    fn check_surface(&self, _: i32) -> bool {
        true
    }
    fn release_slot(&self, slot: i32) {
        self.slots.borrow_mut().retain(|v| *v != slot);
    }
    fn set_cursor(&self, _: i32) {}
    fn handler_called(&self, _: &str, _: &str) {}
}

#[test]
fn page_adapter_consumes_inspector_input_and_releases_only_its_own_slot() {
    let base = Host::default();
    base.slots.borrow_mut().push(crate::SHOWN);
    let mut page = Page {
        doc: Document::from_html("test", "<body><input id='field' value='seed'></body>"),
        dir: Default::default(),
        missing: Default::default(),
        changed: false,
        surface: Surface::new(),
        inspector: Inspector::default(),
        size: (800, 600),
        scale: 1.0,
        clicks: 0,
        told: false,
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
    let chord = KeyEvent::down("W", "KeyW").with_mods(Modifiers::new(true, true, false, false));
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
