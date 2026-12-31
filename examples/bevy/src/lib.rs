//! Ruin pages in Bevy: HTML and CSS as a game's UI.
//!
//! ```no_run
//! use bevy::prelude::*;
//! use bevy_ruin::{EventKind, RuinEvent, RuinPage, RuinPlugin};
//!
//! fn main() {
//!     App::new()
//!         .add_plugins((DefaultPlugins, RuinPlugin::default()))
//!         .add_systems(Startup, setup)
//!         .add_systems(Update, clicks)
//!         .run();
//! }
//!
//! fn setup(mut commands: Commands, assets: Res<AssetServer>) {
//!     commands.spawn(Camera3d::default());
//!     commands.spawn(RuinPage::load(assets.load("hud.html")));
//! }
//!
//! fn clicks(mut events: MessageReader<RuinEvent>, mut page: Single<&mut RuinPage>) {
//!     for e in events.read().filter(|e| e.kind == EventKind::Activated && e.is("heal")) {
//!         page.set_text("health", "100");
//!     }
//! }
//! ```
//!
//! A [`RuinPage`] is a component. It covers a camera's viewport and is drawn over what that camera sees, after its
//! post-processing, with [`ruin::gpu::Renderer`] on Bevy's own device. The page's document is the game's to change
//! from any system ([`RuinPage::doc_mut`]), what the player does to it comes back as [`RuinEvent`]s, and
//! [`UiInput`] says when a click or a key was the page's and not the game's.
//!
//! With a [`RuinPanel`] beside it, a page stands in the world instead: a screen on a wall, or a hologram that curves around
//! the player.
//!
//! With feature `inspector`, Ctrl+Shift+W opens Ruin's inspector over the page under the mouse: what each element is,
//! where its styles come from, what frames cost and why, and what one draws. Leave the feature out of a game you ship.

#[cfg(feature = "access")]
mod access;
mod asset;
mod bound;
mod event;
mod input;
#[cfg(feature = "inspector")]
mod inspect;
mod page;
mod panel;
mod picture;
mod render;
mod voice;
mod window;

use bevy::camera::CameraUpdateSystems;
use bevy::camera::visibility::VisibilitySystems;
use bevy::clipboard::{Clipboard, ClipboardPlugin};
use bevy::input::InputSystems;
use bevy::prelude::*;
use bevy::render::RenderApp;
use bevy::window::{CursorSystems, WindowEvent};

#[cfg(feature = "access")]
pub use access::RuinAccessNode;
pub use asset::{RuinHtml, RuinHtmlLoader};
pub use bound::RuinPageOf;
pub use event::RuinEvent;
pub use input::{PageInput, RuinPlayer, RuinTouchPad, UiInput, gamepad_free, keyboard_free, pointer_free};
pub use page::{RuinPage, RuinReady};
pub use panel::RuinPanel;
pub use picture::PageImage;
#[doc(hidden)]
#[cfg(not(target_arch = "wasm32"))]
pub use render::HOLD_SHADERS;
pub use render::{DrawPages, DrawPanels};
pub use ruin::bind;
pub use ruin::paint::Blend;
pub use ruin::render::{Bend, WorldPointer};
pub use ruin::{self, Document, EventKind, FocusFrom, NodeId, Takes, User};
pub use voice::RuinSpoken;

/// Adds Ruin pages to an app. Add it after `DefaultPlugins`.
#[derive(Clone, Copy, Debug, Default)]
pub struct RuinPlugin {
    /// Takes the presses pages took out of Bevy's `ButtonInput` resources, so that systems which read those, a camera
    /// controller's say, don't act on them too. Off, every press is in both, and the game asks [`UiInput`].
    pub absorb_input: bool,
    /// How pages' colors mix, with each other and with the scene. [`Blend::Srgb`], unless said, looks as a browser
    /// does. [`Blend::Linear`] mixes light, as Bevy does its scene: what's see-through and the edges of text come out
    /// lighter, and colors that cover are the same.
    pub blend: Blend,
}

/// When Ruin's systems run.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RuinSystems {
    /// In `PreUpdate`, after Bevy reads its input: pages that finished loading are made, input goes to them, and
    /// their events come out, for the game's systems in `Update`.
    Input,
    /// In `PostUpdate`: what the game changed is styled, laid out and handed to the renderer.
    Update,
}

/// Whether [`RuinPlugin::absorb_input`] is on.
#[derive(Resource)]
struct Absorb(bool);

impl Plugin for RuinPlugin {
    fn build(&self, app: &mut App) {
        if !app.world().contains_resource::<Clipboard>() {
            app.add_plugins(ClipboardPlugin);
        }
        #[cfg(feature = "inspector")]
        app.init_non_send::<inspect::Inspectors>();
        app.init_asset::<RuinHtml>()
            .init_asset_loader::<RuinHtmlLoader>()
            .init_resource::<UiInput>()
            .insert_resource(Absorb(self.absorb_input))
            .add_message::<RuinEvent>()
            .add_message::<RuinSpoken>()
            // Bevy's window and input plugins add these; an app without a window has none.
            .add_message::<WindowEvent>()
            .add_message::<bevy::window::RequestRedraw>()
            .add_message::<bevy::input::touch::TouchInput>()
            .add_message::<bevy::input::gamepad::GamepadButtonStateChangedEvent>()
            .add_message::<bevy::input::gamepad::GamepadAxisChangedEvent>()
            .add_message::<bevy::input::gamepad::GamepadButtonChangedEvent>()
            .add_message::<bevy::input::gamepad::GamepadEvent>()
            .configure_sets(PreUpdate, RuinSystems::Input.after(InputSystems))
            .configure_sets(
                PostUpdate,
                RuinSystems::Update
                    .after(CameraUpdateSystems)
                    // The mouse finds panels where they and their cameras are now.
                    .after(TransformSystems::Propagate)
                    .after(VisibilitySystems::VisibilityPropagate)
                    .before(CursorSystems::Update),
            )
            .add_systems(
                PreUpdate,
                (
                    page::make_pages,
                    input::route_input,
                    input::update_touch_pads,
                    event::send_events,
                )
                    .chain()
                    .in_set(RuinSystems::Input),
            )
            .add_systems(
                PostUpdate,
                // What the game's own code raised in `Update` is sent before the update starts the next frame's list.
                (
                    event::send_events,
                    page::update_pages,
                    voice::read_pages,
                    window::sync_windows,
                )
                    .chain()
                    .in_set(RuinSystems::Update),
            );
        #[cfg(feature = "access")]
        app.add_message::<bevy::a11y::ActionRequest>()
            .add_systems(
                PreUpdate,
                access::act
                    .after(input::route_input)
                    .before(event::send_events)
                    .in_set(RuinSystems::Input),
            )
            .add_systems(
                PostUpdate,
                access::sync_access
                    .after(page::update_pages)
                    .before(bevy::a11y::AccessibilitySystems::Update)
                    .in_set(RuinSystems::Update),
            );
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            render::build(render, self.blend);
            app.insert_resource(page::Drawing);
        }
    }
}
