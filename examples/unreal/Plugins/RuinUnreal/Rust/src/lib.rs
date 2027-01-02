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
use ruin::document::{AccessAction, Key, Pointing};
use ruin::dom::NodeKind;
use ruin::layout::Rect;
use ruin::style::Bend;
use ruin::text::TextFields;
use ruin::{
    Button, Change, Document, FocusFrom, Input, KeyEvent, KeyOutcome, Modifiers, Narrator, NodeId, PadAxis, PadButton,
    PadKind, PageFiles, Pointer, Response, Spoken, Takes, User, Viewport, WHEEL_LINE,
};
use ruin_capi::document::RuinDocument;

mod controls;
pub mod data;
pub mod effects;
mod files;
pub mod frame;
#[cfg(test)]
mod host;
#[cfg(feature = "inspector")]
mod inspector;
pub mod keys;
mod language;
mod scenes;
pub mod selftest;
pub mod shapes;
mod textures;
mod touch;

use controls::Controls;
use data::PageData;
use files::Files;
use frame::Surface;
use language::Language;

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
    /// Makes picture `id` a texture of its own, of RGBA8 (`format` 0) or BC1 to BC7 blocks (their number). With a `key`,
    /// it's the texture the game gave under that one instead: the mip level of it that's `width` by `height`.
    fn write_picture(&self, id: u32, width: i32, height: i32, format: i32, key: u64, pixels: &[u8]);
    /// Lets go of the textures of pictures nothing draws any more.
    fn drop_pictures(&self, ids: &[u32]);
    /// Copies `data` to `offset` in buffer `buffer` of the 3D views', made `size` bytes big the first time, of indices or of
    /// vertices.
    fn write_view_buffer(&self, buffer: u32, size: u32, index: bool, offset: u32, data: &[u8]);
    /// The 3D views to draw (see [`frame::encode_views`]), their uniforms, and the buffers nothing draws with any more.
    fn set_views(&self, drops: &[u32], uniforms: &[f32], views: &[u32]);
    /// For the selftest: how many 3D views the graphics card has drawn for a slot.
    fn views_drawn(&self, slot: i32) -> u32;
    /// Whether the graphics card reads BC1 to BC7, so that pictures made of them stay as they are.
    fn reads_blocks(&self) -> bool;
    /// Whether the page is drawn straight into the scene, as a panel in it.
    fn in_world(&self) -> bool;
    /// Whether the page is told what the player set in their system: less motion, more contrast and so on.
    fn follows_user_settings(&self) -> bool;
    /// The size from which text is drawn from distance fields, that from which scaled or turned text is, and how many of
    /// their texels an em is.
    fn text_fields_from(&self) -> f32;
    fn text_fields_zoomed_from(&self) -> f32;
    fn text_fields_em(&self) -> f32;
    /// Whether the game has a voice that's told what to say of the page.
    fn reads_aloud(&self) -> bool;
    /// A line for that voice, and whether it cuts off the one before: the C++ tells the game once the view is let go of.
    fn said(&self, text: &str, interrupts: bool, language: &str);
    /// The game's textures for pictures (`SetImageTexture`) that are new or another size since the last call, or `all`
    /// of them: see [`textures::flush`].
    fn image_textures(&self, all: bool) -> String;
    /// For the selftest: gives the page a texture as the game would, of `pixels` (BGRA8, sRGB, with three mip levels) or,
    /// with none, what a slot last drew; a `slot` below 0 and no pixels take it back.
    fn test_texture(&self, src: &str, slot: i32, width: i32, height: i32, pixels: &[u8]);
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
    /// An element's `on:...` called a handler, with its arguments as a JSON array: the C++ runs it once the view
    /// is let go of.
    fn handler_called(&self, name: &str, args: &str);
    /// What's in the file at `path`, wherever Unreal finds it, or nothing.
    fn read_file(&self, path: &str) -> Vec<u8>;
    /// When the file at `path` was last changed, in Unreal's ticks, or 0 when there's none.
    fn file_time(&self, path: &str) -> u64;
    /// Whether pages open again when their files change: not in a game that ships.
    fn watches_files(&self) -> bool;
    /// The page opened again, as its files changed: the C++ tells the game once the view is let go of.
    fn page_reloaded(&self);
    /// Another number once any text of the game's may be another, as when the player picks a language.
    fn text_revision(&self) -> u32;
    /// The language the game's texts are in, or nothing while it has no translation to the player's.
    fn language(&self) -> String;
    /// What the game says for one of Ruin's own words.
    fn word(&self, word: &str) -> String;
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
    /// Rust state: the game's values for the page's markup, and the handlers it calls.
    data: PageData,
    /// Rust state: the elements the game draws itself.
    controls: Controls,
    /// Rust state: what finds the lines to read aloud, and whether it did in the last frame.
    narrator: Narrator,
    reading: bool,
    /// Rust state: how many pages it has opened.
    opened: u64,
    /// Rust state: whether the C++ gives the page its values, from an object of the game's (`Bind`), and not `data`.
    bound: bool,
    /// Rust state: what its pages keep of the input, each as it's opened.
    takes: Takes,
}

/// An open page and what draws it.
struct Page {
    /// The C++ has its address (`page_address`), which stays: a `Page` is always in its box.
    doc: RuinDocument,
    files: Files,
    /// Whether the game changed the page since the last frame, and may have named another file.
    changed: bool,
    /// Whether its markup was filled in with an object of the game's (`bound_page`).
    filled: bool,
    surface: Surface,
    #[cfg(feature = "inspector")]
    inspector: inspector::Inspector,
    /// The view's size in pixels and its pixels per CSS pixel, from the last frame.
    size: (u32, u32),
    scale: f32,
    /// Presses of the page's `#add` button, the demo's counter.
    clicks: u32,
    /// Whether the document has been told of the game's textures.
    told: bool,
    /// What the last frame drew, when the game last asked for its shapes.
    shapes: shapes::Shapes,
    language: Language,
}

#[uclass_impl]
impl RuinView {
    /// Opens the HTML file at `path` (its style sheets, images and fonts load from beside it). Returns whether it
    /// opened; the reason it didn't goes to the log.
    #[uoverride]
    fn open_page(&mut self, path: &str) -> bool {
        self.open(path).is_some()
    }

    /// The words of the page at `path`, for Unreal's localization to gather: see [`language::gathered`]. `page` is what the
    /// page is called there.
    #[uoverride]
    fn gather_page(&self, path: &str, page: &str) -> String {
        match PageFiles::open(path, |file| files::read(self, file)) {
            Ok((doc, _)) => language::gathered(&doc, page),
            Err(e) => {
                ferreal::error!("Ruin: can't gather the words of {path}: {e}");
                String::new()
            }
        }
    }

    /// Ruin's own words, for the same.
    #[uoverride]
    fn gather_words(&self) -> String {
        language::gathered_words()
    }

    /// Cooks the page at `path` for a packaged game, whose cook puts it beside the page. Nothing when it can't be read; what's
    /// wrong with the page goes to the log.
    #[uoverride]
    fn cook_page(&self, path: &str) -> Vec<u8> {
        match files::cook(self, path) {
            Ok((bytes, wrong)) => {
                if let Some(wrong) = wrong {
                    ferreal::warn!("Ruin: {wrong}");
                }
                bytes
            }
            Err(e) => {
                ferreal::error!("Ruin: can't cook {path}: {e}");
                Vec::new()
            }
        }
    }

    /// The node of the element with this `id`, or 0 without one: ask again when the page was opened again. Everywhere a view takes
    /// an `id`, the row of a list has a name too: the list's `id`, a space and the row's `data-key`, as `shop potion`.
    #[uoverride]
    fn find_element(&self, id: &str) -> u64 {
        self.page
            .as_ref()
            .and_then(|p| named(&p.doc, id))
            .map_or(0, |n| n.to_bits())
    }

    /// Sets the text of the element with `id`. Returns whether the page has one, as the next three do.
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

    /// Sets one CSS property of the element with `id`, a bar's `width` say, and leaves the rest of its `style`. An empty
    /// value takes it away. False too for one that Ruin doesn't take, with the reason in the log.
    #[uoverride]
    fn set_element_style(&mut self, id: &str, property: &str, value: &str) -> bool {
        let mut taken = true;
        self.change(id, |doc, node| {
            if let Change::Failed(why) = doc.set_style(node, property, Some(value)) {
                ferreal::error!("Ruin: {why}");
                taken = false;
            }
        }) && taken
    }

    /// Adds a style sheet to the page after its own, or replaces the one added under `name` before, and what it changes
    /// moves as the page's transitions say. One with nothing in it takes the last one's rules away. It lasts until another
    /// page opens, or this one again. Returns whether the page took all of it: false with no page open, and for CSS with an
    /// error in it, which the log has, though the rest of it counts.
    #[uoverride]
    fn set_stylesheet(&mut self, name: &str, css: &str) -> bool {
        let Some(page) = &mut self.page else { return false };
        page.changed = true;
        let taken = files::style(&mut page.doc, name, css);
        if let Err(why) = &taken {
            ferreal::warn!("Ruin: {why}");
        }
        taken.is_ok()
    }

    /// Sets an attribute of the element with `id`. What it shows changes with the view's next frame.
    #[uoverride]
    fn set_element_attribute(&mut self, id: &str, name: &str, value: &str) -> bool {
        self.change(id, |doc, node| {
            doc.set_attr(node, name, Some(value));
        })
    }

    /// Shows a 3D scene in the element with `id`, in place of the one it had: `markup` is a `<scene>` of shapes, as Ruin's
    /// guide describes. With none, the scene is taken away. What's wrong in it goes to the log, and the rest of it shows.
    #[uoverride]
    fn set_element_scene(&mut self, id: &str, markup: &str) -> bool {
        self.change(id, |doc, node| {
            if let Err(why) = scenes::set(doc, node, id, markup) {
                ferreal::warn!("Ruin: {why}");
            }
        })
    }

    /// Looks at the scene in the element with `id` from `eye` toward `target`, `fov` degrees of it from the view's top to its
    /// bottom. These are places in the scene, whose y is up.
    #[uoverride]
    fn set_element_camera(&mut self, id: &str, eye: Vector3, target: Vector3, fov: f32) -> bool {
        self.change(id, |doc, node| scenes::look(doc, node, eye, target, fov))
    }

    /// Sets a property of the node named `node` of an element's scene, as in its markup: `fill`, `stroke`, `opacity`.
    /// False, with the reason in the log, when that isn't one.
    #[uoverride]
    fn set_scene_property(&mut self, id: &str, node: &str, name: &str, value: &str) -> bool {
        let mut set = Err("no such element".to_owned());
        self.change(id, |doc, view| set = scenes::set_property(doc, view, node, name, value));
        if let Err(why) = &set {
            ferreal::warn!("Ruin: {name} of {node} in {id}: {why}");
        }
        set.is_ok()
    }

    /// Moves a node of an element's scene to `at` in its group, turned `degrees` round `axis` and scaled.
    #[uoverride]
    fn place_scene_node(
        &mut self,
        id: &str,
        node: &str,
        at: Vector3,
        axis: Vector3,
        degrees: f32,
        scale: Vector3,
    ) -> bool {
        let mut placed = false;
        self.change(id, |doc, view| {
            placed = scenes::place_node(doc, view, node, at, (axis, degrees), scale);
        });
        placed
    }

    /// The name of the node drawn at (`x`, `y`) of the page, in CSS pixels, in an element's scene, or of the nearest group
    /// around it that has one. Empty for none.
    #[uoverride]
    fn scene_node_at(&self, id: &str, x: f32, y: f32) -> String {
        self.page
            .as_ref()
            .and_then(|p| scenes::node_at(&p.doc, named(&p.doc, id)?, x, y))
            .unwrap_or_default()
    }

    /// Gives the page's markup a value, as JSON: `{{gold}}` shows it, `{{if gold &gt; 0}}` tests it, and
    /// `{{for item in shop}}` makes a row for each object of an array, showing `{{item.name}}`. The page has it in the
    /// next frame, and the same value again costs next to nothing. The values stay when another page opens. False, with
    /// the reason in the log, when it isn't JSON or markup can't read the name.
    #[uoverride]
    fn set_data(&mut self, name: &str, json: &str) -> bool {
        match self.data.set(name, json) {
            Ok(()) => true,
            Err(why) => {
                ferreal::error!("Ruin: {why}");
                false
            }
        }
    }

    /// The value of `name` as JSON, or what the user made of it since in a control bound to it, up to their last input.
    /// Empty when `SetData` never gave it one, even with a control bound to it.
    #[uoverride]
    fn get_data(&mut self, name: &str) -> String {
        self.data.get(name, self.page.as_ref().map(|p| &*p.doc))
    }

    /// Lets the page's markup call `name`: `SetHandler` in the C++ calls this, and has what it runs.
    #[uoverride]
    fn name_handler(&mut self, name: &str) -> bool {
        self.data.handler(name)
    }

    /// Which page it is that the C++ gives an object of the game's values (`Bind`), counted from 1, or 0 with none open. A page
    /// whose files changed opens again first, so that it's never drawn with nothing in it. So does one that's `new_to` the
    /// object, when its markup was already filled in with other values.
    #[uoverride]
    fn bound_page(&mut self, new_to: bool) -> u64 {
        self.follow_files();
        if new_to && self.page.as_ref().is_some_and(|p| p.filled || self.data.is_bound()) {
            self.open_again();
        }
        self.bound = true;
        let Some(page) = &mut self.page else { return 0 };
        page.filled |= new_to;
        self.opened
    }

    /// That page's address, a `RuinDocument*`, or 0. It stays until another page opens, and the C++ uses it only between calls
    /// here, never during one.
    #[uoverride]
    fn page_address(&mut self) -> u64 {
        self.page
            .as_mut()
            .map_or(0, |p| std::ptr::from_mut::<RuinDocument>(&mut p.doc) as u64)
    }

    /// The C++ gave the page new values, which may name files, or `on` is false and it's done giving it any.
    #[uoverride]
    fn bound_values(&mut self, on: bool) {
        self.bound = on;
        if on && let Some(page) = &mut self.page {
            page.changed = true;
        }
    }

    /// Moves the focus to the element with `id`, as a gamepad or the keyboard would, or off the page when `id` is empty.
    /// Returns whether it moved there.
    #[uoverride]
    fn focus_element(&mut self, id: &str) -> bool {
        let Some(page) = &mut self.page else { return false };
        let node = named(&page.doc, id);
        (id.is_empty() || node.is_some()) && page.doc.focus(User::FIRST, node, FocusFrom::Keyboard).changed()
    }

    /// Where the element with `id` was drawn in the last frame, transforms and scrolling included: x, y, width and
    /// height in CSS pixels. Empty when the page has none, or doesn't show it.
    #[uoverride]
    fn drawn_rect(&self, id: &str) -> Vec<f32> {
        self.page
            .as_ref()
            .and_then(|p| p.doc.drawn_rect(named(&p.doc, id)?))
            .map_or_else(Vec::new, |r| vec![r.x, r.y, r.w, r.h])
    }

    /// What the last frame drew, as shapes: 21 numbers for each letter, box, border and path, from the first drawn to the
    /// last (see `FRuinShape`, which `GetShapes` makes of them).
    #[uoverride]
    fn shape_numbers(&mut self) -> Vec<f32> {
        let Some(page) = &mut self.page else { return Vec::new() };
        page.shapes = shapes::Shapes::of(&mut page.doc);
        page.shapes.numbers()
    }

    /// The elements `shape_numbers` told of, a line each: the nearest `id`, a tab, and `tag#id.class`.
    #[uoverride]
    fn shape_elements(&self) -> String {
        self.page.as_ref().map_or_else(String::new, |p| p.shapes.names(&p.doc))
    }

    /// The curves around one of the shapes `shape_numbers` told of, by its place among them (see `FRuinOutline`).
    #[uoverride]
    fn shape_outline(&self, index: i32) -> Vec<f32> {
        let index = usize::try_from(index).ok();
        self.page
            .as_ref()
            .and_then(|p| Some(p.shapes.outline(index?)))
            .unwrap_or_default()
    }

    /// Says the game draws the element with `id` itself, as its `appearance: host(...)` lets it, or doesn't any more.
    /// It's laid out and works as before; Ruin paints nothing of it. It holds for the pages the view opens later too.
    /// `URuinControlComponent` calls this and the next five.
    #[uoverride]
    fn draw_control(&mut self, id: &str, on: bool) {
        self.controls.draw(id, on);
    }

    /// What an element the game draws is like: its value from 0 to 1 (-1 without one) and what's true of it, added up
    /// (1 hovered, 2 pressed, 4 focused, 8 with the focus shown, 16 checked, 32 disabled, 64 dragged by its value).
    /// Empty when there's no such element to draw now.
    #[uoverride]
    fn control_state(&self, id: &str) -> Vec<f32> {
        self.page
            .as_ref()
            .and_then(|p| controls::state(&p.doc, id))
            .map_or_else(Vec::new, Vec::from)
    }

    /// A custom property of an element, as it is this frame of a transition: a number, or a color's red, green, blue
    /// and alpha from 0 to 1, sRGB-encoded. Empty for neither.
    #[uoverride]
    fn custom_value(&self, id: &str, name: &str) -> Vec<f32> {
        self.page
            .as_ref()
            .map_or_else(Vec::new, |p| controls::custom(&p.doc, id, name))
    }

    /// How far the page has its panel go around the reader, in degrees, and which way (`ERuinBend`), as it is this frame of a
    /// transition: its root element's `-ruin-host-bend`. Empty when it leaves that to the game.
    #[uoverride]
    fn page_curve(&self) -> Vec<f32> {
        let Some(bend) = self.page.as_ref().and_then(|p| p.doc.host_bend()) else {
            return Vec::new();
        };
        let way = match bend {
            Bend::X(_) => 1.0,
            Bend::Dome(_) => 2.0,
            _ => 0.0,
        };
        vec![bend.degrees(), way]
    }

    /// The pointer on an element the game draws, as the game's own trace has it: `across` and `down` it, each from 0 to
    /// 1. `phase` 0 moved, 1 a button down, 2 a button up, 3 gone; no `id` is on nothing. `button` is as in
    /// `pointer_input`. Returns whether the page took it.
    #[uoverride]
    fn point_on(&mut self, id: &str, across: f32, down: f32, phase: i32, button: i32) -> bool {
        let Some(page) = &mut self.page else { return false };
        let node = named(&page.doc, id);
        let button = button_of(button);
        let what = match phase {
            1 => Pointing::Press(button),
            2 => Pointing::Release(button),
            3 => Pointing::Cancel,
            _ => Pointing::Move,
        };
        let response = page.doc.point_on(User::FIRST, node, (across, down), what);
        page.act(Some(response));
        response.taken
    }

    /// Moves a slider to `share` of its way, from 0 to 1, as its user does by an input of the game's own. Returns whether
    /// it took it.
    #[uoverride]
    fn slide_control(&mut self, id: &str, share: f32) -> bool {
        let Some(page) = &mut self.page else { return false };
        controls::slide(&mut page.doc, id, share).is_some_and(|out| out != KeyOutcome::Ignored)
    }

    /// Moves the focus one way from the element that has it, over what its arrow keys would do: 0 up, 1 down, 2 left,
    /// 3 right. Returns whether there was somewhere to go.
    #[uoverride]
    fn move_focus(&mut self, way: i32) -> bool {
        let Some(page) = &mut self.page else { return false };
        let ways = [Key::Up, Key::Down, Key::Left, Key::Right];
        let from = page.doc.focused(User::FIRST);
        let to = usize::try_from(way)
            .ok()
            .and_then(|w| page.doc.focus_toward(User::FIRST, *ways.get(w)?))
            .filter(|&n| Some(n) != from);
        // It's there already: this is for the page's handlers.
        to.is_some_and(|n| page.doc.access_action(User::FIRST, n, AccessAction::Focus) != KeyOutcome::Ignored)
    }

    /// Where an element the game draws is seen, in the page's CSS pixels, on the page or beside it: the arrow keys and
    /// the d-pad go by it.
    #[uoverride]
    fn place_control(&mut self, id: &str, x: f32, y: f32, width: f32, height: f32) {
        if let Some(page) = &mut self.page
            && let Some(node) = named(&page.doc, id)
        {
            page.doc.place_control(node, Some(Rect::new(x, y, width, height)));
        }
    }

    /// The fraction, across and down, a ray points at of a track (`FRuinTrack::Numbers`): its start and direction, then
    /// the fraction the control is at now.
    #[uoverride]
    fn track_at(&self, track: &[f32], ray: &[f32]) -> Vec<f32> {
        controls::track_at(track, ray).map_or_else(Vec::new, Vec::from)
    }

    /// Every frame the view is on screen: brings the page up to date for the view's size and clock, and draws
    /// it. `width` and `height` are pixels; `scale` is pixels per CSS pixel (Slate's DPI scale).
    #[uoverride]
    fn tick_view(&mut self, width: i32, height: i32, scale: f32, time: f64) {
        self.follow_files();
        let Some(mut page) = self.page.take() else { return };
        let size = (width.max(1) as u32, height.max(1) as u32);
        let scale = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
        page.size = size;
        page.scale = scale;
        page.doc.set_time(time);
        page.doc.set_in_world(self.in_world());
        if self.follows_user_settings() {
            page.doc.follow_user_settings();
        }
        // The C++ takes only what there can be.
        _ = page.doc.set_text_fields(TextFields {
            from: self.text_fields_from(),
            zoomed_from: self.text_fields_zoomed_from(),
            em: self.text_fields_em(),
        });
        if page.language.follow(self, &mut page.doc, self.data.asks()) {
            self.data.language_changed();
        }
        let (mut wrote, mut problems) = (false, Vec::new());
        // Two would both fill in what the page asks for.
        if !self.bound {
            for (name, args) in self.data.take_events(&page.doc) {
                self.handler_called(&name, &args);
            }
            (wrote, problems) = self.data.flush(&mut page.doc);
        }
        for problem in problems {
            ferreal::warn!("Ruin: {problem}");
        }
        let all = !std::mem::replace(&mut page.told, true);
        textures::flush(self, &mut page.doc, &mut page.surface.game, all);
        if std::mem::take(&mut page.changed) || wrote {
            page.files.load(self, &mut page.doc);
        }
        let viewport = Viewport {
            width: size.0 as f32 / scale,
            height: size.1 as f32 / scale,
            auto_height: false,
        };
        let mut damage = page.doc.update(viewport);
        if self.controls.claim(&mut page.doc) {
            // Before it's drawn: what the game draws never shows on the page.
            page.doc.update(viewport);
            damage = ruin::Damage::Full;
        }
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
        let read = self.reads_aloud();
        if std::mem::replace(&mut self.reading, read) != read {
            self.narrator.restart();
        }
        if read {
            let lines = self.narrator.update(&page.doc, User::FIRST).to_vec();
            self.say(&lines);
        }
        self.page = Some(page);
    }

    /// The pointer: `phase` 0 moved, 1 a button down, 2 a button up, 3 left the view; at (`x`, `y`) in Slate
    /// units from the view's top-left corner, which are CSS pixels; `button` 0 to 4 (primary, secondary, middle,
    /// back, forward). Returns whether the page took it, so what it didn't goes on to the game.
    #[uoverride]
    fn pointer_input(&mut self, phase: i32, x: f32, y: f32, button: i32) -> bool {
        let Some(mut page) = self.page.take() else { return false };
        let pointer = Pointer::mouse(x, y);
        let button = button_of(button);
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

    /// Whether the page has something at a point, in CSS pixels, or lets the pointer through to what's behind it there.
    #[uoverride]
    fn pointer_meets(&self, x: f32, y: f32) -> bool {
        self.page.as_ref().is_none_or(|p| {
            #[cfg(feature = "inspector")]
            if p.inspector.visible() {
                return true;
            }
            p.doc.covers(x, y)
        })
    }

    /// A finger, by its number: `phase` 0 moved, 1 went down, 2 lifted, 3 was taken away; at (`x`, `y`) as in
    /// `pointer_input`, pressing as hard as `force`, from 0 to 1 (0 when the screen can't tell). Each is its own, so two
    /// thumbs can hold two controls. Returns whether the page took it.
    #[uoverride]
    fn touch_input(&mut self, phase: i32, finger: i32, x: f32, y: f32, force: f32) -> bool {
        let Some(mut page) = self.page.take() else { return false };
        let response = page.input(self, touch::finger(phase, finger, x, y, force));
        page.act(response);
        self.page = Some(page);
        response.is_none_or(|r| r.taken)
    }

    /// What the page's touch controls hold, as a gamepad's state: see [`touch::held`]. Empty with no page.
    #[uoverride]
    fn touch_pad(&self) -> Vec<f32> {
        self.page.as_ref().map_or_else(Vec::new, |p| touch::held(&p.doc).into())
    }

    /// How far fingers moved on the page's `look` controls since the last call, right and down, in CSS pixels.
    #[uoverride]
    fn looked_around(&mut self) -> Vec<f32> {
        self.page
            .as_mut()
            .map_or_else(Vec::new, |p| <[f32; 2]>::from(p.doc.take_look(User::FIRST)).into())
    }

    /// Says again what the player is on.
    #[uoverride]
    fn read_focus(&mut self) {
        let Some(page) = &self.page else { return };
        let lines = self.narrator.read_focus(&page.doc, User::FIRST).to_vec();
        self.say(&lines);
    }

    /// Reads the whole page out.
    #[uoverride]
    fn read_page(&mut self) {
        let Some(page) = &self.page else { return };
        let lines = self.narrator.read_page(&page.doc, User::FIRST).to_vec();
        self.say(&lines);
    }

    /// Gives one of the voice's own words in another language. Returns whether it has that word.
    #[uoverride]
    fn set_voice_word(&mut self, word: &str, to: &str) -> bool {
        !matches!(self.narrator.set_word(word, to), ruin::Change::Failed(_))
    }

    /// Whether a finger pressed a touch control since the last call: for the phone's motor.
    #[uoverride]
    fn take_touch_tick(&mut self) -> bool {
        self.page.as_mut().is_some_and(|p| p.doc.take_touch_tick())
    }

    /// Whether the page types into a text field, and so wants the keyboard.
    #[uoverride]
    fn wants_keys(&self) -> bool {
        self.page
            .as_ref()
            .is_some_and(|p| p.doc.text_input(User::FIRST).is_some())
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
        let event = event.with_mods(modifiers(mods)).repeated(repeat);
        let response = page.input(self, Input::Key(event));
        page.act(response);
        self.page = Some(page);
        response.is_none_or(|r| r.taken)
    }

    /// What the page keeps from what's behind it, by `ERuinTakes`' number.
    #[uoverride]
    fn takes_input(&mut self, takes: i32) {
        self.takes = usize::try_from(takes)
            .ok()
            .and_then(|t| Takes::ALL.get(t).copied())
            .unwrap_or_default();
        if let Some(page) = &mut self.page {
            page.doc.set_takes(self.takes);
        }
    }

    /// A key, or with a `button` from 0 a gamepad's, that went down where the page hasn't the focus: it presses the element whose
    /// `accesskey` it is. Returns whether there's one.
    #[uoverride]
    fn access_key_input(&mut self, key: &str, button: i32, mods: i32) -> bool {
        let Some(mut page) = self.page.take() else { return false };
        let (name, code) = keys::key_names(key, "", mods & 1 != 0);
        let input = match usize::try_from(button).ok().and_then(PadButton::standard) {
            Some(button) => Input::Pad { button, down: true },
            None => Input::Key(KeyEvent::down(&name, code).with_mods(modifiers(mods))),
        };
        let response = page.doc.access_key(User::FIRST, input);
        page.act(Some(response));
        self.page = Some(page);
        response.taken
    }

    /// A gamepad's button, by its number on the W3C standard gamepad: the d-pad moves the focus, the bottom face button
    /// presses, the right one goes back.
    #[uoverride]
    fn pad_input(&mut self, button: i32, down: bool) -> bool {
        let button = usize::try_from(button).ok().and_then(PadButton::standard);
        let (Some(button), Some(mut page)) = (button, self.page.take()) else {
            return false;
        };
        let response = page.input(self, Input::Pad { button, down });
        page.act(response);
        self.page = Some(page);
        response.is_none_or(|r| r.taken)
    }

    /// A gamepad's stick, by its number on the W3C standard gamepad (left x and y, right x and y), from -1 to 1, right
    /// and down positive: the left one moves the focus, the right one scrolls.
    #[uoverride]
    fn axis_input(&mut self, axis: i32, value: f32) -> bool {
        let axis = usize::try_from(axis).ok().and_then(PadAxis::standard);
        let (Some(axis), Some(mut page)) = (axis, self.page.take()) else {
            return false;
        };
        let response = page.input(self, Input::Axis { axis, value });
        self.page = Some(page);
        response.is_none_or(|r| r.taken)
    }

    /// The player uses a gamepad, and what Unreal calls it: the page's pictures of buttons (`pad:south`) are that kind's.
    /// With no name, they're the kind's that was named last.
    #[uoverride]
    fn pad_device(&mut self, device: &str) {
        if let Some(page) = &mut self.page {
            use_gamepad(&mut page.doc, device);
        }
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

    /// What an input method is composing, shown at the caret with its part from `start` to `end`, in UTF-16, selected.
    #[uoverride]
    fn compose(&mut self, text: &str, start: i32, end: i32) -> bool {
        let Some(mut page) = self.page.take() else { return false };
        let cursor = Some((keys::byte_of(text, start), keys::byte_of(text, end)));
        let response = page.input(self, Input::Compose { text, cursor });
        self.page = Some(page);
        response.is_none_or(|r| r.taken)
    }

    /// The caret of the field being typed in, in CSS pixels: none for a password, which input methods keep out of.
    #[uoverride]
    fn typing_at(&self) -> Vec<f32> {
        self.page
            .as_ref()
            .and_then(|p| p.doc.text_input(User::FIRST))
            .filter(|t| !t.hints.secret)
            .map_or_else(Vec::new, |t| vec![t.caret.x, t.caret.y, t.caret.w, t.caret.h])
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
                .map(|p| (&mut *p.doc, &mut p.surface, p.size, p.scale)),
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

/// Sets a page's document up, before its files are read.
fn prepare(doc: &mut Document) {
    crate::effects::register(doc);
    doc.set_samples3d(scenes::SAMPLES);
    #[cfg(feature = "emoji")]
    ruin_emoji::add_to(doc);
}

impl RuinView {
    /// Hands lines to the game's voice.
    fn say(&self, lines: &[Spoken]) {
        for l in lines {
            self.said(&l.text, l.interrupts, l.language.as_deref().unwrap_or_default());
        }
    }

    /// Opens the page at `path`, and returns the one there was. `None` when it can't, which leaves that where it is.
    #[allow(clippy::option_option)]
    fn open(&mut self, path: &str) -> Option<Option<Box<Page>>> {
        match Files::open(self, path, prepare) {
            Ok((mut doc, files)) => {
                doc.set_takes(self.takes);
                #[cfg(feature = "inspector")]
                if self.page.as_ref().is_some_and(|p| p.inspector.visible()) {
                    self.release_slot(inspector::SLOT);
                }
                self.data.translate(language::from_unreal);
                self.data.open(&doc);
                let mut surface = Surface::new();
                surface.core.set_reads_blocks(self.reads_blocks());
                self.opened += 1;
                let page = Box::new(Page {
                    doc: doc.into(),
                    files,
                    changed: false,
                    filled: false,
                    surface,
                    #[cfg(feature = "inspector")]
                    inspector: Default::default(),
                    size: (0, 0),
                    scale: 1.0,
                    clicks: 0,
                    told: false,
                    shapes: Default::default(),
                    language: Language::default(),
                });
                ferreal::info!("Ruin: opened {path}");
                Some(self.page.replace(page))
            }
            Err(e) => {
                ferreal::error!("Ruin: can't open {path}: {e}");
                None
            }
        }
    }

    /// Opens the page again if its files changed, with what the player did on it.
    fn follow_files(&mut self) {
        let Some(mut page) = self.page.take() else { return };
        let changed = page.files.changed(self);
        self.page = Some(page);
        if changed {
            self.open_again();
        }
    }

    fn open_again(&mut self) {
        let Some(page) = &mut self.page else { return };
        let path = page.files.page().to_owned();
        // Out of the old page before that goes, so that its slot isn't let go of: it stays open.
        #[cfg(feature = "inspector")]
        let mut inspector = std::mem::take(&mut page.inspector);
        let old = self.open(&path).flatten();
        let Some(page) = &mut self.page else { return };
        #[cfg(feature = "inspector")]
        {
            if let Some(old) = &old {
                inspector.over.replace_page(Some(&old.doc), &mut page.doc);
            }
            page.inspector = inspector;
        }
        if let Some(old) = old {
            page.doc.keep_state_from(&old.doc);
            self.page_reloaded();
        }
    }

    fn change(&mut self, id: &str, change: impl FnOnce(&mut Document, NodeId)) -> bool {
        let Some(page) = &mut self.page else { return false };
        let Some(node) = named(&page.doc, id) else {
            return false;
        };
        change(&mut page.doc, node);
        page.changed = true;
        true
    }
}

/// The modifiers in Unreal's bits: 1 Shift, 2 Ctrl, 4 Alt, 8 Command.
fn modifiers(bits: i32) -> Modifiers {
    Modifiers::NONE
        .with_shift(bits & 1 != 0)
        .with_ctrl(bits & 2 != 0)
        .with_alt(bits & 4 != 0)
        .with_meta(bits & 8 != 0)
}

/// A pointer's button by its number, 0 to 4: primary, secondary, middle, back, forward.
fn button_of(button: i32) -> Button {
    match button {
        1 => Button::Secondary,
        2 => Button::Middle,
        3 => Button::Back,
        4 => Button::Forward,
        _ => Button::Primary,
    }
}

/// The page's player uses the gamepad called `device`, or the one that was named last when that's empty.
fn use_gamepad(doc: &mut Document, device: &str) {
    let mut playing = doc.playing(User::FIRST);
    if !device.is_empty() {
        playing.set_pad(Some(PadKind::identify(0, 0, device)));
    }
    playing.use_pad();
    doc.set_playing(User::FIRST, playing);
}

/// The element with an `id`, or the row of a list by the list's `id`, a space and its `data-key`.
pub(crate) fn named(doc: &Document, name: &str) -> Option<NodeId> {
    doc.element_by_id(name).or_else(|| {
        let (list, key) = name.split_once(' ')?;
        doc.row_by_key(list, key)
    })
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
    use ruin::{Document, Input, KeyEvent, PadKind, User, Viewport};

    #[test]
    fn a_page_told_of_a_gamepad_shows_its_buttons_until_a_key_is_pressed() {
        let mut doc = Document::new();
        super::use_gamepad(&mut doc, "");
        assert_eq!(
            doc.playing_with(User::FIRST),
            Some(PadKind::Generic),
            "one nobody named"
        );
        super::use_gamepad(&mut doc, "WinDualShock DualSense");
        assert_eq!(doc.playing_with(User::FIRST), Some(PadKind::PlayStation));
        doc.input(User::FIRST, Input::Key(KeyEvent::down("a", "KeyA")));
        assert_eq!(doc.playing_with(User::FIRST), None);
        super::use_gamepad(&mut doc, "");
        assert_eq!(
            doc.playing_with(User::FIRST),
            Some(PadKind::PlayStation),
            "the one named last"
        );
    }

    /// A style sheet the game adds counts, says what's wrong in it, and goes when it's replaced with nothing.
    #[test]
    fn an_added_style_sheet_says_what_is_wrong_in_it() {
        let mut doc = Document::from_html("page.html", "<style>#a { --x: 1 }</style><div id=a></div>");
        let x = |doc: &mut Document| {
            doc.update(Viewport {
                width: 100.0,
                height: 100.0,
                auto_height: false,
            });
            crate::controls::custom(doc, "a", "--x")
        };
        assert_eq!(crate::files::style(&mut doc, "more", "#a { --x: 2 }"), Ok(()));
        assert_eq!(x(&mut doc), [2.0]);
        let why = crate::files::style(&mut doc, "more", "#a { --x: 3; colour: red }").unwrap_err();
        assert!(why.contains("colour"), "{why}");
        assert_eq!(x(&mut doc), [3.0], "the rest of it counts");
        assert_eq!(crate::files::style(&mut doc, "more", ""), Ok(()));
        assert_eq!(x(&mut doc), [1.0]);
    }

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
