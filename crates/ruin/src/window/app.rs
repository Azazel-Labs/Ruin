//! What an app [`run_app`](crate::window::run_app) runs gets each frame: the input the window had and whether the
//! page took it, what's held down, the window to command, and on the GPU the device to draw its own view with.

use crate::{Change, SetError};
use std::sync::Arc;

use crate::document::{Button, Document, NodeId, PadAxis, PadButton, PadKind, TouchPad, TouchPadChange, User};
use winit::window::{CursorGrabMode, Fullscreen, Window};

use crate::window::pads::{Held, PadEvent};

/// What builds an app's UI each frame, from Rust: called with the page and the frame before each update, it
/// handles what input did since the last frame (the document's events, and [`AppFrame::input`] for what the page
/// didn't take) and builds or changes the UI.
pub type FrameFn = Box<dyn FnMut(&mut Document, &mut AppFrame<'_>)>;

/// Makes the app on the page's thread, given the page to mount on and the first frame (with the GPU, to make
/// textures): see [`run_app`](crate::window::run_app). It's sent to that thread, so it's `Send`; the app it makes
/// stays there and needn't be.
pub type MakeApp = Box<dyn FnOnce(&mut Document, &mut AppFrame<'_>) -> FrameFn + Send>;

/// The most input kept for the app between frames: past it, more is dropped until the app's next frame.
const KEPT: usize = 4096;

/// What the window had since the app's last frame, in the order it came, with whether the page took it.
///
/// The page takes a key it acts on (focus moves, a field types it, a button activates, the page scrolls) and
/// the pointer over its elements, except the page's `html` and `body` and the app's own views (a `canvas`, or an
/// `img` showing an app's texture: see [`Document::is_app_view`](crate::document::Document::is_app_view)): what's
/// over the game's view, or over nothing, is the app's. An element with `pointer-events: none` (a HUD's container, say) passes
/// the pointer on as a browser does. A release, a move while a button's down and a finger's moves and lifts are
/// taken when the press that began them was.
///
/// Points are in CSS pixels on the page, as [`Document::element_rect`](crate::document::Document::element_rect)
/// gives an element's box.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum AppInput {
    /// A key, named as a browser names it: `key` for what it means on the layout, `code` for where it is (what
    /// [`AppFrame::is_down`] takes).
    Key {
        key: String,
        code: String,
        down: bool,
        repeat: bool,
        taken: bool,
    },
    /// The mouse moved over the window. `taken` when it's over the page's elements, or while a button's down,
    /// when its press was taken.
    PointerMove { x: f32, y: f32, taken: bool },
    /// The mouse left the window.
    PointerLeft,
    /// A mouse button, and the element it went down or up on, if any.
    Button {
        button: Button,
        down: bool,
        x: f32,
        y: f32,
        target: Option<NodeId>,
        taken: bool,
    },
    /// The wheel or a touchpad's scroll, in CSS pixels, positive down and right. `taken` when something on the
    /// page scrolled, or it's over the page's elements.
    Wheel { dx: f32, dy: f32, taken: bool },
    /// How far the mouse itself moved, in the system's units, whatever the cursor did: it keeps coming with the
    /// cursor locked ([`CursorGrab::Locked`]) or at the screen's edge, as a camera wants. Never taken.
    MouseMotion { dx: f64, dy: f64 },
    /// A finger on a touch screen.
    Touch {
        id: u64,
        phase: TouchPhase,
        x: f32,
        y: f32,
        taken: bool,
    },
    /// A button of `user`'s gamepad: a player from 1 to 8 (see [`Options::gamepads`](crate::window::Options::gamepads)).
    PadButton {
        user: User,
        button: PadButton,
        down: bool,
        taken: bool,
    },
    /// A stick of `user`'s gamepad, from -1 to 1, right and down positive. `taken` when it moved the focus.
    PadAxis {
        user: User,
        axis: PadAxis,
        value: f32,
        taken: bool,
    },
    /// `user` has a gamepad of this kind now, or none: it was plugged in or unplugged, or they picked up another.
    /// What they held on the one before is let go of. A game pauses when a player's is gone.
    PadChanged { user: User, kind: Option<PadKind> },
    /// The window got (`true`) or lost the keyboard. Losing it lets go of every key held.
    Focused(bool),
    /// The window's close button, or the system, asked it to close. With
    /// [`Options::confirm_close`](crate::window::Options::confirm_close) it stays open until the app calls
    /// [`AppFrame::close`]; without it, it closes after this frame.
    CloseRequested,
    /// The window's inner size changed, in device pixels, or its device pixels to a CSS pixel.
    Resized { width: u32, height: u32, scale: f32 },
}

/// Where a finger is in its touch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TouchPhase {
    Started,
    Moved,
    Ended,
    Cancelled,
}

/// How the window holds the mouse's cursor: see [`AppFrame::grab_cursor`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CursorGrab {
    /// The cursor moves freely (the default).
    #[default]
    None,
    /// The cursor can't leave the window.
    Confined,
    /// The cursor stays where it is, as a first-person camera wants: [`AppInput::MouseMotion`] says how the
    /// mouse moves.
    Locked,
}

/// The GPU the window draws with, for an app to draw its own view on: a texture it gives Ruin with
/// [`AppFrame::set_texture`] and shows in the page as an image, or what [`Canvases`](crate::window::Canvases)
/// draw. Clones share the device.
#[cfg(feature = "window")]
#[derive(Clone, Debug)]
pub struct GpuContext {
    pub instance: wgpu::Instance,
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    /// The format Ruin draws the window in.
    pub format: wgpu::TextureFormat,
}

/// Textures the app gave since the render thread's last frame, for keys of
/// [`Image::external`](crate::image::Image::external) images: bound after the frame they came with is prepared,
/// so a new size and its texture arrive together.
#[derive(Default)]
pub(crate) struct Textures {
    #[cfg(feature = "window")]
    pub(crate) set: Vec<(u64, Option<wgpu::Texture>)>,
}

impl Textures {
    pub(crate) fn take_from(&mut self, other: &mut Textures) {
        #[cfg(feature = "window")]
        self.set.append(&mut other.set);
        #[cfg(not(feature = "window"))]
        let _ = other;
    }
}

/// What the page keeps for its app between frames.
#[derive(Default)]
pub(crate) struct AppState {
    /// An app runs: its input is kept.
    pub(crate) on: bool,
    pub(crate) input: Vec<AppInput>,
    /// The codes of keys held down whose presses the page didn't take.
    pub(crate) held: Vec<String>,
    /// Whether each button's press (primary, secondary, middle, back, forward) was taken, while it's down.
    pub(crate) pressed: [Option<bool>; 5],
    /// Whether each finger's touch was taken when it began, while it's down.
    pub(crate) touches: Vec<(u64, bool)>,
    /// Each player's gamepad: what's held on it that the page didn't take.
    pub(crate) pads: [Held; 8],
    /// What each player's touch controls on the page held when the app was last told.
    pub(crate) touch_pads: [TouchPad; 8],
    pub(crate) focused: bool,
    /// The app hid the cursor, whatever the page's CSS asks for.
    pub(crate) cursor_hidden: bool,
    /// The app asked for the window to close.
    pub(crate) close: bool,
    /// The page was read again from its file since the app's last frame.
    pub(crate) reloaded: bool,
    /// The keyboard the app picked, until a host with no window system hears of it.
    #[cfg(feature = "linux-console-kms")]
    pub(crate) keyboard: Option<crate::window::KeyboardNames>,
    #[cfg(feature = "window")]
    pub(crate) gpu: Option<GpuContext>,
    pub(crate) textures: Textures,
    /// The perf overlay, which the app can turn on.
    pub(crate) perf: crate::window::overlay::PagePerf,
    /// What answers a viewer of the page, once it listens.
    #[cfg(feature = "remote")]
    pub(crate) remote: Option<crate::remote::Device>,
    /// What shows the page to browsers, once it listens.
    #[cfg(feature = "cast")]
    pub(crate) cast: Option<crate::cast::Host>,
}

#[cfg(feature = "window")]
impl crate::window::Page {
    /// The window draws with `gpu` from here on, or on the CPU: the app hears of it in its next frame. With `reopen`
    /// the inspector's own window drew with a GPU that's gone.
    pub(crate) fn gpu_changed(&mut self, gpu: Option<GpuContext>, reopen: bool) {
        self.app.gpu = gpu;
        self.app.textures.set.clear();
        self.redraw = true;
        #[cfg(feature = "inspector")]
        if reopen {
            self.reopen_inspector_window();
        }
        #[cfg(not(feature = "inspector"))]
        let _ = reopen;
    }
}

fn button_index(button: Button) -> Option<usize> {
    Some(match button {
        Button::Primary => 0,
        Button::Secondary => 1,
        Button::Middle => 2,
        Button::Back => 3,
        Button::Forward => 4,
        #[allow(unreachable_patterns)]
        _ => return None,
    })
}

impl AppState {
    pub(crate) fn push(&mut self, input: AppInput) {
        if self.on && self.input.len() < KEPT {
            self.input.push(input);
        }
    }

    /// While a button's down, whether its press was taken: a move is, until it's let go.
    pub(crate) fn press_taken(&self) -> Option<bool> {
        let mut down = self.pressed.iter().flatten().peekable();
        down.peek()?;
        Some(down.any(|taken| *taken))
    }

    pub(crate) fn key(&mut self, key: &str, code: &str, down: bool, repeat: bool, taken: bool) {
        if !self.on {
            return;
        }
        if !down {
            self.held.retain(|c| c != code);
        } else if !taken && !code.is_empty() && !self.held.iter().any(|c| c == code) {
            self.held.push(code.to_owned());
        }
        self.push(AppInput::Key {
            key: key.to_owned(),
            code: code.to_owned(),
            down,
            repeat,
            taken,
        });
    }

    /// A button press or release, `ui` when it's on the page's elements: a release is taken when its press was.
    pub(crate) fn button(&mut self, button: Button, down: bool, (x, y): (f32, f32), target: Option<NodeId>, ui: bool) {
        if !self.on {
            return;
        }
        let slot = button_index(button).map(|i| &mut self.pressed[i]);
        let taken = match slot {
            Some(slot) if down => *slot.insert(ui),
            Some(slot) => slot.take().unwrap_or(ui),
            None => ui,
        };
        self.push(AppInput::Button {
            button,
            down,
            x,
            y,
            target,
            taken,
        });
    }

    pub(crate) fn touch(&mut self, id: u64, phase: TouchPhase, (x, y): (f32, f32), ui: bool) {
        if !self.on {
            return;
        }
        let at = self.touches.iter().position(|t| t.0 == id);
        let taken = match (phase, at) {
            (TouchPhase::Started, Some(i)) => {
                self.touches[i].1 = ui;
                ui
            }
            (TouchPhase::Started, None) => {
                self.touches.push((id, ui));
                ui
            }
            (TouchPhase::Moved, Some(i)) => self.touches[i].1,
            (TouchPhase::Ended | TouchPhase::Cancelled, Some(i)) => self.touches.swap_remove(i).1,
            (_, None) => ui,
        };
        self.push(AppInput::Touch { id, phase, x, y, taken });
    }

    /// A button or stick of `user`'s gamepad moved, `taken` by the page or not.
    pub(crate) fn pad(&mut self, user: User, event: PadEvent, taken: bool) {
        let held = &mut self.pads[user.index()];
        let input = match event {
            PadEvent::Button { button, down } => {
                let bit = 1 << button as u32;
                if !down {
                    held.buttons &= !bit;
                } else if !taken {
                    held.buttons |= bit;
                }
                AppInput::PadButton {
                    user,
                    button,
                    down,
                    taken,
                }
            }
            PadEvent::Axis { axis, value } => {
                held.axes[axis as usize] = value;
                AppInput::PadAxis {
                    user,
                    axis,
                    value,
                    taken,
                }
            }
            PadEvent::Now(kind) => AppInput::PadChanged { user, kind },
        };
        self.push(input);
    }

    /// Tells the app what the page's touch controls hold now, as a gamepad's news.
    pub(crate) fn touch_controls(&mut self, doc: &Document) {
        if !self.on {
            return;
        }
        for user in User::ALL {
            let now = doc.touch_pad(user);
            let before = std::mem::replace(&mut self.touch_pads[user.index()], now);
            for change in now.since(&before) {
                let taken = false;
                self.push(match change {
                    TouchPadChange::Button { button, down } => AppInput::PadButton {
                        user,
                        button,
                        down,
                        taken,
                    },
                    TouchPadChange::Axis { axis, value } => AppInput::PadAxis {
                        user,
                        axis,
                        value,
                        taken,
                    },
                });
            }
        }
    }

    /// The window lost the keyboard: every key held lets go.
    pub(crate) fn blur(&mut self) {
        self.held.clear();
        self.focused = false;
        self.push(AppInput::Focused(false));
    }
}

/// The app's frame: given to what [`run_app`](crate::window::run_app) runs, with the page, before each of the
/// page's updates.
pub struct AppFrame<'a> {
    pub(crate) time: f64,
    pub(crate) state: &'a mut AppState,
    pub(crate) window: Option<&'a Arc<Window>>,
    pub(crate) size: (u32, u32),
    pub(crate) scale: f32,
    pub(crate) pointer: Option<(f32, f32)>,
}

impl AppFrame<'_> {
    /// The page's clock, in seconds.
    pub fn time(&self) -> f64 {
        self.time
    }

    /// The page was read again from its file since the last frame: nodes of the one before are no longer there.
    pub fn page_reloaded(&self) -> bool {
        self.state.reloaded
    }

    /// The perf overlay over the page ([`crate::render::PerfOverlay`]): `set_shown(true)` turns it on, as a game's own
    /// setting or debug menu would. [`crate::window::Options::perf_overlay`] starts it on.
    pub fn perf_overlay(&mut self) -> &mut crate::render::PerfOverlay {
        &mut self.state.perf.overlay
    }

    /// What answers `ruin inspect` about the page, where [`crate::window::Options::remote`] says to listen: its code is
    /// for the app to show ([`crate::remote::Device::code`]), and pages the app draws itself can be told of with
    /// [`crate::remote::Device::follow`]. `None` before the first frame.
    #[cfg(feature = "remote")]
    pub fn remote(&mut self) -> Option<&mut crate::remote::Device> {
        self.state.remote.as_mut()
    }

    /// What shows the page to browsers, where [`crate::window::Options::cast`] says to listen: for its address, how
    /// often it sends, and whether viewers may use the page. `None` before the first frame.
    #[cfg(feature = "cast")]
    pub fn cast(&mut self) -> Option<&mut crate::cast::Host> {
        self.state.cast.as_mut()
    }

    /// What the window had since the last frame, in order.
    pub fn input(&self) -> &[AppInput] {
        &self.state.input
    }

    /// Whether the key at `code` (as a browser names where a key is: `"KeyW"`, `"Space"`, `"ShiftLeft"`) is held
    /// down, and the page didn't take its press: a key held to move, while no field is being typed into.
    pub fn is_down(&self, code: &str) -> bool {
        self.state.held.iter().any(|c| c == code)
    }

    /// The codes of the keys held down whose presses the page didn't take.
    pub fn held(&self) -> impl Iterator<Item = &str> {
        self.state.held.iter().map(String::as_str)
    }

    /// The kind of `user`'s gamepad, while they have one.
    pub fn pad(&self, user: User) -> Option<PadKind> {
        self.state.pads[user.index()].kind
    }

    /// Whether `button` is held down on `user`'s gamepad, and the page didn't take its press, or on a touch control of
    /// theirs (`touch-control="south"`).
    pub fn is_pad_down(&self, user: User, button: PadButton) -> bool {
        let i = user.index();
        self.state.pads[i].buttons & (1 << button as u32) != 0 || self.state.touch_pads[i].is_down(button)
    }

    /// Where the stick of `user`'s gamepad is along `axis`, from -1 to 1, right and down positive; 0 without one. The
    /// left stick moves the focus too, where something on the page has it. A stick of the page's own
    /// (`touch-control="left-stick"`) counts as the gamepad's: of the two, the one further out.
    pub fn pad_axis(&self, user: User, axis: PadAxis) -> f32 {
        let i = user.index();
        let (pad, touch) = (
            self.state.pads[i].axes[axis as usize],
            self.state.touch_pads[i].axis(axis),
        );
        if touch.abs() > pad.abs() { touch } else { pad }
    }

    /// Where the mouse is on the page, in CSS pixels, while it's over the window.
    pub fn pointer(&self) -> Option<(f32, f32)> {
        self.pointer
    }

    /// The window's inner size, in device pixels.
    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    /// Device pixels to a CSS pixel.
    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// Whether the window has the keyboard.
    pub fn focused(&self) -> bool {
        self.state.focused
    }

    /// The window, once it's open, for what this frame doesn't offer (its position, monitor, level). Ruin
    /// keeps its input method and its cursor in step with the page: change those through the page and this frame.
    pub fn window(&self) -> Option<&Window> {
        self.window.map(|w| &**w)
    }

    /// The GPU the window draws with, when it's drawn on one.
    ///
    /// A GPU can be lost while the window is open, when its driver crashes or is updated, say, with everything made on
    /// it. The CPU renderer draws the page then, and this is `None`, until the window has a GPU again: another
    /// device, which compares unequal to the last. Make the app's textures anew on it and give them with
    /// [`AppFrame::set_texture`]: their images show nothing until then. What draws the page's canvases hears of a
    /// loss itself ([`Canvases::gpu_lost`](crate::window::Canvases::gpu_lost)).
    #[cfg(feature = "window")]
    pub fn gpu(&self) -> Option<&GpuContext> {
        self.state.gpu.as_ref()
    }

    /// Binds `texture` to images of `key`, made with [`Image::external`](crate::image::Image::external) and given
    /// to the page with [`Document::set_image`](crate::document::Document::set_image), from this frame on; `None`
    /// lets it go. The texture must be the image's size, a single-sampled 2D RGBA8 or BGRA8 unorm texture with
    /// `TEXTURE_BINDING` usage, made on [`AppFrame::gpu`]'s device, its colors premultiplied and sRGB-encoded.
    /// Draw into it and submit before the frame ends: Ruin samples it after. To resize a view, give the page an
    /// image of the new size and the texture for it in the same frame. A texture whose size doesn't match the
    /// image's is let go of, with a message, and the image shows nothing.
    #[cfg(feature = "window")]
    pub fn set_texture(&mut self, key: u64, texture: Option<wgpu::Texture>) -> Change<&'static str> {
        if self.state.gpu.is_none() {
            return Change::Failed("the window isn't drawn on the GPU");
        }
        if key == 0 {
            return Change::Failed("a texture key must be nonzero");
        }
        if let Some(Err(why)) = texture.as_ref().map(crate::gpu::check_texture) {
            return Change::Failed(why);
        }
        self.state.textures.set.push((key, texture));
        Change::Changed
    }

    /// Sets the window's title.
    pub fn set_title(&mut self, title: &str) -> Change {
        let Some(w) = self.window else {
            return Change::Failed(SetError::Gone);
        };
        w.set_title(title);
        Change::Changed
    }

    /// Fills the screen the window's on, without a border, or goes back to a window.
    pub fn set_fullscreen(&mut self, on: bool) -> Change {
        let Some(w) = self.window else {
            return Change::Failed(SetError::Gone);
        };
        let change = Change::when(w.fullscreen().is_some() != on);
        w.set_fullscreen(on.then_some(Fullscreen::Borderless(None)));
        change
    }

    /// Whether the window fills its screen.
    pub fn is_fullscreen(&self) -> bool {
        self.window.is_some_and(|w| w.fullscreen().is_some())
    }

    /// Shows the system's border and title bar, or leaves them off for the page to draw its own: `window-drag: move`
    /// in its CSS is what the window is dragged by.
    pub fn set_decorations(&mut self, on: bool) -> Change {
        let Some(w) = self.window else {
            return Change::Failed(SetError::Gone);
        };
        w.set_decorations(on);
        Change::Changed
    }

    /// Moves the window with the mouse while its button's held: call it on a press. A title bar the page draws needs
    /// no call, only `window-drag: move` in its CSS.
    pub fn drag_window(&mut self) {
        if let Some(w) = self.window {
            _ = w.drag_window();
        }
    }

    /// Fills the screen but for the system's bars, or goes back to the size before: what a maximize button does.
    pub fn set_maximized(&mut self, on: bool) -> Change {
        let Some(w) = self.window else {
            return Change::Failed(SetError::Gone);
        };
        w.set_maximized(on);
        Change::Changed
    }

    /// Whether the window is maximized, which the user may do too: a maximize button shows it.
    pub fn is_maximized(&self) -> bool {
        self.window.is_some_and(|w| w.is_maximized())
    }

    /// Puts the window away, in the taskbar or the Dock, or brings it back.
    pub fn set_minimized(&mut self, on: bool) -> Change {
        let Some(w) = self.window else {
            return Change::Failed(SetError::Gone);
        };
        let change = Change::when(w.is_minimized() != Some(on));
        w.set_minimized(on);
        change
    }

    /// Holds the cursor as `grab` says, where the system can: a system that can't lock it (Windows, X11)
    /// confines it, and one that can't confine it (macOS) locks it. Returns how it's held.
    pub fn grab_cursor(&mut self, grab: CursorGrab) -> CursorGrab {
        let Some(w) = self.window else { return CursorGrab::None };
        let mode = |g| match g {
            CursorGrab::None => CursorGrabMode::None,
            CursorGrab::Confined => CursorGrabMode::Confined,
            CursorGrab::Locked => CursorGrabMode::Locked,
        };
        if w.set_cursor_grab(mode(grab)).is_ok() {
            return grab;
        }
        let other = match grab {
            CursorGrab::None => return CursorGrab::None,
            CursorGrab::Confined => CursorGrab::Locked,
            CursorGrab::Locked => CursorGrab::Confined,
        };
        if w.set_cursor_grab(mode(other)).is_ok() {
            other
        } else {
            CursorGrab::None
        }
    }

    /// Hides the cursor over the window, whatever the page's CSS `cursor` asks for, or shows it again.
    pub fn set_cursor_visible(&mut self, visible: bool) -> Change {
        Change::set(&mut self.state.cursor_hidden, !visible)
    }

    /// Changes the keyboard's layout, where the page is on the screen with no window system
    /// ([`Options::kms`](crate::window::Options::kms)): what an installer that asks for the user's keyboard calls. An
    /// error when there's no such layout, and the keyboard stays as it was. In a window the layout is the system's,
    /// and this only says whether there is such a layout.
    #[cfg(feature = "linux-console-kms")]
    pub fn set_keyboard_names(&mut self, names: &crate::window::KeyboardNames) -> Change<String> {
        match names.check() {
            Ok(()) => Change::set(&mut self.state.keyboard, Some(names.clone())),
            Err(why) => Change::Failed(why),
        }
    }

    /// Closes the window after this frame.
    pub fn close(&mut self) {
        self.state.close = true;
    }
}
