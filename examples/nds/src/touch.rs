//! The page on the touch screen: the tune, as a grid to tap notes into, and its buttons.
/// Written by the page compiler. No program uses all of it.
#[allow(dead_code, clippy::all)]
pub(crate) mod page {
    include!(concat!(env!("OUT_DIR"), "/touch.rs"));
}
/// The ESP32's, which is in whole numbers: the console's chip has no floating point of its own either.
#[path = "../../esp32/src/paint.rs"]
pub mod paint;
#[path = "screen.rs"]
pub mod screen;
