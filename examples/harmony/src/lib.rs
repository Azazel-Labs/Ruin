//! A shopping list for HarmonyOS, drawn whole by Ruin. [`list`] is the app: the page and what's on the list, which any
//! computer can test. `app` is its window on the phone, and `screen` the GPU's side of that.
//! `cargo xtask harmony --run examples/harmony` builds it and opens it on the phone or the emulator that's connected.

pub mod list;

#[cfg(target_env = "ohos")]
mod app;
#[cfg(target_env = "ohos")]
mod screen;
