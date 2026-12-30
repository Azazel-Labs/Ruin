//! A till for a market stall, as an app for [Cloud Phone](https://www.cloudfone.com): a phone with buttons shows a
//! browser that runs on a server far away. This runs there, as WebAssembly, and `ruin::cast` makes its page the browser's own.

mod stall;
#[cfg(target_arch = "wasm32")]
mod web;

pub use stall::{Screen, Stall};
