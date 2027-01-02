//! `RuinView`, a Control that shows a Ruin page and takes its input.
//!
//! It works through its *host*, the control the page is on: itself, or for a language that can't inherit an
//! extension's class (C#), a control of that language's own that it's an internal child of (`_attach`). It takes the
//! host's input from its signals and draws into a canvas item under the host's, so a script on the host can have
//! any of Godot's callbacks (`_ready`, `_process`, `_draw`, `_gui_input`) without taking one from Ruin.

use godot::builtin::Side;
use godot::classes::control::{CursorShape, FocusMode, LayoutPreset, MouseFilter};
use godot::classes::node::InternalMode;
use godot::classes::notify::ControlNotification;
use godot::classes::{Control, IControl, InputEvent, InputEventMouse, InputEventMouseButton, InputEventScreenTouch};
use godot::classes::{RenderingServer, SubViewport, Texture2D};
use godot::global::MouseButton;
use godot::prelude::*;
use ruin::{Document, Input, KeyboardMode, Narrator, NodeId, Pointer, Spoken, User};

use crate::access::{self, Access};
use crate::compose::{self, Composer};
use crate::data::PageData;
use crate::elements;
use crate::files::{self, Watched};
use crate::input;
use crate::keyboard::Keyboard;
use crate::listen::RuinEars;
use crate::page::{Happened, Page};
use crate::panel::RuinPanel3D;
use crate::scenes;
use crate::surface::Surface;
use crate::textures::{Alpha, Textures};
use crate::voice::Voice;

/// One of RuinView's `TAKES_` constants.
type Taking = i32;

/// Shows an HTML/CSS page drawn by Ruin, sized to the control, and sends it the control's mouse, keyboard and
/// gamepad input. Input the page doesn't take goes on to the rest of the scene.
///
/// As the child of a `RuinPanel3D` it's in the game's world instead, on that panel.
///
/// Elements are named by their `id` attribute. A method that changes one returns whether the page has it.
#[derive(GodotClass)]
#[class(base = Control)]
pub struct RuinView {
    /// The page: an HTML file, as `res://` or a path. Its style sheets, images, fonts and animations load from
    /// beside it. Setting it opens the page. Without one, a script's is the file beside it with its name: `hud.gd` shows
    /// `hud.html`.
    #[var(set = set_page)]
    #[export(file = "*.html")]
    page: GString,
    /// Draw with Godot's RenderingDevice (on) or Ruin's CPU renderer into an ImageTexture (off). Setting it opens
    /// the page again.
    #[var(set = set_gpu)]
    #[export]
    gpu: bool,
    /// What the page keeps from what's behind it, the game and the controls there. `TAKES_SHOWN`: the mouse and touches where
    /// it shows something, and all over it when its `html` or `body` has a background, as a HUD and most menus want.
    /// `TAKES_EVERYWHERE`: all of them, as a window does, with the game showing around it. `TAKES_NOTHING`: none, for a page
    /// that only watches: it gets the player's input before anyone else, and all of it goes on.
    #[var(set = set_takes_input)]
    #[export(enum = (Where_It_Shows = 0, Everywhere = 1, Nothing = 2))]
    pub(crate) takes_input: Taking,
    /// The view's pixels per CSS pixel.
    #[export]
    zoom: f32,
    /// A SubViewport (a 3D scene, say) the page is drawn over, kept the view's size. Its picture is the page's
    /// backdrop, so `backdrop-filter` blurs it too. It's a frame behind: the view draws before the viewport does.
    #[export]
    scene: Option<Gd<SubViewport>>,
    /// The gamepad that the page's touch controls (its `touch-control` elements) play as: the device of the joypad events
    /// they send, which the game's input actions and `Input.get_joy_axis` hear of. -1 for none.
    #[export]
    touch_device: i32,
    /// Tick a phone's motor as a finger presses a touch control. An Android export needs the VIBRATE permission for it.
    #[export]
    touch_haptics: bool,
    /// Type into the page's text fields on Ruin's on-screen keyboard, which opens on the page and a gamepad can type
    /// on: for a console or a TV. Off, a field opens the system's keyboard where Godot has one, as on a phone or a
    /// tablet.
    #[var(set = set_on_screen_keyboard)]
    #[export]
    on_screen_keyboard: bool,
    /// Tell the page what the player set in their system: less motion (`prefers-reduced-motion`), more contrast
    /// (`prefers-contrast`), the text size (`env(preferred-text-scale)`) and the accent color. Turn it off for a game that
    /// has settings of its own for them.
    #[export]
    follow_user_settings: bool,
    /// Read the page aloud, as a screen reader would, for a player who has none: what the focus comes to, what they change
    /// and what the page announces. Godot's text to speech says it when the project has it on (Audio, General, Text to
    /// Speech), and `spoken` is emitted for a voice of the game's own either way.
    #[export]
    read_aloud: bool,
    /// How fast Godot's voice reads, from 0.1 to 10: many who listen to a screen reader all day have it at 2 or more.
    #[export]
    voice_rate: f32,
    keyboard: Keyboard,
    composer: Composer,
    pub(crate) touch: crate::touch::Touch,
    access: Access,
    voice: Voice,
    /// Markup given to `load_html` in place of the file, and the folder its links are read from.
    markup: Option<(String, String)>,
    pub(crate) data: PageData,
    textures: Textures,
    pub(crate) open: Option<Page>,
    /// What the last `get_shapes` told of.
    pub(crate) shapes: Vec<ruin::shapes::Shape>,
    /// `page` or `markup` is to be opened before the page is next used.
    unopened: bool,
    /// It's to be opened because its files changed, and keeps what the player did on it.
    edited: bool,
    /// A page opened since the last frame: that frame says so.
    announce: bool,
    /// The control the page is on, when it isn't this one.
    host: Option<Gd<Control>>,
    /// The panel it's on in the world, when the host is one's child.
    pub(crate) panel: Option<Gd<RuinPanel3D>>,
    /// Whether the host's input is connected.
    pub(crate) connected: bool,
    /// Whether it was said that there's no page to show.
    said_empty: bool,
    /// Whether the host has had its first frame, before which it may be given its place.
    placed: bool,
    /// The size it was given to fill the screen, where it isn't in a control that does it: until something else sizes it.
    filled: Option<Vector2>,
    /// What the host's mouse filter and focus mode were before the page only watched.
    pub(crate) was: Option<(MouseFilter, FocusMode)>,
    /// Whether the mouse or a finger was pressed beside what the page shows, and is still down.
    pub(crate) pressed_beside: bool,
    surface: Surface,
    cursor: CursorShape,
    time: f64,
    /// The mouse's last place in CSS pixels, for when it leaves.
    mouse: (f32, f32),
    base: Base<Control>,
}

#[godot_api]
impl IControl for RuinView {
    fn init(base: Base<Control>) -> RuinView {
        RuinView {
            page: GString::new(),
            gpu: true,
            takes_input: RuinView::TAKES_SHOWN,
            zoom: 1.0,
            scene: None,
            touch_device: 0,
            touch_haptics: true,
            on_screen_keyboard: false,
            follow_user_settings: true,
            read_aloud: false,
            voice_rate: 1.0,
            keyboard: Keyboard::default(),
            composer: Composer::default(),
            touch: Default::default(),
            access: Access::default(),
            voice: Voice::default(),
            markup: None,
            data: PageData::default(),
            textures: Textures::default(),
            open: None,
            shapes: Vec::new(),
            unopened: false,
            edited: false,
            announce: false,
            host: None,
            panel: None,
            connected: false,
            said_empty: false,
            placed: false,
            filled: None,
            was: None,
            pressed_beside: false,
            surface: Surface::new(),
            cursor: CursorShape::ARROW,
            time: 0.0,
            mouse: (0.0, 0.0),
            base,
        }
    }

    /// Lets the mouse by to the controls behind where the page is empty. Godot asks this of a control under the mouse.
    fn has_point(&self, point: Vector2) -> bool {
        self.covers(point)
    }

    // Notifications, not `ready` and `process`: a script's `_ready` or `_process` takes the place of an extension's,
    // and gets notifications beside it.
    fn on_notification(&mut self, what: ControlNotification) {
        match what {
            ControlNotification::ENTER_TREE => self.enter(),
            ControlNotification::EXIT_TREE => {
                self.leave_panel();
                self.access.forget();
                self.composer.close();
            }
            ControlNotification::OS_IME_UPDATE => {
                let (text, caret) = compose::composing();
                self.compose(text, caret);
            }
            ControlNotification::INTERNAL_PROCESS => {
                self.time += self.base().get_process_delta_time();
                // Once every node's `_process` is done, so the frame has what they set wherever they are in the tree.
                self.base_mut().call_deferred("_frame", &[]);
            }
            ControlNotification::TRANSLATION_CHANGED => self.data.language_changed(),
            ControlNotification::Unknown(access::UPDATE) => self.update_access(),
            ControlNotification::Unknown(access::INVALIDATE) => self.access.forget(),
            _ => {}
        }
    }
}

#[godot_api]
impl RuinView {
    /// For `set_image_texture`: the texture's alpha means nothing, and the picture covers what's behind it.
    #[constant]
    pub const OPAQUE: Alpha = 0;

    /// For `set_image_texture`: what's behind shows through where the texture's alpha says so.
    #[constant]
    pub const TRANSPARENT: Alpha = 1;

    /// For `takes_input`: the page keeps the mouse and touches where it shows something.
    #[constant]
    pub const TAKES_SHOWN: Taking = 0;

    /// For `takes_input`: the page keeps the mouse and touches everywhere on it, as a window does.
    #[constant]
    pub const TAKES_EVERYWHERE: Taking = 1;

    /// For `takes_input`: the page keeps nothing, and only watches.
    #[constant]
    pub const TAKES_NOTHING: Taking = 2;

    /// A button or link was activated, by a click, a key or a gamepad. `id` is the element's, empty when it has
    /// none.
    #[signal]
    fn activated(id: GString);

    /// The user changed a field, a slider, a checkbox, a radio button or a select. `value` is what
    /// `get_element_value` returns for it.
    #[signal]
    fn value_changed(id: GString, value: Variant);

    /// The user pressed Enter in a text field. `value` is its text.
    #[signal]
    fn submitted(id: GString, value: Variant);

    /// The page's focus moved to an element.
    #[signal]
    fn element_focused(id: GString);

    /// A finger tapped a touch control that takes `gestures`, `at` a point of the view: the `count`th time in a row.
    #[signal]
    fn tapped(id: GString, at: Vector2, count: i32);

    /// A finger lay still for half a second on a touch control that takes `gestures`.
    #[signal]
    fn long_pressed(id: GString, at: Vector2);

    /// A finger flicked across a touch control that takes `gestures`, by `speed` pixels a second.
    #[signal]
    fn swiped(id: GString, speed: Vector2);

    /// Two fingers moved on a touch control that takes `gestures`: how far they panned since the last of these, how many
    /// times as far apart they are, and how many degrees they turned.
    #[signal]
    fn pinched(id: GString, pan: Vector2, scale: f32, degrees: f32);

    /// A node of the 3D scene in an element was clicked: `node` is its name, or that of the nearest group around it that
    /// has one.
    #[signal]
    fn scene_clicked(id: GString, node: GString);

    /// While `read_aloud` is on: a line for a voice of the game's own to say. One that `interrupts` cuts off what's being
    /// said, and the others wait for it to end. `language` is the page's there, such as `pt-BR`, or empty.
    #[signal]
    fn spoken(text: GString, interrupts: bool, language: GString);

    /// The page opened, or opened again, and its first frame is laid out: what the game writes into the page goes
    /// here, so it's written again after a reload.
    #[signal]
    fn page_loaded();

    #[func]
    fn set_page(&mut self, page: GString) {
        self.page = page;
        self.markup = None;
        self.unopened = true;
    }

    #[func]
    fn set_gpu(&mut self, gpu: bool) {
        if self.gpu != gpu {
            self.gpu = gpu;
            self.unopened = true;
        }
    }

    #[func]
    fn set_takes_input(&mut self, takes: Taking) {
        self.takes_input = takes;
        self.follow_takes();
    }

    #[func]
    fn set_on_screen_keyboard(&mut self, on: bool) {
        self.on_screen_keyboard = on;
        let mode = self.keyboard_mode();
        if let Some(page) = self.open.as_mut() {
            page.doc.set_keyboard_mode(User::FIRST, mode);
        }
    }

    /// Opens the page again, as it is on disk now. Returns whether it could.
    #[func]
    pub fn reload(&mut self) -> bool {
        self.unopened = true;
        self.page_mut().is_some()
    }

    /// Opens Ruin's inspector over the page, or closes it, as Ctrl+Shift+W does: from a debug menu, or where there's no
    /// keyboard. A build without it (`--no-default-features`) does nothing.
    #[func]
    pub fn show_inspector(&mut self, open: bool) {
        if let Some(page) = self.page_mut() {
            page.show_inspector(open);
        }
    }

    /// Says once more what the player is on and all it's in: for a button that asks "where am I?". Without `read_aloud` too.
    #[func]
    pub fn read_focus(&mut self) {
        self.read(Narrator::read_focus);
    }

    /// Reads the whole page out from its top: for a button that does. Without `read_aloud` too.
    #[func]
    pub fn read_page(&mut self) {
        self.read(Narrator::read_page);
    }

    /// Says `to` in place of `word`, one of the voice's own such as "button" or "checked", for a page in another language.
    /// Returns whether it has that word: `get_voice_words` lists them.
    #[func]
    pub fn set_voice_word(&mut self, word: GString, to: GString) -> bool {
        let set = self.voice.narrator.set_word(&word.to_string(), &to.to_string());
        !matches!(set, ruin::Change::Failed(_))
    }

    /// The voice's own words, in English.
    #[func]
    pub fn get_voice_words(&self) -> PackedStringArray {
        Narrator::words().map(GString::from).collect()
    }

    /// Shows `html` instead of the file, until `page` is set again. Its links are read from `folder`. Returns whether
    /// it could.
    #[func]
    pub fn load_html(&mut self, html: GString, #[opt(default = "res://")] folder: GString
    ) -> bool {
        self.markup = Some((html.to_string(), folder.to_string()));
        self.reload()
    }

    /// Whether a page is open.
    #[func]
    pub fn is_page_loaded(&mut self) -> bool {
        self.page_mut().is_some()
    }

    /// How far fingers moved on the page's `look` controls since this was last asked, in the view's pixels: what a camera
    /// turns by.
    #[func]
    pub fn take_look(&mut self) -> Vector2 {
        let scale = self.scale();
        let look = self.page_mut().map(|page| page.doc.take_look(User::FIRST));
        look.map_or(Vector2::ZERO, |(x, y)| Vector2::new(x, y) * scale)
    }

    /// Draws `texture` wherever the page draws the picture `src`: an `<img src>`, or a `url()` in its styles. Any
    /// `Texture2D` does, such as a SubViewport's `get_texture()`: it's drawn from as it is, never copied, so what a camera
    /// draws into it shows on the page each frame, with the page's corners, fits and filters. Say `TRANSPARENT` for a
    /// viewport whose background is. It stays for the pages opened after this one; `null` takes it back.
    ///
    /// With `gpu` off, the page shows the texture as it was when it was given.
    #[func]
    pub fn set_image_texture(
        &mut self,
        src: GString,
        texture: Option<Gd<Texture2D>>,
        #[opt(default = RuinView::OPAQUE)] alpha: Alpha,
    ) {
        let transparent = match alpha {
            Self::OPAQUE => false,
            Self::TRANSPARENT => true,
            other => {
                godot_error!("RuinView.set_image_texture: alpha is OPAQUE or TRANSPARENT, not {other}");
                return;
            }
        };
        self.textures.set(src.to_string(), texture, transparent);
    }

    /// Makes this the page on `host`, a control of a language that can't inherit this class: an internal child of
    /// it that shows on it and takes its input. Signals are the host's then, by their names in PascalCase.
    #[func(rename = _attach)]
    fn attach(&mut self, mut host: Gd<Control>) {
        self.host = Some(host.clone());
        let this = self.to_gd();
        let mut base = self.base_mut();
        base.set_name("RuinView");
        base.set_mouse_filter(MouseFilter::IGNORE);
        host.add_child_ex(&this).internal(InternalMode::FRONT).done();
    }

    /// Runs and draws a frame, for `on_notification`.
    #[func(rename = _frame)]
    fn frame(&mut self) {
        let host = self.host();
        if !host.is_inside_tree() {
            return;
        }
        if !self.unopened
            && self
                .open
                .as_mut()
                .is_some_and(|p| p.files.as_mut().is_some_and(Watched::changed))
        {
            (self.unopened, self.edited) = (true, true);
        }
        if self.page_mut().is_none() {
            // A game may give it one later, so not at once.
            let empty = self.page.is_empty() && self.markup.is_none();
            if empty && self.time > 2.0 && !std::mem::replace(&mut self.said_empty, true) {
                godot_warn!(
                    "Ruin: {} has no page to show. Set its Page to an HTML file, or put one beside its script with the \
                     script's name.",
                    host.get_name()
                );
            }
            return;
        }
        self.ask_follower();
        // Reading the game's values may have opened another page.
        if self.page_mut().is_none() {
            return;
        }
        if !std::mem::replace(&mut self.placed, true) {
            self.place();
        }
        self.fill_screen();
        // On a panel it's the panel's size, with as many pixels as it asks for.
        let on = self.panel.as_ref().map(|panel| panel.bind().layout());
        let (size, resolution) = on.unwrap_or_else(|| (self.host().get_size(), stretch_of(&host)));
        if on.is_some() && host.get_size() != size {
            self.with_host(|host| host.set_size(size));
        }
        let pixels = (size * resolution).round();
        let pixels = (pixels.x.max(1.0) as u32, pixels.y.max(1.0) as u32);
        let (scale, time) = (self.scale() * resolution, self.time);
        let scene = self.scene_texture(pixels);
        let node = self.to_gd().upcast::<Node>();
        let Some(page) = self.open.as_mut() else { return };
        page.set_in_world(on.is_some());
        if let Some(gpu) = page.gpu() {
            gpu.scene = scene;
        }
        self.textures.flush(page);
        if self.follow_user_settings {
            page.doc.follow_user_settings();
        }
        self.data.follow_language(&node, &mut page.doc);
        let wrong = self.data.flush(&mut page.doc);
        let drew = page.frame(pixels, scale, time);
        let cursor = input::cursor_shape(page.cursor());
        let said = self.voice.follow(&page.doc, self.read_aloud);
        let happened = page.happened();
        let warnings = std::mem::take(&mut self.data.warnings);
        for message in warnings.into_iter().chain(wrong.into_iter().map(|e| e.message)) {
            godot_warn!("Ruin: {message}");
        }
        // Whole pixels of the screen, when the window is stretched.
        self.surface.set_exact(resolution == 1.0);
        let shown = Vector2::new(pixels.0 as f32, pixels.1 as f32) / resolution;
        let size = if resolution == 1.0 { size } else { shown };
        self.show_page(size, host.get_self_modulate(), drew);
        if self.cursor != cursor {
            self.cursor = cursor;
            self.with_host(|host| host.set_default_cursor_shape(cursor));
            if let Some(panel) = &self.panel {
                crate::panel::pointer::show_cursor(panel, cursor);
            }
        }
        if std::mem::take(&mut self.announce) {
            self.emit("page_loaded", &[]);
        }
        self.tell(happened);
        self.say(&said);
        self.play_touch();
        self.sync_keyboard();
        self.follow_access();
    }

    /// Does what a screen reader asked of the page: action `number` (a `DisplayServer.AccessibilityAction`) to `node`.
    #[func(rename = _access_action)]
    fn access_action(&mut self, value: Variant, node: i64, number: i64) {
        let value = if value.is_nil() {
            String::new()
        } else {
            value.to_string()
        };
        let Some(page) = self.open.as_mut() else { return };
        let node = NodeId::from_bits(node as u64).filter(|&n| page.doc.tree().get(n).is_some());
        let Some((node, action)) = node.zip(access::action(number, &value)) else {
            return;
        };
        page.doc.access_action(User::FIRST, node, action);
        let happened = page.happened();
        self.with_host(|host| {
            if host.get_focus_mode() != FocusMode::NONE && !host.has_focus() {
                host.grab_focus();
            }
        });
        self.tell(happened);
    }

    #[func(rename = _host_input)]
    pub(crate) fn host_input(&mut self, event: Gd<InputEvent>) {
        let scale = self.scale();
        if let Ok(m) = event.clone().try_cast::<InputEventMouse>()
            && !input::is_emulated(&event)
        {
            self.mouse_at(m.get_position() / scale);
        }
        let Some(page) = self.open.as_mut() else { return };
        if input::is_emulated(&event) {
            // The other half of a touch, or of the mouse, that the page gets as it is. It's the page's where that was.
            if input::is_over_ui(page, &event, scale) {
                self.with_host(|host| host.accept_event());
            }
            return;
        }
        let taken = input::forward(page, &event, scale).iter().any(|r| r.taken);
        let happened = page.happened();
        let button = event.clone().try_cast::<InputEventMouseButton>().ok();
        let finger = event.try_cast::<InputEventScreenTouch>().ok();
        let pressed =
            button.as_ref().is_some_and(|b| b.is_pressed()) || finger.as_ref().is_some_and(|f| f.is_pressed());
        self.keyboard.tapped |= button.is_some_and(|b| b.get_button_index() == MouseButton::LEFT && !b.is_pressed())
            || finger.is_some_and(|f| !f.is_pressed());
        if taken {
            self.with_host(|host| {
                if pressed && host.get_focus_mode() != FocusMode::NONE && !host.has_focus() {
                    host.grab_focus();
                }
                host.accept_event();
            });
        }
        self.tell(happened);
        self.play_touch();
    }

    /// All of the window's input, for what the player plays with: a page without Godot's focus has none of its own, and
    /// a HUD's touch controls hide while they play with a gamepad.
    #[func(rename = _window_input)]
    fn window_input(&mut self, event: Gd<InputEvent>) {
        if let Some(page) = self.open.as_mut() {
            input::follow(page, &event);
        }
    }

    /// `has_point`, for the host.
    #[func(rename = _covers)]
    pub(crate) fn covers(&self, at: Vector2) -> bool {
        let on_it = Rect2::new(Vector2::ZERO, self.host().get_size()).contains_point(at);
        let at = at / self.scale();
        on_it && self.open.as_ref().is_some_and(|page| page.covers(at.x, at.y))
    }

    #[func(rename = _host_blurred)]
    fn host_blurred(&mut self) {
        self.keyboard.close();
        self.composer.close();
        if let Some(page) = self.open.as_mut() {
            page.input(Input::Blur);
        }
    }

    /// An input method is composing `text`, for the view that has Godot's focus.
    #[func(rename = _compose)]
    fn compose(&mut self, text: GString, caret: i32) {
        if !self.host().has_focus() {
            return;
        }
        let Some(page) = self.open.as_mut() else { return };
        compose::compose(page, &text.to_string(), caret);
        let happened = page.happened();
        self.tell(happened);
    }

    #[func(rename = _pads_changed)]
    fn pads_changed(&mut self, _device: i64, _connected: bool) {
        if let Some(page) = self.open.as_mut() {
            input::find_pad(page);
        }
    }

    #[func(rename = _host_left)]
    pub(crate) fn host_left(&mut self) {
        let (x, y) = self.mouse;
        if let Some(page) = self.open.as_mut() {
            page.input(Input::PointerLeave(Pointer::mouse(x, y)));
        }
    }
}

impl RuinView {
    /// Sends the page the mouse at a point of the view. Returns whether it took it.
    pub(crate) fn point(&mut self, at: Vector2, input: impl FnOnce(Pointer) -> Input<'static>) -> bool {
        let at = at / self.scale();
        self.mouse = (at.x, at.y);
        let Some(page) = self.open.as_mut() else { return false };
        let taken = page.input(input(Pointer::mouse(at.x, at.y))).taken;
        let happened = page.happened();
        self.tell(happened);
        self.play_touch();
        taken
    }

    /// Notes where the mouse is, in CSS pixels.
    pub(crate) fn mouse_at(&mut self, at: Vector2) {
        self.mouse = (at.x, at.y);
    }

    /// The shape of the mouse over what it's on.
    pub(crate) fn cursor(&self) -> CursorShape {
        self.cursor
    }

    /// Takes in the panel the host is on now, if it's on one, which then has this page.
    fn join_panel(&mut self) {
        let parent = self.host().get_parent();
        self.panel = parent.and_then(|p| p.try_cast::<RuinPanel3D>().ok());
        let Some(mut panel) = self.panel.clone() else { return };
        panel.bind_mut().view = Some(self.to_gd());
        self.with_host(|host| {
            // The mouse finds it in the world, and never where the control would be. The arrow keys go to controls on the
            // screen alone.
            host.set_mouse_filter(MouseFilter::IGNORE);
            host.set_focus_mode(FocusMode::CLICK);
        });
    }

    fn leave_panel(&mut self) {
        let this = self.to_gd();
        if let Some(mut panel) = self.panel.take()
            && panel.is_instance_valid()
        {
            panel.bind_mut().view.take_if(|view| *view == this);
        }
    }

    /// Fills what the host is in when nobody gave it a size: one made in a script has none, and one from the editor's Add
    /// Node has 40 by 40 pixels, which shows a page's corner.
    fn place(&mut self) {
        let host = self.host();
        let sides = [Side::LEFT, Side::TOP, Side::RIGHT, Side::BOTTOM];
        let anchored = sides.iter().any(|&s| host.get_anchor(s) != 0.0);
        let parent = host.get_parent();
        let held = parent.as_ref().is_some_and(|p| p.is_class("Container"));
        if self.panel.is_some() || anchored || held {
            return;
        }
        let (at, size) = (host.get_position(), host.get_size());
        let editors = size == Vector2::new(40.0, 40.0) && host.get_custom_minimum_size() == Vector2::ZERO;
        if size == Vector2::ZERO || (editors && at == Vector2::ZERO) {
            // Anchors are to the control it's in, or to the screen. In a Node2D they're to nothing.
            if parent.is_some_and(|p| p.is_class("Node2D")) {
                self.filled = Some(size);
            } else {
                self.with_host(|host| host.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT));
            }
        } else if editors {
            godot_warn!(
                "Ruin: {} shows a corner of its page, 40 by 40 pixels, the size the editor gives a new control. Give it a \
                 size, or choose Full Rect among the editor's anchor presets.",
                host.get_name()
            );
        }
    }

    /// Keeps the host as big as the screen, when it's there that it fills.
    fn fill_screen(&mut self) {
        let Some(filled) = self.filled else { return };
        let host = self.host();
        if host.get_size() != filled {
            // The game has sized it since.
            self.filled = None;
            return;
        }
        let screen = host.get_viewport().map_or(filled, |v| v.get_visible_rect().size);
        if screen != filled {
            self.with_host(|host| host.set_size(screen));
            self.filled = Some(self.host().get_size());
        }
    }

    /// The control the page is on.
    pub(crate) fn host(&self) -> Gd<Control> {
        self.host.clone().unwrap_or_else(|| self.to_gd().upcast())
    }

    /// `touch_device` and `touch_haptics`.
    pub(crate) fn touch_settings(&self) -> (i32, bool) {
        (self.touch_device, self.touch_haptics)
    }

    fn keyboard_mode(&self) -> KeyboardMode {
        if self.on_screen_keyboard {
            KeyboardMode::OnScreen
        } else {
            KeyboardMode::Host
        }
    }

    /// Opens the system's keyboard, where there is one, and its input method, for the field being typed in while the host
    /// has Godot's focus.
    fn sync_keyboard(&mut self) {
        let host = self.host();
        if !host.has_focus() {
            return;
        }
        let (scale, to_viewport) = (self.scale(), host.get_global_transform());
        let window = host.get_window().map(|w| w.get_window_id()).filter(|&id| id >= 0);
        let to_window = host
            .get_viewport()
            .map_or(Transform2D::IDENTITY, |v| v.get_final_transform())
            * host.get_global_transform_with_canvas();
        let Some(page) = self.open.as_ref() else { return };
        let css = |r: ruin::Rect| Rect2::new(Vector2::new(r.x, r.y) * scale, Vector2::new(r.w, r.h) * scale);
        self.keyboard.sync(page.typed_in(), |r| to_viewport * css(r));
        if let Some(window) = window {
            self.composer.sync(page.typed_in(), window, |r| to_window * css(r));
        }
    }

    /// Has Godot ask for what changed on the page for screen readers, while one is on.
    fn follow_access(&mut self) {
        // Godot 4.5 and newer have it.
        let mut tree = self.base().get_tree();
        let on = tree.has_method("is_accessibility_enabled") && tree.call("is_accessibility_enabled", &[]).to::<bool>();
        if !on {
            self.access.clear();
            return;
        }
        if self.open.as_ref().is_some_and(|page| self.access.follow(&page.doc)) {
            let mut host = self.host();
            // Beside the page's own elements, its control says which has the focus.
            let mut base = self.base_mut();
            base.call("queue_accessibility_update", &[]);
            drop(base);
            host.call("queue_accessibility_update", &[]);
        }
    }

    fn update_access(&mut self) {
        let element = |node: &mut Gd<Control>| node.call("get_accessibility_element", &[]).to::<Rid>();
        let mut this = self.to_gd();
        let act = this.callable("_access_action");
        let (root, host) = (element(&mut this.clone().upcast()), element(&mut self.host()));
        let _ = &mut this;
        self.access.update(root, host, self.scale(), &act);
    }

    /// Runs `f` on the host with this object let go of: what it does can call back in here (a signal whose handler
    /// sets a text, say).
    pub(crate) fn with_host<R>(&mut self, f: impl FnOnce(&mut Gd<Control>) -> R) -> R {
        let mut host = self.host();
        let _let_go = self.base_mut();
        f(&mut host)
    }

    /// Emits signal `name` on the host: as it is when that's this node, and by its PascalCase name when a C# script
    /// declares it.
    pub(crate) fn emit(&mut self, name: &str, args: &[Variant]) {
        let hosted = self.host.is_some();
        let pascal = StringName::from(pascal_case(name).as_str());
        self.with_host(|host| {
            if !hosted {
                host.emit_signal(name, args);
            }
            if host.has_signal(&pascal) {
                host.emit_signal(&pascal, args);
            }
        });
    }

    /// Says each line with Godot's voice, and hands it to the game's.
    fn say(&mut self, said: &[Spoken]) {
        let rate = self.voice_rate;
        for s in said {
            self.voice.say(s, rate);
            let language = s.language.as_deref().unwrap_or_default();
            let args = [s.text.to_variant(), s.interrupts.to_variant(), language.to_variant()];
            self.emit("spoken", &args);
        }
    }

    fn read(&mut self, of: impl for<'a> FnOnce(&'a mut Narrator, &Document, User) -> &'a [Spoken]) {
        self.page_mut();
        let Some(page) = self.open.as_ref() else { return };
        let said = of(&mut self.voice.narrator, &page.doc, User::FIRST).to_vec();
        self.say(&said);
    }

    /// Emits the signals for what happened on the page.
    pub(crate) fn tell(&mut self, happened: Vec<Happened>) {
        self.take_page_events();
        self.keyboard.submitted |= happened.iter().any(|h| matches!(h, Happened::Submitted(_)));
        for h in happened {
            // A handler before may have opened another page, or removed the element.
            let Some(page) = self.open.as_ref() else { return };
            let doc = &page.doc;
            let id = |node| elements::id_of(doc, node).to_variant();
            let (signal, args) = match h {
                Happened::Activated(n) => ("activated", vec![id(n)]),
                Happened::Changed(n) => ("value_changed", vec![id(n), elements::value_of(doc, n)]),
                Happened::Submitted(n) => ("submitted", vec![id(n), elements::value_of(doc, n)]),
                Happened::Focused(n) => ("element_focused", vec![id(n)]),
                Happened::ClickedScene(view, n) => {
                    let name = scenes::name_of(doc, view, n).unwrap_or_default();
                    ("scene_clicked", vec![id(view), name.to_variant()])
                }
            };
            self.emit(signal, &args);
        }
    }

    /// The page, opened now if it's due.
    pub(crate) fn page_mut(&mut self) -> Option<&mut Page> {
        if std::mem::take(&mut self.unopened) {
            // The old page's texture goes with it, but for one that its files bring back.
            let edited = std::mem::take(&mut self.edited);
            let mut old = self.open.take().filter(|_| edited);
            let opened = match &self.markup {
                Some((html, base)) => Ok(Page::from_markup(html, base, self.gpu)),
                None if self.page.is_empty() => Err(String::new()),
                None => Page::open(&self.page.to_string(), self.gpu),
            };
            if let (Err(e), Some(mut old)) = (&opened, old.take_if(|_| opened.is_err())) {
                // The page on screen stays, with its data, until its files are saved right.
                godot_error!("Ruin couldn't open {} again: {e}", self.page);
                if let Some(files) = &mut old.files {
                    files.refuse();
                }
                self.open = Some(old);
                return self.open.as_mut();
            }
            self.data.close();
            self.textures.close();
            self.surface.draw(&[], Vector2::ZERO, Color::WHITE, true);
            match opened {
                Ok(mut page) => {
                    input::find_pad(&mut page);
                    page.doc.set_keyboard_mode(User::FIRST, self.keyboard_mode());
                    page.doc.set_takes(self.takes());
                    if let Some(old) = &mut old {
                        page.follow(old);
                    }
                    let node = self.to_gd().upcast();
                    self.data.open(&node, &page.doc);
                    self.open = Some(page);
                    self.announce = true;
                }
                Err(_) if self.page.is_empty() => {}
                Err(e) => godot_error!("Ruin couldn't open {}: {e}", self.page),
            }
        }
        self.open.as_mut()
    }

    /// Takes the host's input, the first time it enters the tree, and shows the page on it.
    fn enter(&mut self) {
        let this = self.to_gd();
        let first = !std::mem::replace(&mut self.connected, true);
        let canvas = self.with_host(|host| {
            if first {
                // A control's defaults are for a label. What the scene set to something else stays.
                if host.get_focus_mode() == FocusMode::NONE {
                    host.set_focus_mode(FocusMode::ALL);
                }
                if host.get_mouse_filter() == MouseFilter::STOP {
                    host.set_mouse_filter(MouseFilter::PASS);
                }
                host.connect("gui_input", &this.callable("_host_input"));
                host.connect("focus_exited", &this.callable("_host_blurred"));
                host.connect("mouse_exited", &this.callable("_host_left"));
                let mut pads = godot::classes::Input::singleton();
                pads.connect("joy_connection_changed", &this.callable("_pads_changed"));
            }
            host.get_canvas_item()
        });
        self.surface.show_in(canvas);
        self.follow_window();
        self.join_panel();
        self.follow_takes();
        if first {
            self.find_page();
            let ears = RuinEars::of(this);
            let mut base = self.base_mut();
            base.add_child_ex(&ears).internal(InternalMode::BACK).done();
        }
        self.base_mut().set_process_internal(true);
    }

    /// Takes the page beside the node's own script, by the script's name, when nothing gave it one. C#'s looks for its own.
    fn find_page(&mut self) {
        if !self.page.is_empty() || self.markup.is_some() || self.host.is_some() {
            return;
        }
        let script = self.to_gd().get_script();
        let path = script.map(|s| s.get_path().to_string()).unwrap_or_default();
        let Some(stem) = path.strip_suffix(".gd") else { return };
        let dashed = |stem: &str| match stem.rsplit_once('/') {
            Some((folder, name)) => format!("{folder}/{}.html", name.replace('_', "-")),
            None => stem.to_owned(),
        };
        let found = [format!("{stem}.html"), dashed(stem)]
            .into_iter()
            .find(|f| files::is_there(f));
        if let Some(found) = found {
            self.set_page(GString::from(&found));
        }
    }

    /// Listens to the window the host is in now.
    fn follow_window(&mut self) {
        let hears = self.to_gd().callable("_window_input");
        if let Some(mut window) = self.host().get_window()
            && !window.is_connected("window_input", &hears)
        {
            window.connect("window_input", &hears);
        }
    }

    fn show_page(&mut self, size: Vector2, modulate: Color, drew: bool) {
        if self.panel.is_some() {
            // Cameras draw it. Clearing what it draws on the screen makes a game in low processor mode show a frame.
            return self.surface.draw(&[], size, modulate, drew);
        }
        let Some(page) = self.open.as_ref() else { return };
        // On the GPU the scene is in the page's texture; the CPU's image goes over it.
        let scene = self
            .scene
            .as_ref()
            .filter(|_| !page.drawn_by_gpu())
            .and_then(|s| s.get_texture())
            .map(Gd::upcast);
        #[cfg(feature = "inspector")]
        let over = page.inspector.texture();
        #[cfg(not(feature = "inspector"))]
        let over = None;
        let textures: Vec<_> = scene.into_iter().chain(page.texture()).chain(over).collect();
        self.surface.draw(&textures, size, modulate, drew);
    }

    /// The scene's picture on the RenderingDevice, after making the scene `size` pixels.
    fn scene_texture(&mut self, size: (u32, u32)) -> Option<Rid> {
        let scene = self.scene.as_mut()?;
        let size = Vector2i::new(size.0 as i32, size.1 as i32);
        if scene.get_size() != size {
            scene.set_size(size);
        }
        let rid = scene.get_texture()?.get_rid();
        let rd = RenderingServer::singleton().texture_get_rd_texture(rid);
        rd.is_valid().then_some(rd)
    }

    pub(crate) fn scale(&self) -> f32 {
        if self.zoom.is_finite() && self.zoom > 0.0 {
            self.zoom
        } else {
            1.0
        }
    }
}

/// How many pixels of the window a pixel of `host`'s viewport is: 1 but where the project stretches its interface to the window
/// (the stretch mode `canvas_items`), and the page is to be drawn as sharp as the window is.
fn stretch_of(host: &Gd<Control>) -> f32 {
    let Some(viewport) = host.get_viewport() else {
        return 1.0;
    };
    let scale = viewport.get_final_transform().scale();
    let most = scale.x.abs().max(scale.y.abs());
    // Rounding in Godot's matrices isn't a stretch.
    if !most.is_finite() || most <= 0.0 || (most - 1.0).abs() < 1e-3 {
        1.0
    } else {
        most.min(8.0)
    }
}

/// `value_changed` as `ValueChanged`.
fn pascal_case(name: &str) -> String {
    name.split('_')
        .flat_map(|word| {
            let mut chars = word.chars();
            chars.next().map(|c| c.to_ascii_uppercase()).into_iter().chain(chars)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signals_have_pascal_case_names() {
        assert_eq!(pascal_case("value_changed"), "ValueChanged");
        assert_eq!(pascal_case("activated"), "Activated");
    }
}
