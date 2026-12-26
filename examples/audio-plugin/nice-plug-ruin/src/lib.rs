//! Ruin as the window of an audio plugin made with [nice-plug](https://codeberg.org/RustAudio/nice-plug): the editor
//! is a page of HTML and CSS, in the window the host gives it.
//!
//! The page says which parameter each part of it is about:
//!
//! - `data-param="cutoff"` on an element keeps its `--value` at the parameter's, from 0 to 1, for its CSS to turn a
//!   knob or fill a bar by. An element defined with [`Page::knob`] changes the parameter too: dragged up and down
//!   (with Shift, finely), by the wheel and the arrow keys, and back to its default by a double click.
//! - `data-param-text` on an element shows the parameter's value as text (`1.40 kHz`): the parameter it names, or the
//!   one of the nearest element around it with a `data-param`. In an `<input>`, a value can be typed.
//!
//! What isn't a parameter (a meter, a curve) is the plugin's to draw, in [`Page::animate`].
//!
//! Several editors in one process share nothing. The page is drawn on the thread the host runs its windows on, and only
//! while something in it changes; the few threads that help with a big drawing end with it.

mod editor;
mod keyboard;
mod knob;
mod loaded;
mod page;
mod params;
mod shown;
mod view;

pub use editor::{EditorSize, RuinEditor};
pub use page::Page;
