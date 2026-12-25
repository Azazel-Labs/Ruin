//! Ruin in Unreal: `URuinView`, a `UCLASS` written in Rust with Ferreal. It owns a Ruin [`Document`], loads an
//! HTML/CSS page into it, takes Unreal's input (the pointer, the wheel, keys, text, focus) and draws the page on
//! the GPU every frame with Ruin's paint shader, through the render-graph backend in the plugin's C++
//! (`RuinRender`).
//!
//! Its C++ parent, `URuinViewBase` (../Source/RuinUnreal), makes the Slate widget that shows the page and
//! calls the overrides here for each frame and input event; the methods of the [`ViewBase`] trait are how the Rust
//! hands it each frame's writes and passes. [`frame`] turns a `RenderCore` into those calls, [`keys`] Unreal's key
//! names into the UI Events names Ruin takes, and [`selftest`] checks the GPU's pixels against Ruin's CPU
//! renderer.

use ferreal::prelude::*;
use ruin::dom::NodeKind;
use ruin::{
    Button, Document, Input, KeyEvent, KeyOutcome, Modifiers, NodeId, Pointer, Response, User, Viewport, WHEEL_LINE,
};

pub mod effects;
pub mod frame;
#[cfg(feature = "inspector")]
mod inspector;
pub mod keys;
pub mod selftest;

use frame::Surface;

ferreal::module!();

/// Methods of the hand-written C++ parent, `URuinViewBase`, that the Rust calls.
#[cpp_base(class = "URuinViewBase", include = "RuinViewBase.h")]
pub trait ViewBase {
    /// Starts a frame for `slot`'s render target (`width` by `height` pixels, made or resized to fit): the
    /// buffers' capacities, the atlases' sides (and the mask atlas's layers) and the layer targets' sizes (width, height, ...).
    #[allow(clippy::too_many_arguments)]
    fn begin_frame(
        &self,
        slot: i32,
        width: i32,
        height: i32,
        capacities: &[u32],
        atlas_size: i32,
        atlas_layers: i32,
        image_atlas_size: i32,
        targets: &[u32],
    );
    /// Copies `data` to `offset` in buffer `buffer` (the contract's numbering).
    fn write_buffer(&self, buffer: i32, offset: u32, data: &[u8]);
    /// Copies texels to layer `layer` of the atlas (`image` false, a byte each) or to the image atlas (four each).
    #[allow(clippy::too_many_arguments)]
    fn write_texels(&self, image: bool, layer: i32, x: i32, y: i32, width: i32, height: i32, pixels: &[u8]);
    /// The frame's passes, flattened (see [`frame::encode_passes`]).
    fn set_passes(&self, passes: &[u32]);
    /// Hands the frame to the render thread, which draws it into the slot's render target.
    fn submit_frame(&self);
    /// The slot's render target as the GPU drew it: RGBA, premultiplied, rows top to bottom. Waits for the GPU.
    fn read_pixels(&self, slot: i32) -> Vec<u8>;
    /// Native surface placement, host clipping and load-preservation regression checks.
    fn check_surface(&self, slot: i32) -> bool;
    /// Lets go of a slot's render target and GPU buffers.
    fn release_slot(&self, slot: i32);
    /// The cursor to show over the view: see [`cursor_shape`].
    fn set_cursor(&self, cursor: i32);
}

/// The slot the view shows.
pub(crate) const SHOWN: i32 = 0;

/// A page drawn by Ruin: an HTML/CSS document, shown in Unreal's viewport and drawn on the GPU.
#[uclass(
    parent = "URuinViewBase",
    include = "RuinViewBase.h",
    BlueprintType,
    meta(DisplayName = "Ruin View"),
    bases(ViewBase)
)]
pub struct RuinView {
    /// Rust state: the page, once one is open.
    page: Option<Box<Page>>,
}

/// An open page and what draws it.
struct Page {
    doc: Document,
    surface: Surface,
    #[cfg(feature = "inspector")]
    inspector: inspector::Inspector,
    /// The view's size in pixels and its pixels per CSS pixel, from the last frame.
    size: (u32, u32),
    scale: f32,
    /// Presses of the page's `#add` button, the demo's counter.
    clicks: u32,
}

#[uclass_impl]
impl RuinView {
    /// Opens the HTML file at `path` (its style sheets, images and fonts load from beside it). Returns whether it
    /// opened; the reason it didn't goes to the log.
    #[uoverride]
    fn open_page(&mut self, path: &str) -> bool {
        match Document::open(path) {
            Ok(mut doc) => {
                crate::effects::register(&mut doc);
                #[cfg(feature = "inspector")]
                if self.page.as_ref().is_some_and(|p| p.inspector.visible()) {
                    self.release_slot(inspector::SLOT);
                }
                self.page = Some(Box::new(Page {
                    doc,
                    surface: Surface::new(),
                    #[cfg(feature = "inspector")]
                    inspector: Default::default(),
                    size: (0, 0),
                    scale: 1.0,
                    clicks: 0,
                }));
                ferreal::info!("Ruin: opened {path}");
                true
            }
            Err(e) => {
                ferreal::error!("Ruin: can't open {path}: {e}");
                false
            }
        }
    }

    /// Resolves a markup ID in the current page; zero means missing. IDs must be resolved again after reload.
    #[uoverride]
    fn find_element(&self, id: &str) -> u64 {
        self.page
            .as_ref()
            .and_then(|p| p.doc.element_by_id(id))
            .map_or(0, |n| n.to_bits())
    }

    /// Sets the text of the element with `id`. Returns whether the page has one, as the next two do.
    #[uoverride]
    fn set_element_text(&mut self, id: &str, text: &str) -> bool {
        self.change(id, |doc, node| {
            fill(doc, node, text);
        })
    }

    /// Puts the class `name` on the element with `id`, or takes it off.
    #[uoverride]
    fn set_element_class(&mut self, id: &str, name: &str, on: bool) -> bool {
        self.change(id, |doc, node| {
            doc.set_class(node, name, on);
        })
    }

    /// Sets an attribute of the element with `id`, `style` say. What it shows changes with the view's next frame.
    #[uoverride]
    fn set_element_attribute(&mut self, id: &str, name: &str, value: &str) -> bool {
        self.change(id, |doc, node| {
            doc.set_attr(node, name, Some(value));
        })
    }

    /// Every frame the view is on screen: brings the page up to date for the view's size and clock, and draws
    /// it. `width` and `height` are pixels; `scale` is pixels per CSS pixel (Slate's DPI scale).
    #[uoverride]
    fn tick_view(&mut self, width: i32, height: i32, scale: f32, time: f64) {
        let Some(mut page) = self.page.take() else { return };
        let size = (width.max(1) as u32, height.max(1) as u32);
        let scale = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
        page.size = size;
        page.scale = scale;
        page.doc.set_time(time);
        let damage = page.doc.update(Viewport {
            width: size.0 as f32 / scale,
            height: size.1 as f32 / scale,
            auto_height: false,
        });
        #[cfg(feature = "inspector")]
        let changed = damage != ruin::Damage::None;
        page.surface.follow(&mut page.doc, damage, scale, size);
        page.surface.send(self, SHOWN, size);
        #[cfg(feature = "inspector")]
        {
            let drawn = page.surface.list().map(|list| (&page.surface.core, list));
            page.inspector.frame(self, &mut page.doc, drawn, size, scale, changed);
        }
        self.set_cursor(cursor_shape(page.cursor()));
        self.page = Some(page);
    }

    /// The pointer: `phase` 0 moved, 1 a button down, 2 a button up, 3 left the view; at (`x`, `y`) in Slate
    /// units from the view's top-left corner, which are CSS pixels; `button` 0 to 4 (primary, secondary, middle,
    /// back, forward). Returns whether the page took it, so what it didn't goes on to the game.
    #[uoverride]
    fn pointer_input(&mut self, phase: i32, x: f32, y: f32, button: i32) -> bool {
        let Some(mut page) = self.page.take() else { return false };
        let pointer = Pointer::mouse(x, y);
        let button = match button {
            1 => Button::Secondary,
            2 => Button::Middle,
            3 => Button::Back,
            4 => Button::Forward,
            _ => Button::Primary,
        };
        let input = match phase {
            1 => Input::PointerDown { pointer, button },
            2 => Input::PointerUp { pointer, button },
            3 => Input::PointerLeave(pointer),
            _ => Input::PointerMove(pointer),
        };
        let response = page.input(self, input);
        page.act(response);
        self.page = Some(page);
        response.is_none_or(|r| r.taken)
    }

    /// The wheel, in notches (lines): positive `dy` scrolls down.
    #[uoverride]
    fn wheel_input(&mut self, dx: f32, dy: f32) -> bool {
        let Some(mut page) = self.page.take() else { return false };
        let response = page.input(
            self,
            Input::Wheel {
                dx: dx * WHEEL_LINE,
                dy: dy * WHEEL_LINE,
            },
        );
        self.page = Some(page);
        response.is_none_or(|r| r.taken || r.unscrolled != (dx * WHEEL_LINE, dy * WHEEL_LINE))
    }

    /// A key down or up: Unreal's name for it (`"A"`, `"Enter"`, `"Left"`), the character it types on the user's
    /// layout (empty when none), and the modifiers held (1 Shift, 2 Ctrl, 4 Alt, 8 Command).
    #[uoverride]
    fn key_input(&mut self, key: &str, character: &str, down: bool, repeat: bool, mods: i32) -> bool {
        let Some(mut page) = self.page.take() else { return false };
        let shift = mods & 1 != 0;
        let (name, code) = keys::key_names(key, character, shift);
        let event = if down {
            KeyEvent::down(&name, code)
        } else {
            KeyEvent::up(&name, code)
        };
        let event = event
            .with_mods(Modifiers::new(shift, mods & 2 != 0, mods & 4 != 0, mods & 8 != 0))
            .repeated(repeat);
        let response = page.input(self, Input::Key(event));
        page.act(response);
        self.page = Some(page);
        response.is_none_or(|r| r.taken)
    }

    /// Text typed: what a key typed, after its key event.
    #[uoverride]
    fn text_input(&mut self, text: &str) -> bool {
        let Some(mut page) = self.page.take() else { return false };
        let text: String = text.chars().filter(|c| !c.is_control()).collect();
        let response = page.input(self, Input::Text(&text));
        self.page = Some(page);
        response.is_none_or(|r| r.taken)
    }

    /// The view got or lost the keyboard's focus: losing it lets go of what was pressed.
    #[uoverride]
    fn focus_changed(&mut self, focused: bool) {
        if !focused && let Some(mut page) = self.page.take() {
            page.input(self, Input::Blur);
            self.page = Some(page);
        }
    }

    /// Draws Ruin's test pages on the GPU, frame after frame with changes between, and compares each frame with
    /// Ruin's CPU renderer; then the page on screen, as last drawn. Returns one line: `PASS ...` or `FAIL ...`.
    #[uoverride]
    fn run_selftest(&mut self) -> String {
        let mut page = self.page.take();
        let report = selftest::run(
            self,
            page.as_deref_mut()
                .map(|p| (&mut p.doc, &mut p.surface, p.size, p.scale)),
        );
        #[cfg(feature = "inspector")]
        let report = match inspector::selftest::run(self) {
            Ok(detail) => format!("{report} {detail}"),
            Err(why) => format!("FAIL inspector: {why}; {report}"),
        };
        self.page = page;
        report
    }
}

impl RuinView {
    fn change(&mut self, id: &str, change: impl FnOnce(&mut Document, NodeId)) -> bool {
        let Some(page) = &mut self.page else { return false };
        let Some(node) = page.doc.element_by_id(id) else {
            return false;
        };
        change(&mut page.doc, node);
        true
    }
}

/// Sets an element's text, giving it some when it had none.
fn fill(doc: &mut Document, node: NodeId, text: &str) {
    let tree = doc.tree();
    let has_text = tree
        .children(node)
        .any(|n| tree.get(n).is_some_and(|n| matches!(n.kind, NodeKind::Text(_))));
    if has_text {
        doc.set_text(node, text);
    } else if !text.is_empty() {
        let escaped = text.replace('&', "&amp;").replace('<', "&lt;");
        // The element is on the page, and text always parses.
        let _ = doc.insert_html(node, None, &escaped);
    }
}

impl Page {
    /// None means the inspector consumed the event; it never exposes overlay nodes as page outcomes.
    fn input(&mut self, _base: &impl ViewBase, input: Input<'_>) -> Option<Response> {
        #[cfg(feature = "inspector")]
        if self.inspector.input(_base, &mut self.doc, input) {
            return None;
        }
        Some(self.doc.input(User::FIRST, input))
    }

    fn cursor(&self) -> &str {
        #[cfg(feature = "inspector")]
        if let Some(cursor) = self.inspector.cursor() {
            return cursor;
        }
        self.doc.cursor(User::FIRST)
    }

    /// What the demo page does with what the user did: its `#add` button counts presses into `#count`.
    fn act(&mut self, response: Option<Response>) {
        let Some(Response {
            outcome: KeyOutcome::Activated(node),
            ..
        }) = response
        else {
            return;
        };
        if self.doc.element_by_id("add") == Some(node) {
            self.clicks += 1;
            if let Some(count) = self.doc.element_by_id("count") {
                self.doc.set_text(count, &self.clicks.to_string());
            }
        }
    }
}

/// The cursor for a CSS `cursor` value, as `URuinViewBase::SetCursor` takes it: 0 the default arrow, 1 a hand,
/// 2 a text beam, 3 crosshairs, 4 a four-way arrow, 5 not allowed, 6 left-right, 7 up-down, 8 a grabbing hand,
/// 9 none.
pub fn cursor_shape(css: &str) -> i32 {
    match css {
        "pointer" => 1,
        "text" | "vertical-text" => 2,
        "crosshair" | "cell" => 3,
        "move" | "all-scroll" => 4,
        "not-allowed" | "no-drop" => 5,
        "ew-resize" | "col-resize" | "e-resize" | "w-resize" => 6,
        "ns-resize" | "row-resize" | "n-resize" | "s-resize" => 7,
        "grab" | "grabbing" => 8,
        "none" => 9,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use ruin::{Document, Viewport};

    /// The demo page the example opens parses with no diagnostics and draws something.
    #[test]
    fn the_demo_page_has_no_diagnostics() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../Pages/demo.html");
        let mut doc = Document::open(path).expect("Pages/demo.html opens");
        crate::effects::register(&mut doc);
        doc.update(Viewport {
            width: 1280.0,
            height: 720.0,
            auto_height: false,
        });
        let diagnostics = doc.diagnostics();
        assert!(diagnostics.is_empty(), "{}", doc.render_diagnostics(&diagnostics));
        let frame = doc.current().expect("a frame");
        assert!(!frame.display_list.cmds.is_empty() && !frame.display_list.glyphs.is_empty());
    }
}
