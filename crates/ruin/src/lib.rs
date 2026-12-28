//! Ruin, a fast UI system for games and apps, styled with HTML and CSS conventions and built for agents to write.
//!
//! This crate is all of Ruin. A [`Document`] holds a page, its style sheets and fonts; [`Document::update`] brings
//! its [`Frame`] (computed styles, boxes and a [`DisplayList`]) up to date doing only the work a change needs, and
//! returns the [`Damage`] a renderer has to redraw. Every problem along the way is a [`Diagnostic`] with a code, a
//! source span and usually a fix.
//!
//! The [guide](https://github.com/Azazel-Labs/Ruin/blob/main/docs/guide.md) has the rest. Coding agents: start at
//! [llms.txt](https://azazel-labs.github.io/Ruin/llms.txt), an index of the documentation, the samples and the engine
//! integrations. This crate's folder has a copy for its own version.
//!
//! What draws the page is yours to choose:
//!
//! - [`render`](Document::render) draws a frame on the CPU, exactly: the reference every other renderer is checked
//!   against.
//! - [`gpu`] (feature `wgpu`) draws it with your wgpu device, into your target, with your own passes (a game view,
//!   a forward-rendered model) wherever the page has a `<canvas>`, and the page's UI drawn over them.
//! - [`render`] gives a renderer of your own (an engine's, a console's, Unreal's) the GPU renderer's draw data
//!   with no GPU API attached: buffers written as byte ranges, atlas coverage as rectangles, passes, and one
//!   shader in WGSL. Your backend owns the buffers and textures and replays the passes; [`gpu`] is that backend on
//!   wgpu.
//! - Or read the [`DisplayList`] yourself: a short list of drawing commands, patched in place, with the ranges a
//!   change touched.
//! - Or make something else of the page than a picture: [`Document::shapes`] has each letter, box, border and path it
//!   draws, as curves with their place and color ([`shapes`]).
//! - [`window`] (feature `window`, on the GPU with the CPU renderer as fallback, or `window-software`, on the CPU
//!   alone) opens a live-reloading window, with the page and renderer each on a thread of their own, or together on
//!   the window thread. With `linux-console-kms` it needs no window system on Linux: the page goes straight on the
//!   screen.
//! - `surface` (feature `surface`) draws it on the CPU into a window something else made, by its raw handle: an audio
//!   plugin's, or one from another windowing library.
//! - `terminal` (feature `terminal`) shows the page in a terminal: characters, or real pixels where it shows images.
//!
//! What writes the page is yours to choose too: markup and CSS, edits from Rust ([`Document::set_text`],
//! [`Document::insert_template`] and the rest), or `im` (feature `im`), which builds it from Rust code every
//! frame, as with Dear ImGui, and changes only what changed.
//!
//! Any part runs on a thread of its own: a [`Document`] on one, a renderer on another, kept in step by the
//! [`FrameDelta`] each update records ([`Document::record_delta`]) and the renderer's [`Mirror`] applies.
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
//! The modules below are the stages under the document, for what it doesn't wrap: [`dom`] (the node arena and the
//! markup parser), [`style`] (CSS and the cascade), [`layout`], [`text`] (fonts, shaping, glyph outlines) and
//! [`paint`] (display lists and the CPU renderer). [`render`] is the GPU renderer's core, under every backend.

// Lets code inside the crate, and what its macros write, name it `ruin` as users do.
#[allow(unused_extern_crates)]
extern crate self as ruin;

#[doc(hidden)]
pub mod cook;
pub mod document;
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
// The window speaks to screen readers through accesskit_winit; without the `window` feature the dependency
// is there for it all the same, as one feature turns both on.
#[cfg(all(feature = "access", not(feature = "window")))]
use accesskit_winit as _;
pub use document::*;

#[doc(inline)]
pub use ruin_css::dom;
#[doc(inline)]
pub use ruin_css::{Change, SetError};
#[doc(inline)]
pub use ruin_layout::jobs;
#[doc(inline)]
pub use ruin_layout::layout;
pub mod render;
pub mod shapes;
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
#[cfg(feature = "components")]
#[doc(hidden)]
pub use ruin_macros::page as __page;

/// A [`Document`] of a page that's in the program: `ruin::page!("menu.html")`, a path from the source file as
/// `include_str!` takes it.
///
/// The page, and the style sheets it links to or that those import, are put in the program and cooked as it compiles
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

#[cfg(feature = "cast")]
pub mod cast;

#[cfg(feature = "script")]
pub mod script;

#[cfg(feature = "components")]
pub mod components;

pub mod fx;
#[cfg(any(feature = "reflector", feature = "remote"))]
mod outline;
#[cfg(feature = "reflector")]
pub mod reflector;
#[cfg(feature = "remote")]
pub mod remote;
#[cfg(feature = "widgets")]
pub mod widgets;
