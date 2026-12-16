//! The game HUD sample (`examples/rust/hud_demo.rs`), the app the playground runs, built in as the playground
//! builds it: the scene runs it at its ×16 stress level, its frame before each update as a host calls it.

use sprig::{Document, Input, Pointer, User};

#[path = "../../examples/rust/hud_demo.rs"]
#[allow(
    dead_code,
    reason = "the sample is the playground's: the bench uses what a host does"
)]
mod hud_demo;

/// What the playground calls an app's hooks by (`crates/sprig-cli/src/samples.rs`): the sample implements it.
pub trait App {
    fn frame(&mut self, doc: &mut Document, time: f64);
    #[allow(
        dead_code,
        reason = "the playground's web build calls it; the bench leaves the app to its clock"
    )]
    fn timing(&mut self, _update_ms: f64, _draw_ms: f64, _gpu_ms: Option<f64>) {}
}

/// The HUD's page, a game's screen: what it's laid out in.
pub const SIZE: (f32, f32) = (1280.0, 720.0);

/// The HUD's app on `doc`.
pub fn mount(doc: &mut Document) -> Box<dyn App> {
    Box::new(hud_demo::HudDemo::new(doc))
}

/// Clicks the HUD's ×16 button, as the user does, for the app to read in its next frame. False if it isn't
/// laid out yet.
pub fn click_x16(doc: &mut Document) -> bool {
    let Some(button) = doc.element_by_id("x16") else {
        return false;
    };
    let Some(r) = doc.element_rect(button) else {
        return false;
    };
    let pointer = Pointer::mouse(r.x + r.w / 2.0, r.y + r.h / 2.0);
    doc.input(User::FIRST, Input::PointerMove(pointer));
    doc.input(
        User::FIRST,
        Input::PointerDown {
            pointer,
            button: sprig::Button::Primary,
        },
    );
    doc.input(
        User::FIRST,
        Input::PointerUp {
            pointer,
            button: sprig::Button::Primary,
        },
    );
    true
}
