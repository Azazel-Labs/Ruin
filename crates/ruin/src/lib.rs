//! Ruin draws the UI of games and apps: menus, HUDs, tools and whole programs. You write it as HTML and CSS, as
//! immediate-mode Rust, or as widgets that follow your data, and mix them on one page. It draws on the GPU or the
//! CPU, in a window of its own or inside your engine.
//!
//! # Your first window
//!
//! ```sh
//! cargo new hello
//! cd hello
//! cargo add ruin --features window,im
//! ```
//!
//! Put this in `src/main.rs`, and `cargo run`:
//!
#![cfg_attr(all(feature = "window", feature = "im"), doc = "```no_run")]
#![cfg_attr(not(all(feature = "window", feature = "im")), doc = "```ignore")]
//! use ruin::Document;
//! use ruin::im::Context;
//! use ruin::window::{Options, run_app};
//!
//! fn main() -> Result<(), String> {
//!     run_app(
//!         "Hello",
//!         Document::new(),
//!         Options::default(),
//!         Box::new(|doc, _| {
//!             // Runs once, as the window opens. The app's state is plain Rust values.
//!             let mut im = Context::new(doc);
//!             let mut name = String::from("Ada");
//!             let mut age = 36.0;
//!             // Runs each frame: build all of the UI.
//!             Box::new(move |doc, _| {
//!                 im.frame(doc, |ui| {
//!                     ui.window("My first app", |ui| {
//!                         ui.input_text("Your name", &mut name);
//!                         ui.slider("Age", &mut age, 0.0..=120.0);
//!                         if ui.button("Have a birthday").clicked() {
//!                             age += 1.0;
//!                         }
//!                         ui.text(format_args!("Hello {name}, age {age:.0}"));
//!                     });
//!                 });
//!             })
//!         }),
//!     )
//! }
//! ```
//!
//! ![A dark window titled My first app, with a text field holding Ada, a slider at 36, a button and the line Hello Ada, age 36](https://raw.githubusercontent.com/Azazel-Labs/Ruin/main/docs/readme/hello-im.png)
//!
//! On Linux, install libudev's headers first (`apt install libudev-dev`, or `dnf install systemd-devel`): the window reads
//! gamepads with it.
//!
//! [Getting started](https://github.com/Azazel-Labs/Ruin/blob/main/docs/start.md) goes on from here: the same in HTML and
//! in widgets, layout, your own look, and what to do when something isn't right.
//!
//! # Three ways to write it
//!
//! | | You write | It suits | Feature |
//! |---|---|---|---|
//! | HTML and CSS | A page, and a Rust struct with the values it shows and the methods it calls ([`window::run_game`]) | Menus, HUDs, anything designed: you see each edit as you save | `derive` |
//! | [Immediate mode](im) | Rust that says what's on screen each frame, as with Dear ImGui or egui | Tools, debug panels, prototypes | `im` |
//! | [Widgets](widgets) | Rust that builds a tree once, with values it follows | Large apps and long lists | `widgets` |
//! | [`.rnx` files](rnx) | Rune, a small scripting language like Rust, with HTML and CSS in it, as `.tsx` is TypeScript with them | Components with state, and edits that show as you save | `rnx` |
//!
//! They all make the same page, so the CSS that styles one styles the others, and a page of HTML can have an immediate-mode
//! panel in it ([`im::Context::mount`]).
//!
//! # Where to look
//!
//! - [`Document`] is a page: its elements, styles and fonts. Read and change them here, give it input
//!   ([`Document::input`]), and hear what happened ([`Document::events`]).
//! - [`im::Ui`] has every immediate-mode widget, with an example for each of the common ones, and [`widgets::ui!`] lists what
//!   its markup can hold.
//! - [`window`] opens a window, and its [`Options`](window::Options) say how: its size, title, icon, screen density and more.
//! - [`Document::diagnostics`] says what in a page Ruin can't use, with the line and usually a fix.
//! - [`test`](mod@test) finds a page's controls by their names, clicks them and types, in a `#[test]` with no window.
//! - The [guide](https://github.com/Azazel-Labs/Ruin/blob/main/docs/guide.md) explains it all at length, and
//!   [the examples](https://azazel-labs.github.io/Ruin/playground/) run in your browser, with their code beside them.
//!
//! # Without a window
//!
//! A page needs no window or GPU. This makes a picture of one:
//!
//! ```
//! use ruin::{Document, Viewport};
//!
//! let mut doc = Document::from_html("page.html", r#"<body><p style="color: teal">Hello</p></body>"#);
//! assert!(doc.diagnostics().is_empty());
//! let frame = doc.frame(Viewport { width: 320.0, height: 200.0, auto_height: false });
//! let image = doc.render(&frame, 1.0);
//! assert_eq!((image.width, image.height), (320, 200));
//! ```
//!
//! # In your engine
//!
//! Bevy, Godot, Unity, Unreal, Lumina and macroquad have [an integration](https://github.com/Azazel-Labs/Ruin/blob/main/docs/engines.md)
//! ready. For another, each frame give the [`Document`] its input and call [`Document::update`]. It brings the page's
//! [`Frame`] (styles, boxes and a [`DisplayList`]) up to date, doing only the work a change needs, and returns the
//! [`Damage`]: what there is to draw again. Then draw it the way that suits you:
//!
//! - [`gpu`] (feature `wgpu`) draws it with your wgpu device, into your target, with your own passes (a game view,
//!   a forward-rendered model) wherever the page has a `<canvas>`, and the page's UI over them.
//! - [`render`] gives a renderer of your own the same draw data with no GPU API attached: buffers written as byte ranges,
//!   atlas coverage as rectangles, passes, and one shader in WGSL. Your backend owns the buffers and textures and replays
//!   the passes; [`gpu`] is that backend on wgpu.
//! - [`DisplayList`] is a short list of drawing commands, patched in place, with the ranges a change touched.
//! - [`Document::render`] draws a frame on the CPU, exactly: the reference every other renderer is checked against.
//! - [`Document::render_svg`] exports the frame as a standalone SVG with text as outlines.
//! - [`Document::shapes`] has each letter, box, border and path as curves with their place and color ([`shapes`]), to make
//!   something else of the page than a picture.
//! - [`surface`] (feature `surface`) draws into a window something else made, by its raw handle, such as an audio plugin's,
//!   and [`terminal`] (feature `terminal`) in a terminal: characters, or real pixels where it shows images.
//!
//! A [`Document`] can be on one thread and its renderer on another, kept in step by the [`FrameDelta`] each update records
//! ([`Document::record_delta`]) and the renderer's [`Mirror`] applies.
//!
//! # Features
//!
//! Without any, there's the document, layout and the CPU renderer, and no GPU or windowing code is compiled. These are the ones
//! to know first; [`Cargo.toml`](https://github.com/Azazel-Labs/Ruin/blob/main/crates/ruin/Cargo.toml) describes them all.
//!
//! | Feature | What it adds |
//! |---|---|
//! | `window` | A window that shows a page, on the GPU, or on the CPU where there's none: [`window`] |
//! | `window-software` | The same on the CPU alone, with no GPU code |
//! | `im` | Immediate mode: [`im`] |
//! | `widgets` | Widgets that follow your data: [`widgets`] |
//! | `derive` | A struct of yours as a page's values and handlers: [`bind`](mod@bind) |
//! | `rnx` | Pages in `.rnx` files: [`rnx`] |
//! | `wgpu` | The GPU renderer by itself, for your engine: [`gpu`] |
//! | `inspector` | Ctrl+Shift+W shows what each element is, and the line that made it |
//! | `access` | Screen readers |
//! | `cli` | The `ruin` command: `cargo install ruin --features cli,inspector` |
//!
//! # The stages underneath
//!
//! The other modules are the stages a [`Document`] runs, for what it doesn't wrap: [`dom`] (the elements and the markup
//! parser), [`style`] (CSS and the cascade), [`layout`], [`text`] (fonts, shaping, glyph outlines) and [`paint`] (display
//! lists and the CPU renderer).
//!
//! Working with a coding agent? [llms.txt](https://azazel-labs.github.io/Ruin/llms.txt) is an index of the documentation
//! and samples made for one, and this crate's folder has a copy for its own version.

// Lets code inside the crate, and what its macros write, name it `ruin` as users do.
#[allow(unused_extern_crates)]
extern crate self as ruin;

mod base64;
pub mod collections;
#[doc(hidden)]
pub mod cook;
pub mod document;
pub mod history;
#[doc(hidden)]
pub use ruin_css::atomic;
#[doc(hidden)]
pub use ruin_css::hash;
#[doc(hidden)]
pub use ruin_layout::flow;
#[cfg(feature = "screen")]
#[doc(hidden)]
pub mod screen;
#[cfg(feature = "settings")]
mod settings;

/// AccessKit, at the version the `access` feature builds against: for hosts of their own that hand
/// [`AccessTree::to_accesskit`]'s updates to its adapters.
#[cfg(feature = "access")]
pub use accesskit;
/// Rune, at the version the `rnx` feature builds against: for the types that an app has for its `.rnx` files.
#[cfg(feature = "rnx")]
pub use rune;
// The window speaks to screen readers through accesskit_winit; without the `window` feature the dependency
// is there for it all the same, as one feature turns both on.
#[cfg(all(feature = "access", not(feature = "window")))]
use accesskit_winit as _;
pub use document::*;
// The ones most programs name, on the documentation's front page too; the glob has the rest.
#[doc(inline)]
pub use document::{Damage, Diagnostic, Document, Event, EventKind, Frame, Image, Input, NodeId, Rect, Viewport};

#[doc(inline)]
pub use ruin_css::dom;
#[doc(inline)]
pub use ruin_css::{Change, SetError};
#[doc(inline)]
pub use ruin_layout::jobs;
#[doc(inline)]
pub use ruin_layout::layout;
#[doc(hidden)]
pub mod packed;
pub mod pages;
pub mod render;
pub mod shapes;
pub mod svg;
#[doc(inline)]
pub use ruin_css::style;
#[cfg(feature = "surface")]
pub mod surface;
pub mod test;
#[doc(inline)]
pub use ruin_layout::text;
#[doc(inline)]
pub use ruin_paint::epaper;
#[doc(hidden)]
pub use ruin_paint::image;
#[doc(inline)]
pub use ruin_paint::paint;

// The one wgpu that `gpu` draws with: the newer, when both are on.
#[cfg(all(feature = "wgpu-30", not(feature = "wgpu")))]
extern crate wgpu_30 as wgpu;

#[cfg(any(feature = "wgpu", feature = "wgpu-30"))]
pub mod gpu;

#[cfg(feature = "components")]
pub use ruin_macros::css;
#[cfg(any(feature = "components", feature = "derive"))]
#[doc(hidden)]
pub use ruin_macros::packed as __pack;
#[cfg(feature = "components")]
#[doc(hidden)]
pub use ruin_macros::page as __page;

/// A [`Document`] of a page that's in the program: `ruin::page!("menu.html")`, a path from the source file as
/// `include_str!` takes it.
///
/// The page, its component files and its linked and imported style sheets are put in the program and cooked as it compiles
/// ([`cook`]), so opening it parses nothing. An error in any of them is a compile error, with its file and line. Give it
/// its images, animations and fonts as one from [`Document::from_html`]: [`Document::wanted_images`] and its kin name them.
///
/// ```no_run
/// # #[cfg(any())]
/// let mut doc = ruin::page!("../ui/menu.html");
/// ```
#[cfg(feature = "components")]
#[macro_export]
macro_rules! page {
    ($path:literal) => {
        $crate::__page! { $crate; $path }
    };
}

#[cfg(any(feature = "window", feature = "window-software"))]
pub mod window;

#[cfg(feature = "winit")]
pub mod winit;

#[cfg(all(feature = "terminal", any(unix, windows)))]
pub mod terminal;

#[cfg(feature = "im")]
pub mod im;

#[cfg(feature = "bind")]
pub mod bind;

#[cfg(feature = "rnx")]
pub mod rnx;

#[cfg(feature = "cast")]
pub mod cast;

#[cfg(feature = "script")]
pub mod script;

#[cfg(feature = "components")]
pub mod components;

// The programs in docs/start.md compile (`cargo test --doc`).
#[cfg(all(doctest, feature = "window", feature = "im", feature = "widgets", feature = "derive"))]
#[doc = include_str!("../../../docs/start.md")]
mod start {}
// As are those in docs/rnx.md.
#[cfg(all(doctest, feature = "window", feature = "rnx"))]
#[doc = include_str!("../../../docs/rnx.md")]
mod rnx_guide {}

pub mod fx;
#[cfg(any(feature = "reflector", feature = "remote"))]
mod outline;
#[cfg(feature = "reflector")]
pub mod reflector;
#[cfg(feature = "remote")]
pub mod remote;
#[cfg(feature = "widgets")]
pub mod widgets;
