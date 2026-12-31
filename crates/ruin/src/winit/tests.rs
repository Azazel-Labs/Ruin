
use winit::event::{DeviceId, Touch};

use super::*;
use crate::document::Viewport;

const PAGE: &str = "<style>body { margin: 0 } button, input { display: block; width: 100px; height: 30px; padding: 0; \
        border: 0 } #list { height: 40px; overflow-y: scroll } #list p { margin: 0; height: 100px }</style>\
        <body><button id=b>Go</button><input id=name><div id=list><p>1</p></div></body>";

fn page() -> Document {
    let mut page = Document::from_html("page.html", PAGE);
    update(&mut page);
    page
}

fn update(page: &mut Document) {
    page.update(Viewport {
        width: 200.0,
        height: 200.0,
        auto_height: false,
    });
}

fn moved(x: f64, y: f64) -> WindowEvent {
    WindowEvent::CursorMoved {
        device_id: DeviceId::dummy(),
        position: PhysicalPosition::new(x, y),
    }
}

fn button(state: ElementState, button: MouseButton) -> WindowEvent {
    WindowEvent::MouseInput {
        device_id: DeviceId::dummy(),
        state,
        button,
    }
}

fn click(input: &mut WindowInput, page: &mut Document, x: f64, y: f64) -> Response {
    input.input(page, &moved(x, y));
    input.input(page, &button(ElementState::Pressed, MouseButton::Left));
    input.input(page, &button(ElementState::Released, MouseButton::Left))
}

#[test]
fn a_click_is_where_the_page_is_drawn() {
    let (mut page, mut input) = (page(), WindowInput::new(2.0));
    input.origin = (300.0, 100.0);
    // (50, 15) on the page.
    let r = click(&mut input, &mut page, 400.0, 130.0);
    let b = page.element_by_id("b").unwrap();
    assert!(r.taken);
    assert_eq!(r.outcome, KeyOutcome::Activated(b));
    // Outside the page, it's the game's.
    assert!(!click(&mut input, &mut page, 10.0, 10.0).taken);
    // A button the page knows nothing of, too.
    assert!(
        !input
            .input(&mut page, &button(ElementState::Pressed, MouseButton::Other(9)))
            .taken
    );
}

#[test]
fn a_press_before_the_mouse_is_anywhere_is_ignored() {
    let (mut page, mut input) = (page(), WindowInput::new(1.0));
    assert!(
        !input
            .input(&mut page, &button(ElementState::Pressed, MouseButton::Left))
            .taken
    );
}

#[test]
fn a_finger_presses_and_a_wheel_scrolls() {
    let (mut page, mut input) = (page(), WindowInput::new(1.0));
    let touch = |phase| {
        WindowEvent::Touch(Touch {
            device_id: DeviceId::dummy(),
            phase,
            location: PhysicalPosition::new(50.0, 15.0),
            force: None,
            id: 7,
        })
    };
    input.input(&mut page, &touch(TouchPhase::Started));
    let r = input.input(&mut page, &touch(TouchPhase::Ended));
    assert_eq!(r.outcome, KeyOutcome::Activated(page.element_by_id("b").unwrap()));

    let wheel = |delta| WindowEvent::MouseWheel {
        device_id: DeviceId::dummy(),
        delta,
        phase: TouchPhase::Moved,
    };
    input.input(&mut page, &moved(50.0, 80.0));
    let down = input.input(&mut page, &wheel(MouseScrollDelta::LineDelta(0.0, -1.0)));
    assert!(down.taken);
    assert_eq!(down.unscrolled, (0.0, 0.0));
    // Off the list nothing scrolls, and all of it is the host's.
    input.input(&mut page, &moved(50.0, 15.0));
    let left = input.input(&mut page, &wheel(MouseScrollDelta::LineDelta(0.0, -1.0)));
    assert_eq!(left.unscrolled, (0.0, WHEEL_LINE));
}

#[test]
fn a_field_takes_keys_and_an_input_methods_text() {
    let (mut page, mut input) = (page(), WindowInput::new(1.5));
    assert_eq!(input.asks(&page), None);
    click(&mut input, &mut page, 75.0, 67.0);
    update(&mut page);
    let asked = input.asks(&page).expect("the field is being typed into");
    assert!(asked.on);
    assert!(
        (45..90).contains(&asked.caret.1),
        "in the field, in the window's pixels: {asked:?}"
    );

    let name = page.element_by_id("name").unwrap();
    assert!(input.key(&mut page, "a", "KeyA", Some("a"), true, false).taken);
    assert_eq!(page.value(name), Some("a"));
    // A shortcut types nothing.
    input.modifiers = ModifiersState::CONTROL;
    input.key(&mut page, "b", "KeyB", Some("b"), true, false);
    assert_eq!(page.value(name), Some("a"));
    input.modifiers = ModifiersState::empty();

    // What's composed comes once, from the input method, whatever its keys say.
    input.input(
        &mut page,
        &WindowEvent::Ime(Ime::Preedit("に".to_owned(), Some((3, 3)))),
    );
    input.key(&mut page, "n", "KeyN", Some("n"), true, false);
    input.input(&mut page, &WindowEvent::Ime(Ime::Preedit(String::new(), None)));
    input.input(&mut page, &WindowEvent::Ime(Ime::Commit("日".to_owned())));
    assert_eq!(page.value(name), Some("a日"));
    input.key(&mut page, "c", "KeyC", Some("c"), true, false);
    assert_eq!(page.value(name), Some("a日c"));
}

#[test]
fn keys_have_the_webs_names() {
    assert_eq!(key_name(&Key::Named(NamedKey::ArrowLeft)), "ArrowLeft");
    assert_eq!(key_name(&Key::Named(NamedKey::Space)), " ");
    assert_eq!(key_name(&Key::Named(NamedKey::Super)), "Meta");
    assert_eq!(code_name(PhysicalKey::Code(KeyCode::KeyA)), "KeyA");
    assert_eq!(code_name(PhysicalKey::Code(KeyCode::SuperLeft)), "MetaLeft");
}
