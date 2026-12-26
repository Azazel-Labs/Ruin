//! What stands in for the playground's samples in a build without them (no feature `samples`): Ruin as an app's own web
//! build has it, whose size each release is held to (scripts/careful/costs.py).

use ruin::Document;

#[path = "../../ruin/src/bin/ruin/app.rs"]
mod host;
pub use host::*;

pub fn app(_name: &str, _doc: &mut Document) -> Option<Box<dyn App>> {
    None
}

pub fn effects() -> ruin::fx::effect::Effects {
    ruin::fx::effect::Effects::new()
}

pub fn layouts() -> ruin::layout::custom::Layouts {
    ruin::layout::custom::Layouts::new()
}
