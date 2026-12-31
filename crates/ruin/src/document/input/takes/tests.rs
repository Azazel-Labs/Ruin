
use super::*;
use crate::Viewport;
use crate::document::{Button, Gesture, Pointer};

const U: User = User::FIRST;

fn page(html: &str) -> Document {
    let mut doc = Document::from_html("hud", html);
    doc.update(Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    });
    doc
}

const HUD: &str = r#"<style>
        body { margin: 0 } div { position: absolute; width: 100px; height: 100px }
        #frame { left: 0; width: 400px; height: 300px; pointer-events: none }
        #button { left: 50px; top: 50px; pointer-events: auto } #off { left: 200px; visibility: hidden }
        </style><div id="frame"><div id="button">Go</div><div id="off"></div></div>"#;

fn moved(doc: &mut Document, x: f32, y: f32) -> bool {
    let taken = doc.input(U, Input::PointerMove(Pointer::mouse(x, y))).taken;
    assert_eq!(doc.covers(x, y), taken, "asked before and told after, at {x}, {y}");
    taken
}

fn pressed(doc: &mut Document, x: f32, y: f32) -> [bool; 2] {
    let pointer = Pointer::mouse(x, y);
    let button = Button::Primary;
    [
        doc.input(U, Input::PointerDown { pointer, button }).taken,
        doc.input(U, Input::PointerUp { pointer, button }).taken,
    ]
}

#[test]
fn what_a_page_does_not_show_lets_the_pointer_by() {
    let mut doc = page(HUD);
    assert!(moved(&mut doc, 100.0, 100.0));
    assert_eq!(pressed(&mut doc, 100.0, 100.0), [true; 2]);
    assert!(!moved(&mut doc, 20.0, 20.0), "its frame says pointer-events: none");
    assert!(!moved(&mut doc, 210.0, 20.0), "it isn't visible");
    assert!(!moved(&mut doc, 390.0, 290.0));
    assert_eq!(pressed(&mut doc, 390.0, 290.0), [false; 2]);
}

#[test]
fn a_page_with_a_background_is_there_all_over() {
    let with = |style: &str| format!("<html><head><style>{style}</style></head><body>{HUD}</body></html>");
    for style in [
        "body { background: #123 }",
        "html { background: linear-gradient(red, blue) }",
        "body { background: currentColor }",
    ] {
        let mut doc = page(&with(style));
        assert!(moved(&mut doc, 390.0, 290.0), "{style}");
        assert_eq!(pressed(&mut doc, 390.0, 290.0), [true; 2], "{style}");
    }
    for style in [
        "body { background: transparent }",
        "body { background: #123; pointer-events: none }",
    ] {
        assert!(!moved(&mut page(&with(style)), 390.0, 290.0), "{style}");
    }
}

#[test]
fn beside_a_modal_dialog_nothing_gets_by() {
    let mut doc = page("<dialog id=d>Quit?</dialog>");
    assert!(!moved(&mut doc, 390.0, 290.0));
    let dialog = doc.element_by_id("d").expect("it's there");
    doc.show_modal(U, dialog);
    doc.update(Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    });
    assert!(moved(&mut doc, 390.0, 290.0));
    assert_eq!(pressed(&mut doc, 390.0, 290.0), [true; 2]);
}

/// A panel of 200 by 100 in a corner of the game's window, which hears of the pointer everywhere in that.
fn panel(html: &str) -> Document {
    let mut doc = Document::from_html("panel", html);
    draw_panel(&mut doc);
    doc
}

fn draw_panel(doc: &mut Document) {
    doc.update(Viewport {
        width: 200.0,
        height: 100.0,
        auto_height: false,
    });
}

const BESIDE: [(f32, f32); 4] = [(500.0, 400.0), (-50.0, -50.0), (200.0, 50.0), (100.0, 100.0)];

#[test]
fn beside_a_page_with_a_background_is_the_games() {
    for style in ["html { background: #123 }", "body { background: #123 }"] {
        let mut doc = panel(&format!("<html><style>{style}</style><body><p>Ammo</p></body></html>"));
        for (x, y) in BESIDE {
            assert!(!moved(&mut doc, x, y), "{style}: a move to {x}, {y}");
            assert_eq!(pressed(&mut doc, x, y), [false; 2], "{style}: a press at {x}, {y}");
        }
        assert!(moved(&mut doc, 199.0, 99.0), "{style}");
        assert_eq!(pressed(&mut doc, 199.0, 99.0), [true; 2], "{style}");
    }
}

#[test]
fn beside_a_page_with_a_modal_dialog_is_the_games() {
    let mut doc = panel("<dialog id=d>Quit?</dialog>");
    let dialog = doc.element_by_id("d").expect("it's there");
    doc.show_modal(U, dialog);
    draw_panel(&mut doc);
    for (x, y) in BESIDE {
        assert!(!moved(&mut doc, x, y), "a move to {x}, {y}");
        assert_eq!(pressed(&mut doc, x, y), [false; 2], "a press at {x}, {y}");
    }
    assert!(moved(&mut doc, 1.0, 99.0), "on the page, beside the dialog");
    assert_eq!(pressed(&mut doc, 1.0, 99.0), [true; 2]);
}

#[test]
fn a_click_that_closes_a_modal_dialog_is_not_the_games() {
    let mut doc = page("<dialog id=d closedby=any style='width:50px'>Quit?</dialog>");
    let dialog = doc.element_by_id("d").expect("it's there");
    doc.show_modal(U, dialog);
    doc.update(Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    });
    assert_eq!(pressed(&mut doc, 390.0, 290.0), [true; 2]);
    assert!(doc.modal().is_none(), "the click beside it closed it");
}

#[test]
fn a_press_on_a_page_holds_the_pointer_beside_it() {
    let slider = "<style>body { margin: 0; background: #123 } input { display: block; margin: 0; width: 200px }</style>
            <body><input id=s type=range min=0 max=100 value=0></body>";
    let button = Button::Primary;
    let down = |doc: &mut Document, x: f32, y: f32| {
        let pointer = Pointer::mouse(x, y);
        assert!(doc.input(U, Input::PointerDown { pointer, button }).taken);
    };
    let beside = |doc: &mut Document, held: bool| {
        let pointer = Pointer::mouse(500.0, 400.0);
        assert_eq!(doc.input(U, Input::PointerMove(pointer)).taken, held);
        assert!(!doc.covers(500.0, 400.0));
        assert_eq!(doc.input(U, Input::PointerUp { pointer, button }).taken, held);
        assert!(!doc.input(U, Input::PointerMove(pointer)).taken, "it's let go of");
    };
    let mut doc = panel(slider);
    down(&mut doc, 100.0, 5.0);
    beside(&mut doc, true);
    let s = doc.element_by_id("s").expect("it's there");
    assert_eq!(doc.value(s), Some("100"), "the slider went along");
    down(&mut doc, 100.0, 90.0);
    beside(&mut doc, true);

    // So do the other buttons, each by itself.
    let secondary = Button::Secondary;
    let pointer = Pointer::mouse(100.0, 90.0);
    let press = Input::PointerDown {
        pointer,
        button: secondary,
    };
    assert!(doc.input(U, press).taken);
    let pointer = Pointer::mouse(500.0, 400.0);
    assert!(doc.input(U, Input::PointerMove(pointer)).taken);
    let release = |button| Input::PointerUp { pointer, button };
    assert!(!doc.input(U, release(Button::Middle)).taken, "that went down elsewhere");
    assert!(doc.input(U, release(secondary)).taken);
    assert!(!doc.input(U, Input::PointerMove(pointer)).taken);

    // One that began beside the page stays the game's.
    let pointer = Pointer::mouse(300.0, 50.0);
    assert!(!doc.input(U, Input::PointerDown { pointer, button }).taken);
    beside(&mut doc, false);

    let mut doc = panel("<p>See-through</p>");
    doc.set_takes(Takes::Everywhere);
    down(&mut doc, 100.0, 90.0);
    beside(&mut doc, true);
}

#[test]
fn a_page_as_tall_as_its_content_ends_with_it() {
    let mut doc = Document::from_html(
        "tall",
        "<style>body { margin: 0; background: #123 } p { width: 50px }</style><body><p id=p></p></body>",
    );
    let p = doc.element_by_id("p").expect("it's there");
    for (height, inside) in [(900.0, true), (50.0, false)] {
        doc.set_attr(p, "style", Some(&format!("margin: 0; height: {height}px")));
        doc.update(Viewport {
            width: 400.0,
            height: 300.0,
            auto_height: true,
        });
        assert_eq!(moved(&mut doc, 200.0, 250.0), inside);
        doc.set_takes(Takes::Everywhere);
        assert_eq!(moved(&mut doc, 200.0, 250.0), inside);
        assert!(!moved(&mut doc, 200.0, height + 1.0));
        doc.set_takes(Takes::Shown);
    }
}

#[test]
fn a_page_can_take_the_pointer_everywhere_or_nowhere() {
    let mut doc = page(HUD);
    assert!(doc.set_takes(Takes::Everywhere).changed());
    assert!(!doc.set_takes(Takes::Everywhere).changed());
    assert!(moved(&mut doc, 390.0, 290.0));
    assert_eq!(pressed(&mut doc, 390.0, 290.0), [true; 2]);
    assert!(doc.input(U, Input::Wheel { dx: 0.0, dy: 40.0 }).taken);
    let gesture = |x: f32| Input::Gesture(Gesture::at(x, 20.0));
    assert!(doc.input(U, gesture(390.0)).taken);
    assert!(!doc.input(U, gesture(401.0)).taken);
    assert!(!moved(&mut doc, 401.0, 20.0), "that's not on it");
    assert_eq!(pressed(&mut doc, 401.0, 20.0), [false; 2]);
    assert!(!doc.input(U, Input::Wheel { dx: 0.0, dy: 40.0 }).taken);

    doc.set_takes(Takes::Nothing);
    assert!(!moved(&mut doc, 100.0, 100.0));
    assert_eq!(pressed(&mut doc, 100.0, 100.0), [false; 2]);
    let button = doc.element_by_id("button");
    assert!(
        button.is_some() && doc.hovered(U) == button,
        "it hears of it all the same"
    );
}
