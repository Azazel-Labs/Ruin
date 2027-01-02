//! A window for a Ruin page, drawn on the GPU or CPU and reloaded live.
//!
//! Feature `window` has the GPU renderer, on wgpu, and Ruin's CPU renderer, which presents through softbuffer.
//! [`Options::renderer`] selects either one explicitly or tries the GPU and falls back to the CPU when
//! initialization fails or the only adapter is a CPU standing in for a GPU. Feature `window-software` has only the CPU
//! renderer, with no GPU dependency.
//!
//! [`run`] opens a page in a window. When the page or a style sheet it links to changes on disk, it's read
//! again and the window shows the new version; if the new version has errors, they're printed and the
//! window keeps showing the last version that had none. By default the window draws every frame, as a game does, and
//! each frame uses retained drawing data. On the GPU, nothing uploads when nothing changed and scrolling
//! updates the view uniform; on the CPU, scrolling redraws the viewport while keeping glyph/path caches.
//! `:hover` and `:active` follow the mouse. Paint-only changes restyle the affected elements and update their
//! drawing commands without laying out the page again.
//! Set [`Options::event_driven`] to sleep when idle in either threading model. Input and system repaints wake
//! it, while document animations keep it drawing. Live reload still checks watched files every 100 ms;
//! [`run_app`] has no watched files and waits without an idle polling timer.
//!
//! With [`Options::threads`] (the default) the work is a pipeline of three threads, as an engine runs it: the
//! window's thread only takes the system's events and passes them on; the page's thread runs the document
//! (input, styles, layout, the display list) and sends each frame's change as a [`FrameDelta`](ruin::document::FrameDelta); the render
//! thread keeps a [`Mirror`](ruin::document::Mirror) of the display list, applies what changed and presents.
//! A long restyle or layout never holds up the window's events; rendering can overlap the next frame's layout.
//!
//! The window's input goes to the page through [`Document::input`] as it comes: the mouse (every button), touch
//! (taps, drags that scroll and fling, pinches), a touchpad's gestures, keys named as a browser names them on
//! whatever layout is on, and the system's input method, which is turned on while a field's being typed into
//! (off for a password) with its candidates by the caret. Tab and Shift+Tab move the focus, the arrow keys move
//! it by direction once something's focused, and a click focuses what it lands on. Enter, Space let go or a
//! click activates the focused button or link (the window prints which with [`Options::log_events`]). What the page doesn't take scrolls the
//! page: the wheel past a scroll container's end, the arrow and page keys, a fling. Copy, cut and paste use the
//! system's clipboard, so text moves between the page and other programs, or the one in [`Options::clipboard`]. With [`Options::on_screen_keyboard`], Enter or a click on a field opens
//! Ruin's on-screen keyboard instead. Escape leaves a field, or else, with [`Options::escape_closes`], closes the window.
//!
//! An app [`run_app`] runs owns the window as a game's UI does: each frame it gets an [`AppFrame`] with the input
//! the page didn't take ([`AppInput`], [`AppFrame::is_down`]), the mouse's own motion, the window to command
//! (fullscreen, the cursor locked or hidden, its title) and, on the GPU, the device to draw its view into a
//! texture the page shows ([`AppFrame::set_texture`]). The window's look is the options' ([`Options::title`],
//! [`Options::icon`], [`Options::decorations`], [`Options::transparent`] and the rest).
//!
//! With feature `derive`, `run_game` is the least to write: a page, and a struct of yours that has what it shows and calls.
//!
//! With feature `inspector`, Ctrl+Shift+W opens the widget reflector over the page; Escape closes it first.
//! Omit the feature to compile out the overlay, shortcut and its dependency. The inspected document and the
//! inspector have separate trees, styles, focus and renderers, in either threading mode.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

/// What a clipboard given in [`Options::clipboard`] implements.
pub use crate::document::Clipboard;
use crate::document::{
    Button, Damage, Document, EdgeInsets, Gesture, Input as PageInput, InputMode, KeyEvent, KeyboardLayout, MediaInput,
    MediaPreferences, MediaResolution, NodeId, Platform, Pointer, ScaledList, ScreenDensity, User, UserSettings,
    Viewport,
};
use crate::fx::effect::Effects;
use crate::paint::vision::ColorVision;
use crate::render::{ATLAS_BUDGET, IMAGE_BUDGET};
#[cfg(feature = "window")]
pub use app::GpuContext;
pub use app::{AppFrame, AppInput, CursorGrab, FrameFn, MakeApp, TouchPhase as AppTouchPhase};
#[cfg(feature = "window")]
pub use canvas::{CanvasDraw, CanvasFrame};
pub use canvas::{Canvases, SharedCanvases};
pub use clipboard::SharedClipboard;
#[cfg(feature = "derive")]
pub use game::run_game;
pub use icon::Icon;
#[cfg(feature = "linux-console-kms")]
pub use kms::{KeyboardNames, Kms, KmsHost, ScreenMode};
pub use pads::Gamepads;
pub use repaint::RepaintHandle;
#[cfg(feature = "script")]
pub use scripts::ScriptSetup;
/// The windowing library the host is built on, for what [`AppFrame::window`] offers.
pub use winit;
use winit::application::ApplicationHandler;
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event::{DeviceEvent, DeviceId, StartCause, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::keyboard::ModifiersState;
use winit::window::{CursorIcon, ImePurpose, Window, WindowId};

use clipboard::WindowClipboard;
use files::{report, watch_list};
use gfx::Gfx;
pub use gfx::Renderer;
use input::{FileDrag, Input};
use pipeline::{HostEvent, Piped};
use setup::configure;

use crate::winit::PHONE;

/// How often the page's files are checked for changes.
const POLL: Duration = Duration::from_millis(100);
/// CSS pixels per mouse-wheel line, and per arrow key.
const LINE: f32 = crate::document::WHEEL_LINE;
/// How much of the window's height Page Up and Page Down scroll by: what's left shows what came before.
const PAGE: f32 = 0.875;
/// Frame deltas in flight between the page's thread and the render thread: the page's thread records the next
/// frame while the render thread draws this one, and waits when it's that far ahead.
const DELTAS: usize = 2;

/// How to open the window.
#[derive(Clone, Debug)]
pub struct Options {
    /// Native renderer selection. Auto uses the GPU if available, then the optional software backend.
    pub renderer: Renderer,
    /// The window's initial inner size, in CSS pixels.
    pub size: (f32, f32),
    /// Look for font families among the installed fonts (see [`Document::set_system_fonts`]).
    pub system_fonts: bool,
    /// Type into text fields on Ruin's on-screen keyboard (see
    /// [`KeyboardMode::OnScreen`](crate::document::KeyboardMode::OnScreen)).
    pub on_screen_keyboard: bool,
    /// Read the gamepads plugged in, where the system has them for the `gamepads` feature (part of `window`):
    /// Windows, macOS and Linux. Each is a player of its own by default; a game for one player wants
    /// [`Gamepads::OnePlayer`]. [`Gamepads::Off`] for an app that reads them itself.
    pub gamepads: Gamepads,
    /// Tick a phone's motor as a finger presses one of the page's touch controls (its `touch-control` elements), as
    /// the phone's own keys do, if the user has that on: iOS and Android. On by default.
    pub touch_haptics: bool,
    /// How that keyboard lays out its letters (see [`Document::set_keyboard_layout`]).
    pub keyboard_layout: KeyboardLayout,
    /// Run the page on a thread of its own and draw on another, leaving the window's thread only its events
    /// (the default); without it all three run on the window's thread, one after another.
    pub threads: bool,
    /// Sleep between input/repaint events when the document has no animation or timed interaction.
    /// False by default for game-style, continuously called apps. In this mode an app callback runs on
    /// wakeups only; use [`Options::repaint`] for app timers and background state changes.
    pub event_driven: bool,
    /// Optional app-owned wake requests and deadlines, usable from background threads and frame callbacks.
    /// Without a handle, no repaint-request state is allocated. See [`RepaintHandle`].
    pub repaint: Option<RepaintHandle>,
    /// The clipboard copy and paste go through. `None` (the default) is the system's, with the
    /// `system-clipboard` feature (on by default), or one the window keeps for itself where there's no system
    /// clipboard or without the feature.
    pub clipboard: Option<SharedClipboard>,
    /// The effects pages can name in CSS (`effect: <name>`), given to the page each time it's read (see
    /// [`Document::set_effects`]). None by default.
    pub effects: Effects,
    /// The layouts pages can name in CSS (`display: -ruin-layout(<name>)`), given to the page each time it's read (see
    /// [`Document::set_layouts`]). None by default.
    pub layouts: crate::layout::custom::Layouts,
    /// Fonts for characters no font a page chose nor the built-in has, given to the page each time it's read
    /// (see [`Document::add_fallback_font`]). None by default.
    pub fallback_fonts: Vec<crate::document::FallbackFont>,
    /// The GPU atlas budget for glyph and path masks, [`ATLAS_BUDGET`] (64 MiB) by default. It takes more than 16 MiB only
    /// while a frame's own masks need it. Does not configure CPU raster caches.
    pub atlas_budget: u64,
    /// The bytes of GPU memory pictures may take, [`IMAGE_BUDGET`] (256 MiB) by default: past it, the biggest are
    /// drawn softer. GPU only.
    pub image_budget: u64,
    /// Wait for the display's refresh to present GPU frames (the default). Native software presentation
    /// follows the platform compositor and does not expose a swap-interval setting.
    pub vsync: bool,
    /// Show frames a second and frame times in the window's title, twice a second, and the GPU's time for a
    /// frame where the GPU renderer's device has timestamp queries.
    pub show_fps: bool,
    /// Show the perf overlay over the page from the start ([`crate::render::PerfOverlay`]): the last frames'
    /// times with the rebuilt ones marked, the costliest elements and why the page was last built again, to
    /// freeze, step back through and save. Off by default; an app turns it on and off with
    /// [`AppFrame::perf_overlay`].
    pub perf_overlay: bool,
    /// The key that shows and hides the perf overlay (`"F3"`, `"Ctrl+Shift+P"`, see
    /// [`crate::render::PerfOverlay::set_hotkey`]). None by default: a shipped game leaves it out.
    pub perf_overlay_key: Option<String>,
    /// Print the GPU's time for a frame span by span (each target, pass, backdrop and canvas, by the names a frame
    /// debugger shows them under) to stderr, twice a second, where the GPU renderer's device has timestamp
    /// queries. Off by default; off, nothing is timed.
    pub gpu_passes: bool,
    /// How big a CSS pixel is on the screen, in place of what the window finds (see
    /// [`Document::set_screen_density`]): `None` (the default) measures the screen the window is on where the
    /// system says how big it is (a monitor's EDID on Windows and Linux, the display's size on macOS), and
    /// guesses CSS's inch where it doesn't.
    pub screen_density: Option<ScreenDensity>,
    /// Explicit media preferences, which the system's don't change. With `None` every page follows what the user set in
    /// the system, as [`Document::set_user_settings`] says: less motion (Windows, macOS and Linux), more contrast (macOS
    /// and Linux), and on a page with the native style ([`crate::document::NATIVE_STYLE`]) light or dark. What the app sets
    /// itself, through `Document::set_media_preferences` on the page thread, stays.
    pub media_preferences: Option<MediaPreferences>,
    /// The user's text size over the usual one (`env(preferred-text-scale)`), 2 for twice as big, to see how the page does
    /// with it. `None` (the default) follows what they set in the system.
    pub text_scale: Option<f32>,
    /// Shows the page as someone who sees color this way does, to find out what it says by color alone. The CPU draws
    /// it then, whatever [`Options::renderer`] is.
    pub color_vision: Option<ColorVision>,
    /// The system whose look the native style has, to preview another's while making an app (see
    /// [`Document::set_platform`]). `None` (the default) is the system the app runs on.
    pub platform: Option<Platform>,
    /// Explicit pointing capabilities; None preserves document values. No input-device inference.
    pub media_input: Option<MediaInput>,
    /// Override media-query resolution; None uses the window output scale.
    pub media_resolution: Option<MediaResolution>,
    /// The app Android started, as its `android_main` was given it: a window can't open there without it. The type is
    /// [`winit`]'s, `winit::platform::android::activity::AndroidApp`.
    #[cfg(target_os = "android")]
    pub android_app: Option<winit::platform::android::activity::AndroidApp>,
    /// What draws the page's `canvas` elements: none by default, when a canvas shows what's under it on the GPU
    /// and the CPU renderer can't draw the page.
    pub canvases: Option<SharedCanvases>,
    /// Open the inspector (feature `inspector`, Ctrl+Shift+W) in a window of its own, the page's window outlining
    /// what's picked (the default); false docks it in the page's window. Its Window and Into page buttons move it
    /// either way, and it opens where it last was.
    pub inspector_window: bool,
    /// Runs the page's script blocks (feature `script`) with the runtimes this registers, each frame, and reloads
    /// them live: a block whose `src` file changed swaps in alone, and a page read again gets its blocks' state.
    /// Problems with them print as diagnostics do. None by default: blocks don't run.
    #[cfg(feature = "script")]
    pub scripts: Option<ScriptSetup>,
    /// Lets `ruin inspect` on this computer, or another, look into the page (feature `remote`): where to listen for it.
    /// `None` (the default) doesn't listen. What to type there is printed; [`AppFrame::remote`] has the code to show on
    /// a device whose output nobody sees.
    #[cfg(feature = "remote")]
    pub remote: Option<crate::remote::Listen>,
    /// Shows the page in browsers as it runs, as a browser source in OBS has it (feature `cast`): where to listen for
    /// them. `None` (the default) doesn't listen. The address to open is printed, and [`AppFrame::cast`] has it.
    #[cfg(feature = "cast")]
    pub cast: Option<crate::cast::Listen>,
    /// The window's title. `None` (the default) is the page's file name and Ruin's for [`run`], and the name
    /// [`run_app`] is given.
    pub title: Option<String>,
    /// The app's id on Linux, such as `org.example.Notes`, which is the name of its `.desktop` file without the ending:
    /// how a desktop or a phone knows that the window is the app it started, and shows its name and icon. `None` (the
    /// default) is the program's file name. Other systems have no use for it.
    pub app_id: Option<String>,
    /// The window's icon, where the system shows one (Windows and X11).
    pub icon: Option<Icon>,
    /// Open filling the screen, without a border.
    pub fullscreen: bool,
    /// The system's border and title bar (the default); without them the page can draw its own, which the window is
    /// dragged by where its CSS says `window-drag: move`.
    pub decorations: bool,
    /// Let the window be resized (the default).
    pub resizable: bool,
    /// The smallest and largest the window's inner size may be, in CSS pixels.
    pub min_size: Option<(f32, f32)>,
    pub max_size: Option<(f32, f32)>,
    /// Open maximized.
    pub maximized: bool,
    /// Let the desktop show through where the page is see-through, on the GPU where the system allows it: the
    /// page is drawn on nothing rather than white.
    pub transparent: bool,
    /// Keep the window over others.
    pub always_on_top: bool,
    /// Close the window on an Escape nothing took, as a viewer does. Off by default: an app has Escape (see
    /// [`AppInput::Key`]).
    pub escape_closes: bool,
    /// Print what the page's buttons, fields and drops did, as a viewer does. Off by default.
    pub log_events: bool,
    /// Leave the window open when its close button's pressed, for the app to ask first: it hears
    /// [`AppInput::CloseRequested`] and closes with [`AppFrame::close`]. Only with [`run_app`].
    pub confirm_close: bool,
    /// Showing the page on Linux with no window system, straight on the screen: when to, and on which screen.
    #[cfg(feature = "linux-console-kms")]
    pub kms: Kms,
}

impl Default for Options {
    fn default() -> Options {
        Options {
            renderer: Renderer::Auto,
            size: (1000.0, 750.0),
            system_fonts: false,
            on_screen_keyboard: false,
            gamepads: Gamepads::default(),
            touch_haptics: true,
            keyboard_layout: KeyboardLayout::Qwerty,
            threads: true,
            event_driven: false,
            repaint: None,
            clipboard: None,
            effects: Effects::new(),
            layouts: crate::layout::custom::Layouts::new(),
            fallback_fonts: Vec::new(),
            atlas_budget: ATLAS_BUDGET,
            image_budget: IMAGE_BUDGET,
            vsync: true,
            show_fps: false,
            perf_overlay: false,
            perf_overlay_key: None,
            gpu_passes: false,
            screen_density: None,
            media_preferences: None,
            text_scale: None,
            color_vision: None,
            platform: None,
            media_input: None,
            media_resolution: None,
            #[cfg(target_os = "android")]
            android_app: None,
            canvases: None,
            inspector_window: true,
            #[cfg(feature = "script")]
            scripts: None,
            #[cfg(feature = "remote")]
            remote: None,
            #[cfg(feature = "cast")]
            cast: None,
            title: None,
            app_id: None,
            icon: None,
            fullscreen: false,
            decorations: true,
            resizable: true,
            min_size: None,
            max_size: None,
            maximized: false,
            transparent: false,
            always_on_top: false,
            escape_closes: false,
            log_events: false,
            confirm_close: false,
            #[cfg(feature = "linux-console-kms")]
            kms: Kms::default(),
        }
    }
}

/// Opens `page` in a window and runs until it's closed.
pub fn run(page: &Path, options: Options) -> Result<(), String> {
    run_page(open_page(page, options)?)
}

/// The page [`run`] opens, read from its file. Like [`app_page`], it isn't part of its caller: an unoptimized build
/// keeps room on the stack for every copy of a page a function makes, for as long as the function runs, and Windows
/// gives a program's main thread 1 MB of it. The window and the GPU's driver are opened with what's left.
#[inline(never)]
fn open_page(page: &Path, options: Options) -> Result<Box<Page>, String> {
    let mut doc = Document::open(page).map_err(|e| format!("can't read {}: {e}", page.display()))?;
    configure(&mut doc, &options);
    report(&doc, page, "opened");
    Ok(Box::new(Page::new(page.to_path_buf(), options, doc)))
}

/// Opens a window titled `name` on `doc` (an empty `Document::new()`, or one an app's markup made) and runs the
/// app `make` mounts on it until the window's closed, as an app would run: the page and the app on a thread of
/// their own, drawn on another (unless [`Options::threads`] is off). Each frame the app builds before the page's
/// update; nothing is reloaded from files.
///
/// `make` runs once, as the window opens, and returns what runs each frame, which owns the app's state:
///
/// ```no_run
/// # #[cfg(feature = "im")]
/// # fn main() -> Result<(), String> {
/// use ruin::Document;
/// use ruin::im::Context;
/// use ruin::window::{Options, run_app};
///
/// let options = Options { size: (480.0, 320.0), ..Options::default() };
/// run_app("Counter", Document::new(), options, Box::new(|doc, _window| {
///     let mut im = Context::new(doc);
///     let mut clicks = 0;
///     Box::new(move |doc, _frame| {
///         im.frame(doc, |ui| {
///             if ui.button("Click me").clicked() {
///                 clicks += 1;
///             }
///             ui.text(format_args!("{clicks} clicks"));
///         });
///     })
/// }))
/// # }
/// # #[cfg(not(feature = "im"))]
/// # fn main() {}
/// ```
///
/// For a page in a file and a struct with its values, `run_game` (feature `derive`) is less to write.
pub fn run_app(name: &str, doc: Document, options: Options, make: MakeApp) -> Result<(), String> {
    run_page(app_page(name, doc, options, make))
}

/// The page [`run_app`] runs `make`'s app on. Kept out of its caller, as [`open_page`] is.
#[inline(never)]
fn app_page(name: &str, mut doc: Document, mut options: Options, make: MakeApp) -> Box<Page> {
    configure(&mut doc, &options);
    options.title.get_or_insert_with(|| name.to_owned());
    let mut page = Page::new(PathBuf::from(name), options, doc);
    page.watched.clear();
    page.set_make(Some(make));
    Box::new(page)
}

fn run_page(page: Box<Page>) -> Result<(), String> {
    #[cfg(all(feature = "linux-console-kms", target_os = "linux"))]
    if kms::wanted(&page.options.kms) {
        return kms::run(page);
    }
    let threads = page.options.threads;
    let event_loop = system::event_loop(&page.options)?;
    pads::start(page.options.gamepads, event_loop.create_proxy());
    let repaint = page.options.repaint.clone();
    let _binding = repaint
        .as_ref()
        .map(|handle| {
            let proxy = event_loop.create_proxy();
            handle.bind(move || {
                _ = proxy.send_event(HostEvent::Repaint);
            })
        })
        .transpose()?;
    if threads {
        let mut app = Piped::new(event_loop.create_proxy(), repaint, Some(page));
        event_loop.run_app(&mut app).map_err(|e| e.to_string())?;
        app.stop();
        app.error.map_or(Ok(()), Err)
    } else {
        let mut app = App {
            proxy: event_loop.create_proxy(),
            #[cfg(feature = "access")]
            access: None,
            page,
            app: None,
            gfx: None,
            suspended: false,
            heard: system::Heard::from(&event_loop.create_proxy()),
            pressed: false,
            list: ScaledList::new(),
            next_poll: Instant::now(),
            error: None,
            perf_frame: overlay::OverlayFrame::default(),
            #[cfg(feature = "inspector")]
            inspector_frame: inspector::InspectorFrame::default(),
            #[cfg(feature = "inspector")]
            own_window: None,
            #[cfg(feature = "inspector")]
            surfaces: None,
        };
        event_loop.run_app(&mut app).map_err(|e| e.to_string())?;
        app.error.map_or(Ok(()), Err)
    }
}

/// What a window is asked of its input method.
#[derive(Clone, Copy, Debug, PartialEq)]
struct AskedIme {
    purpose: ImePurpose,
    /// Off, a field is typed into with plain keys alone.
    on: bool,
    /// Where the caret is, in window pixels.
    area: (i32, i32, u32, u32),
}

/// The page and what the window's input did to it: everything but the window and the GPU, so it can run on a
/// thread of its own.
struct Page {
    path: PathBuf,
    options: Options,
    doc: Document,
    watched: Vec<(PathBuf, Option<SystemTime>)>,
    /// The window's inner size, in device pixels.
    size: (u32, u32),
    /// Device pixels per CSS pixel.
    scale: f32,
    /// How far the page is scrolled, in CSS pixels.
    scroll: f32,
    /// The laid-out page's height, in CSS pixels.
    page_height: f32,
    /// How many of the frame's style diagnostics were printed.
    printed: usize,
    /// The pointer, in window pixels, while it's over the window.
    cursor: Option<(f32, f32)>,
    /// Where the pointer was last seen over the window, in window pixels: where a drag of files is taken to be,
    /// as the system doesn't say.
    last_cursor: (f32, f32),
    /// Files the system drags over the window, or dropped on it, not yet told to the page.
    files: FileDrag,
    /// The modifier keys held (Shift+Tab moves the focus back).
    modifiers: ModifiersState,
    /// The window, once it's open, for what the page wants of it (its input method, its cursor).
    window: Option<Arc<Window>>,
    /// What the window was last asked of its input method, while a field's being typed into.
    asked_ime: Option<AskedIme>,
    /// A finger tapped a text field since the window last heard what the page wants of it.
    tapped_field: bool,
    /// The page was last pressed by a finger, not a mouse: see [`Page::types_on_glass`].
    by_finger: bool,
    /// Where the pointer lies that nobody has moved since a finger pressed the page: see [`Page::rests`].
    resting: Option<(f32, f32)>,
    /// The field last kept in sight, and the height it had room in then: see [`Page::keep_typing_in_sight`].
    typed_in: Option<(NodeId, i32)>,
    /// Where the next frame scrolls the page.
    scroll_next: Option<f32>,
    /// The cursor the window shows.
    shown_cursor: String,
    /// The title bar the page draws, if it does: what it was pressed for.
    title_bar: title_bar::TitleBar,
    /// An input method is composing: the keys it takes type nothing of their own.
    composing: bool,
    /// While fingers are down, how far the page was scrolled when the first came down.
    touch_scroll: Option<f32>,
    /// What was last copied or cut, for pasting: plugged into the page, which copies and pastes through it.
    clipboard: SharedClipboard,
    /// When the page's animations started: when it was opened or last reloaded.
    started: Instant,
    /// Something changed that needs a frame.
    redraw: bool,
    /// The page asked for the window to close.
    exit: bool,
    /// How far in the system's bars and cutouts reach, in device pixels, not yet told to the page.
    safe_area: Option<EdgeInsets>,
    /// The scheme the icons on the system's bars were last colored for.
    #[cfg(target_os = "android")]
    bars: Option<crate::document::ColorScheme>,
    /// The page was read again since the last frame: its text engine numbers its fonts afresh.
    reloaded: bool,
    /// Makes the app that builds the page from Rust, until it's made on the page's thread.
    make: Option<MakeApp>,
    #[cfg(feature = "script")]
    scripts: scripts::PageScripts,
    /// What the app's frames are given: the input the page didn't take, what's held, the GPU.
    app: app::AppState,
    #[cfg(feature = "inspector")]
    inspector: Option<inspector::Inspector>,
    /// Routes input between the page and the inspector, and remembers what it's doing (a press, the shortcut
    /// held) while the inspector is closed too.
    #[cfg(feature = "inspector")]
    inspector_input: crate::reflector::InspectorInput,
    /// Where the inspector opens: where it was when it last closed.
    #[cfg(feature = "inspector")]
    inspector_place: crate::reflector::PanelPlace,
    /// How many times the inspector has wanted a window of its own: each time is numbered, so a window opened
    /// for an earlier time isn't taken for a later one.
    #[cfg(feature = "inspector")]
    inspector_windows: u64,
    /// Screen readers: whether one's listening, and what it was sent.
    #[cfg(feature = "access")]
    access: access::PageAccess,
    /// The accessibility tree update the last frame made, for the window's thread.
    #[cfg(feature = "access")]
    access_update: Option<accesskit::TreeUpdate>,
    /// The controls the system was told of, to light up the one the user looks at.
    #[cfg(target_os = "ios")]
    hover: hover::Told,
}

impl Page {
    /// Both host threading models use the same decision, including the optional inspector's clock.
    fn needs_frame(&self) -> bool {
        let active =
            !self.options.event_driven || self.redraw || self.doc.moves() || self.picture_due() == Some(Duration::ZERO);
        #[cfg(feature = "inspector")]
        let active = active || self.inspector.as_ref().is_some_and(|i| i.is_animating());
        #[cfg(feature = "remote")]
        let active = active || self.remote_waits();
        active
    }

    /// How long until an animated picture's next frame, for a page that draws only what changes.
    fn picture_due(&self) -> Option<Duration> {
        let at = self.doc.next_frame_at().filter(|_| self.options.event_driven)?;
        Some(Duration::try_from_secs_f64(at - self.now()).unwrap_or_default())
    }

    /// How long until the page's files, and what's on another device, are looked at again.
    fn poll_every(&self) -> Duration {
        #[cfg(feature = "remote")]
        if self.app.remote.as_ref().is_some_and(crate::remote::Device::is_sending) {
            return Duration::from_millis(10);
        }
        #[cfg(feature = "cast")]
        if self.app.cast.is_some() {
            return Duration::from_millis(30);
        }
        POLL
    }

    fn needs_poll(&self) -> bool {
        let poll = !self.watched.is_empty() || !self.files.dropped.is_empty();
        #[cfg(feature = "script")]
        let poll = poll || self.scripts.watching();
        #[cfg(feature = "remote")]
        let poll = poll || self.app.remote.is_some();
        #[cfg(feature = "cast")]
        let poll = poll || self.app.cast.is_some();
        poll
    }

    fn new(path: PathBuf, options: Options, mut doc: Document) -> Page {
        let clipboard = options
            .clipboard
            .clone()
            .unwrap_or_else(|| SharedClipboard::new(WindowClipboard::default()));
        doc.set_clipboard(Some(Box::new(clipboard.clone())));
        Page {
            watched: watch_list(&path, &doc),
            path,
            doc,
            size: (1, 1),
            scale: 1.0,
            scroll: 0.0,
            page_height: 0.0,
            printed: 0,
            cursor: None,
            last_cursor: (0.0, 0.0),
            files: FileDrag::default(),
            modifiers: ModifiersState::empty(),
            window: None,
            asked_ime: None,
            tapped_field: false,
            by_finger: cfg!(target_os = "linux") && hands::phone_shell(),
            resting: None,
            typed_in: None,
            scroll_next: None,
            shown_cursor: "default".to_owned(),
            title_bar: Default::default(),
            composing: false,
            touch_scroll: None,
            clipboard,
            started: Instant::now(),
            redraw: true,
            exit: false,
            safe_area: None,
            #[cfg(target_os = "android")]
            bars: None,
            reloaded: false,
            make: None,
            #[cfg(feature = "access")]
            access: access::PageAccess::default(),
            #[cfg(feature = "access")]
            access_update: None,
            #[cfg(target_os = "ios")]
            hover: hover::Told::default(),
            #[cfg(feature = "script")]
            scripts: Default::default(),
            app: app::AppState {
                focused: true,
                perf: overlay::PagePerf::new(&options),
                ..Default::default()
            },
            #[cfg(feature = "inspector")]
            inspector: None,
            #[cfg(feature = "inspector")]
            inspector_input: Default::default(),
            #[cfg(feature = "inspector")]
            inspector_place: if options.inspector_window {
                crate::reflector::PanelPlace::Window
            } else {
                crate::reflector::PanelPlace::Docked
            },
            #[cfg(feature = "inspector")]
            inspector_windows: 0,
            options,
        }
    }

    /// Gives the page the app to make on its thread, and keeps the app's input from then on.
    fn set_make(&mut self, make: Option<MakeApp>) {
        self.app.on = make.is_some();
        self.make = make;
    }

    /// The window's height in CSS pixels.
    fn height(&self) -> f32 {
        self.size.1 as f32 / self.scale
    }

    /// What the page is laid out for.
    fn viewport(&self) -> Viewport {
        Viewport {
            width: self.size.0 as f32 / self.scale,
            height: self.height(),
            auto_height: true,
        }
    }

    /// Brings the frame up to date for the window's size and the clock, and says what changed.
    fn update(&mut self, app: &mut Option<FrameFn>) -> Damage {
        profiling::scope!("ruin page");
        self.tell_file_drag(false);
        // Changes made through the document (hover, active) are found by its update on each scheduled frame;
        // with nothing changed it returns at once.
        let now = self.now();
        self.doc.set_time(now);
        #[cfg(feature = "access")]
        self.access.act(&mut self.doc);
        if self.make.is_some() || app.is_some() {
            self.doc.set_viewport(self.viewport());
            // A touch control may have let go with no input, as when the app hid it.
            self.app.touch_controls(&self.doc);
            let mut frame = AppFrame {
                time: now,
                pointer: self.cursor.map(|c| self.on_page(c)),
                state: &mut self.app,
                window: self.window.as_ref(),
                size: self.size,
                scale: self.scale,
            };
            if let Some(make) = self.make.take() {
                *app = Some(make(&mut self.doc, &mut frame));
            }
            if let Some(app) = app {
                app(&mut self.doc, &mut frame);
            }
            self.app.input.clear();
            self.app.reloaded = false;
            if std::mem::take(&mut self.app.close) {
                self.exit = true;
            }
        }
        #[cfg(feature = "script")]
        self.run_scripts(now);
        // A fling or a gamepad's stick scrolling the page, past what's on it.
        let (dx, dy) = self.doc.take_unscrolled();
        if dy != 0.0 {
            self.scroll += dy;
            self.redraw = true;
        }
        if let Some(to) = self.scroll_next.take() {
            self.scroll = to;
        }
        #[cfg(target_os = "android")]
        self.color_bar_icons();
        self.follow_safe_area();
        // Kept in the page's bounds first, as fixed boxes go by it.
        let wanted = self.scroll;
        self.clamp_scroll();
        self.doc.set_page_scroll(0.0, self.shown_scroll());
        self.doc.set_media_resolution(
            self.options
                .media_resolution
                .unwrap_or_else(|| MediaResolution::dppx(self.scale).expect("positive window scale")),
        );
        let damage = self.doc.update(self.viewport());
        let frame = self.doc.current().expect("a frame after an update");
        // Fewer than there were, when what they're of is gone.
        for d in &frame.diagnostics[self.printed.min(frame.diagnostics.len())..] {
            eprint!("{}", self.doc.render_diagnostics(std::slice::from_ref(d)));
        }
        self.printed = frame.diagnostics.len();
        self.page_height = frame.layout.size.1;
        // A page that got shorter, or longer than it was when it was asked to scroll, or whose content above the view
        // is another size than it was.
        let wanted = wanted + self.doc.take_page_shift();
        self.scroll = wanted;
        self.clamp_scroll();
        if self.doc.page_scroll().1 != self.shown_scroll() {
            self.redraw = true;
        }
        // Where the page ends, so does its fling: the next touch is a tap. The page never scrolls sideways.
        let rest = if dy == 0.0 { 0.0 } else { wanted - self.scroll };
        self.doc.page_stopped((dx, rest));
        if self.types_on_glass() {
            self.keep_typing_in_sight();
        }
        self.sync_window();
        #[cfg(feature = "access")]
        {
            self.access_update = self.access.update(&self.doc, self.scale, self.scroll);
        }
        #[cfg(target_os = "ios")]
        self.tell_controls(&damage);
        damage
    }

    /// A screen reader started listening, asked for an action, or stopped.
    #[cfg(feature = "access")]
    fn access_event(&mut self, event: access::AccessEvent) {
        self.access.hear(event);
        self.redraw = true;
    }

    /// Tells the page the screen's density, unless the options say another, printing it when it changes.
    fn set_density(&mut self, found: ScreenDensity) {
        let density = self.options.screen_density.unwrap_or(found);
        if density != self.doc.screen_density() {
            if self.options.log_events {
                eprintln!(
                    "screen: {:.0} CSS pixels an inch ({})",
                    density.css_px_per_inch,
                    density.source.name()
                );
            }
            self.doc.set_screen_density(density);
        }
    }

    fn input(&mut self, input: Input) {
        // winit says which modifiers are held everywhere else.
        if cfg!(target_os = "android")
            && let Some(held) = input.modifiers(self.modifiers)
        {
            self.input(Input::Modifiers(held));
        }
        // Even an event the document ignores may be handled by the application's next callback.
        self.redraw = true;
        // Input can arrive after an idle window has stopped drawing. Timed interactions use
        // the event's current clock, not the last rendered frame's time.
        self.doc.set_time(self.now());
        match input {
            Input::CloseRequested => {
                // The app hears it either way; it's asked first if the options say so.
                self.app.push(AppInput::CloseRequested);
                self.exit |= !(self.options.confirm_close && self.app.on);
                return;
            }
            Input::Motion(dx, dy) => {
                self.app.push(AppInput::MouseMotion { dx, dy });
                return;
            }
            Input::Pad { user, event } => {
                self.pad(user, event);
                self.sync_window();
                return;
            }
            Input::Focused => {
                self.app.focused = true;
                self.app.push(AppInput::Focused(true));
                return;
            }
            _ => {}
        }
        #[cfg(feature = "inspector")]
        if self.inspector_input(&input) {
            self.redraw = true;
            self.sync_window();
            return;
        }
        if self.perf_input(&input) {
            return;
        }
        match input {
            Input::Resized { size, scale, density } => {
                if (size, scale) != (self.size, self.scale) {
                    self.app.push(AppInput::Resized {
                        width: size.0,
                        height: size.1,
                        scale,
                    });
                }
                self.size = size;
                self.scale = scale;
                self.redraw = true;
                self.set_density(density);
            }
            Input::Density(density) => self.set_density(density),
            Input::Scheme(scheme) => self.hear_settings(UserSettings {
                color_scheme: Some(scheme),
                ..Default::default()
            }),
            Input::SafeArea(covered) => self.safe_area = Some(covered),
            Input::TextScale(scale) => self.hear_settings(UserSettings {
                text_scale: Some(scale),
                ..Default::default()
            }),
            Input::Settings(now) => self.hear_settings(now),
            Input::Screen { round, dimmed } => self.follow_screen(round, dimmed),
            Input::Modifiers(m) => self.modifiers = m,
            Input::Unfocus => _ = self.doc.focus(User::FIRST, None, crate::document::FocusFrom::Script),
            Input::Key {
                key,
                code,
                text,
                down,
                repeat,
            } => self.key(&key, &code, text.as_deref(), down, repeat),
            Input::Wheel(delta) => self.wheel(delta),
            Input::Dial(dy) => self.dial(dy),
            Input::Cursor(at) => {
                if self.rests(at) {
                    return;
                }
                self.cursor = at;
                match at.map(|at| self.on_page(at)) {
                    Some((x, y)) => {
                        let taken = self.app.press_taken().unwrap_or_else(|| self.ui_at(x, y).1);
                        self.app.push(AppInput::PointerMove { x, y, taken });
                    }
                    None => self.app.push(AppInput::PointerLeft),
                }
                if let Some(at) = at {
                    self.last_cursor = at;
                    self.title_bar_moved(at);
                    // The first move after a drop says where it was.
                    self.tell_file_drag(true);
                    if self.files.told {
                        let (x, y) = self.on_page(at);
                        let r = self.doc.input(User::FIRST, PageInput::DragOver { x, y });
                        self.respond(r);
                    }
                }
                self.hover();
            }
            Input::HoveredFile(path) => {
                if self.files.told || !self.files.dropped.is_empty() {
                    // A new drag.
                    self.tell_file_drag(true);
                    self.files.hovered.clear();
                    self.files.told = false;
                }
                self.files.hovered.push(path);
            }
            Input::DroppedFile(path) => {
                if self.files.dropped.is_empty() {
                    self.files.dropped_at = Some(Instant::now());
                }
                self.files.dropped.push(path);
            }
            Input::FileDragLeft => {
                self.files.hovered.clear();
                if std::mem::take(&mut self.files.told) {
                    let r = self.doc.input(User::FIRST, PageInput::DragLeave);
                    self.respond(r);
                }
            }
            Input::Button { button, down } => {
                self.cursor = self.cursor.or(self.resting.take());
                if self.title_bar_button(button, down) {
                    return;
                }
                let Some(pointer) = self.mouse() else { return };
                self.by_finger = false;
                let (target, ui) = self.ui_at(pointer.x, pointer.y);
                self.app.button(button, down, (pointer.x, pointer.y), target, ui);
                let r = if down {
                    self.doc.input(User::FIRST, PageInput::PointerDown { pointer, button })
                } else {
                    self.doc.input(User::FIRST, PageInput::PointerUp { pointer, button })
                };
                self.respond(r);
            }
            Input::Touch { id, phase, at, force } => self.touch(id, phase, at, force),
            Input::Gesture { pan, scale, rotation } => {
                let Some(p) = self.mouse() else { return };
                let s = self.scale;
                let g = Gesture::at(p.x, p.y)
                    .with_pan(pan.0 / s, pan.1 / s)
                    .with_scale(scale)
                    .with_rotation(rotation);
                let r = self.doc.input(User::FIRST, PageInput::Gesture(g));
                self.respond(r);
            }
            Input::Preedit(text, cursor) => {
                let r = self.doc.input(User::FIRST, PageInput::Compose { text: &text, cursor });
                self.composing = !text.is_empty() && r.taken;
                self.respond(r);
            }
            Input::Commit(text) => {
                self.composing = false;
                let r = self.doc.input(User::FIRST, PageInput::Text(&text));
                self.respond(r);
            }
            Input::Blur => {
                self.blur_pads();
                self.app.blur();
                self.title_bar.blur();
                self.composing = false;
                let r = self.doc.input(User::FIRST, PageInput::Blur);
                self.respond(r);
            }
            Input::Redraw => self.redraw = true,
            Input::CloseRequested | Input::Motion(..) | Input::Focused | Input::Pad { .. } => {}
        }
        self.back_to_keys();
        self.sync_window();
    }

    /// The element at a point on the page, and whether it's the page's own (taking the pointer from the app):
    /// not the page's `html` or `body`, nor the app's own view ([`Document::is_app_view`]).
    fn ui_at(&self, x: f32, y: f32) -> (Option<NodeId>, bool) {
        if !self.app.on {
            return (None, false);
        }
        let hit = self.doc.hit_test(x, y);
        let ui = hit.is_some_and(|n| {
            let root = self.doc.tree().element(n).is_some_and(|e| {
                let tag = self.doc.atoms().name(e.tag);
                tag == "html" || tag == "body"
            });
            !root && !self.doc.is_app_view(n)
        });
        (hit, ui)
    }

    /// Seconds since the page's clock started: when each event happened, for double clicks and flings.
    fn now(&self) -> f64 {
        self.started.elapsed().as_secs_f64()
    }

    /// Whether what's typed comes from a keyboard on the screen: always on a phone, and on a Linux one, which is a
    /// desktop as far as the window knows, once a finger has pressed the page.
    fn types_on_glass(&self) -> bool {
        PHONE || (cfg!(target_os = "linux") && self.by_finger)
    }

    /// What the page wants of the input method, while a field is being typed into.
    fn wanted_ime(&self) -> Option<AskedIme> {
        let (doc, scroll) = (&self.doc, self.scroll);
        #[cfg(feature = "inspector")]
        let (doc, scroll) = self
            .inspector
            .as_ref()
            .and_then(|i| i.keyboard_document(&self.inspector_input))
            .map_or((doc, scroll), |doc| (doc, 0.0));
        let typing = doc.text_input(User::FIRST);
        // There the input method is a keyboard on the screen, which the field asks not to have.
        let on_glass = self.types_on_glass();
        typing
            .filter(|t| !on_glass || t.hints.mode != InputMode::None)
            .map(|t| {
                let s = self.scale;
                let c = t.caret;
                let area = (
                    (c.x * s).round() as i32,
                    ((c.y - scroll) * s).round() as i32,
                    (c.w * s).ceil().max(1.0) as u32,
                    (c.h * s).ceil().max(1.0) as u32,
                );
                let purpose = crate::winit::ime_purpose(t.hints);
                AskedIme {
                    purpose,
                    // Passwords are typed on the keyboard the input method shows, too, but not composed with a real one.
                    on: on_glass || purpose != ImePurpose::Password,
                    area,
                }
            })
    }

    /// Tells the window what the page wants of it: the system's input method on (and where its caret is, for
    /// the candidates) while a field is being typed into, and the pointer's cursor.
    fn sync_window(&mut self) {
        #[cfg(feature = "inspector")]
        self.sync_inspector_window();
        let (on_glass, typing) = (self.types_on_glass(), self.wanted_ime());
        let cursor = if self.app.cursor_hidden {
            "none"
        } else {
            self.doc.cursor(User::FIRST)
        };
        #[cfg(feature = "inspector")]
        let cursor = self
            .inspector
            .as_ref()
            .and_then(|i| i.cursor(&self.inspector_input))
            .unwrap_or(cursor);
        let Some(window) = &self.window else {
            // On a screen with no window system the page's own thread draws the pointer, in this shape.
            if cursor != self.shown_cursor {
                self.shown_cursor.clear();
                self.shown_cursor.push_str(cursor);
            }
            return;
        };
        let tapped = std::mem::take(&mut self.tapped_field);
        if on_glass && tapped && typing.is_some() && self.asked_ime.is_some_and(|t| t.on) {
            // The user may have put the keyboard away since it was asked for. On Linux only a change is heard.
            if cfg!(target_os = "linux") {
                window.set_ime_allowed(false);
            }
            window.set_ime_allowed(true);
        }
        if typing != self.asked_ime {
            let (was, now) = (self.asked_ime, typing);
            if was.map(|t| (t.purpose, t.on)) != now.map(|t| (t.purpose, t.on)) {
                window.set_ime_allowed(now.is_some_and(|t| t.on));
                #[cfg(target_os = "android")]
                android::typing(now.is_some());
                if let Some(t) = now {
                    window.set_ime_purpose(t.purpose);
                }
            }
            if let Some(AskedIme { on: true, area, .. }) = typing {
                let (x, y, w, h) = area;
                window.set_ime_cursor_area(PhysicalPosition::new(x, y), PhysicalSize::new(w, h));
            }
            self.asked_ime = typing;
        }
        if cursor != self.shown_cursor {
            if cursor == "none" {
                window.set_cursor_visible(false);
            } else {
                window.set_cursor_visible(true);
                window.set_cursor(cursor.parse::<CursorIcon>().unwrap_or_default());
            }
            self.shown_cursor.clear();
            self.shown_cursor.push_str(cursor);
        }
    }
}

/// The window with everything on its thread.
struct App {
    page: Box<Page>,
    /// The app building the page from Rust, if there is one, once it's made.
    app: Option<FrameFn>,
    gfx: Option<Gfx>,
    /// The system took the window's surface back and hasn't given another.
    suspended: bool,
    heard: system::Heard,
    /// The mouse's first button is down.
    pressed: bool,
    /// The display list on the GPU, in device pixels, and the scale it was made at.
    list: ScaledList,
    next_poll: Instant,
    error: Option<String>,
    perf_frame: overlay::OverlayFrame,
    #[cfg(feature = "inspector")]
    inspector_frame: inspector::InspectorFrame,
    /// The inspector's own window, while it's open, and what makes surfaces for it.
    #[cfg(feature = "inspector")]
    own_window: Option<inspector::window::Opened>,
    #[cfg(feature = "inspector")]
    surfaces: Option<inspector::window::SurfaceMaker>,
    /// Screen readers: the window's AccessKit adapter, and how its handlers reach the event loop.
    #[cfg(feature = "access")]
    access: Option<access::Adapter>,
    proxy: winit::event_loop::EventLoopProxy<HostEvent>,
}

impl App {
    /// Brings the frame up to date and prepares its changed drawing data for the selected renderer.
    fn prepare(&mut self) -> Result<(), String> {
        let Some(g) = &mut self.gfx else { return Ok(()) };
        let page = &mut self.page;
        if std::mem::take(&mut page.reloaded) {
            self.list.forget();
            g.forget_glyphs();
        }
        let damage = page.update(&mut self.app);
        #[cfg(feature = "access")]
        if let (Some(update), Some(access)) = (page.access_update.take(), &mut self.access) {
            access.update(update);
        }
        let frame = page.doc.current().expect("a frame after an update");
        let change = self.list.update(&frame.display_list, &damage, page.scale);
        g.prepare(change, page.doc.engine_mut(), &mut page.app.textures)?;
        // Drawn on this thread, the frame's record has the renderer's side.
        if let Some(note) = g.render_note() {
            page.doc.note_render(note);
        }
        #[cfg(feature = "remote")]
        page.record_remote(damage != Damage::None);
        #[cfg(feature = "cast")]
        page.record_cast();
        page.record_perf(&mut self.perf_frame);
        g.prepare_perf(&self.perf_frame)?;
        #[cfg(feature = "inspector")]
        {
            page.record_inspector(&damage, &mut self.inspector_frame);
            g.prepare_inspector(&mut self.inspector_frame)?;
        }
        page.doc.give_back_damage(damage);
        Ok(())
    }

    /// Draws once, continuing only while the selected mode needs more frames.
    fn draw(&mut self) -> Result<(), String> {
        // iOS stops an app that draws while it's hidden.
        if self.suspended && !system::TAKES_SURFACE {
            return Ok(());
        }
        self.page.redraw = false;
        self.prepare()?;
        let Some(g) = &mut self.gfx else { return Ok(()) };
        let view = self.page.view();
        let (list, _) = self.list.get().expect("prepared list");
        #[cfg_attr(not(feature = "window"), expect(unused_mut))]
        let mut retry = !g.present(list, self.page.doc.engine_mut(), view)?;
        #[cfg(feature = "window")]
        {
            // A GPU that was lost is opened again at once, or the CPU draws: each on a surface of its own.
            while let Some(wanted) = g.wanted() {
                g.give(wanted.make(&g.window), Some(list), self.page.doc.engine_mut())?;
                retry = true;
            }
            if let Some(now) = g.changed() {
                #[cfg(feature = "inspector")]
                {
                    self.surfaces = Some(now.surfaces.into());
                }
                self.page.gpu_changed(now.gpu, now.reopen);
            }
        }
        if retry || self.page.needs_frame() {
            g.window.request_redraw();
        }
        Ok(())
    }

    /// Acts on what the page asked for.
    fn settle(&mut self, event_loop: &ActiveEventLoop) {
        #[cfg(feature = "inspector")]
        {
            let wish = self.page.inspector_window_wish();
            let name = self.page.window_name();
            let page = self.gfx.as_ref().map(|g| &*g.window);
            let told = inspector::window::settle(
                &mut self.own_window,
                wish,
                event_loop,
                self.surfaces.as_ref(),
                page,
                &name,
            );
            if let Some(event) = told {
                self.page.inspector_event(event);
            }
        }
        let mut deadline = self.page.needs_poll().then_some(self.next_poll);
        if let Some(repaint) = &self.page.options.repaint {
            self.page.redraw |= repaint.take_due(Instant::now());
            deadline = deadline.into_iter().chain(repaint.deadline()).min();
        }
        if !self.page.doc.moves()
            && let Some(due) = self.page.picture_due()
        {
            // Its next frame is drawn when it's time for it.
            self.page.redraw |= due.is_zero();
            let at = (!due.is_zero()).then(|| Instant::now() + due);
            deadline = deadline.into_iter().chain(at).min();
        }
        event_loop.set_control_flow(deadline.map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
        if self.page.exit {
            system::exit(event_loop, self.error.as_deref());
        }
        if std::mem::take(&mut self.page.redraw)
            && let Some(g) = &self.gfx
        {
            g.window.request_redraw();
        }
    }
}

impl ApplicationHandler<HostEvent> for App {
    fn new_events(&mut self, event_loop: &ActiveEventLoop, cause: StartCause) {
        #[cfg(target_os = "android")]
        if self.gfx.is_some() {
            let heard = dial::input();
            if !heard.is_empty() {
                heard.into_iter().for_each(|input| self.page.input(input));
                self.settle(event_loop);
            }
        }
        if matches!(cause, StartCause::ResumeTimeReached { .. } | StartCause::Init) {
            if Instant::now() >= self.next_poll {
                self.page.poll_files();
                self.page.tell_file_drag(false);
                self.next_poll = Instant::now() + self.page.poll_every();
            }
            self.settle(event_loop);
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: HostEvent) {
        match event {
            HostEvent::Closed => system::exit(event_loop, None),
            HostEvent::Failed(error) => {
                self.error = Some(error);
                system::exit(event_loop, self.error.as_deref());
            }
            HostEvent::Repaint => {
                if let Some(repaint) = &self.page.options.repaint {
                    repaint.acknowledge();
                }
                self.settle(event_loop);
            }
            HostEvent::Input(input) => {
                self.page.input(input);
                self.settle(event_loop);
            }
            HostEvent::TitleBar(asked) => {
                if let Some(g) = &self.gfx {
                    title_bar::act(&g.window, asked, self.pressed);
                }
            }
            // It's read when the events are done, in `about_to_wait`.
            HostEvent::News => {}
            #[cfg(target_os = "ios")]
            HostEvent::Controls(controls) => self.heard.controls(&controls),
            #[cfg(target_os = "ios")]
            HostEvent::Tick => uikit::tick(),
            // One thread asks itself in settle.
            #[cfg(feature = "inspector")]
            HostEvent::InspectorWindow(_) => {}
            // And in draw.
            #[cfg(feature = "window")]
            HostEvent::Surface(_) | HostEvent::Drawing(_) => {}
            #[cfg(feature = "access")]
            HostEvent::Access(event) => {
                self.page.access_event(event);
                self.settle(event_loop);
            }
            // One thread hands its updates over in prepare.
            #[cfg(feature = "access")]
            HostEvent::AccessUpdate(_) => {}
        }
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(g) = &mut self.gfx {
            if std::mem::take(&mut self.suspended) {
                if !system::TAKES_SURFACE {
                    self.page.redraw = true;
                    self.settle(event_loop);
                    return;
                }
                let surface = g.surfaces().make(&g.window);
                match g.give(surface, None, self.page.doc.engine_mut()) {
                    Ok(()) => self.page.redraw = true,
                    Err(e) => {
                        self.error = Some(e);
                        system::exit(event_loop, self.error.as_deref());
                    }
                }
                self.settle(event_loop);
            }
            return;
        }
        match Gfx::open(event_loop, &self.page.path, &self.page.options) {
            Ok(g) => {
                #[cfg(feature = "access")]
                {
                    self.access = access::Adapter::open(event_loop, &g.window, &self.proxy);
                }
                self.page.window = Some(g.window.clone());
                self.page.title_bar.send_to(&self.proxy);
                #[cfg(target_os = "ios")]
                self.page.hover.send_to(&self.proxy);
                #[cfg(feature = "window")]
                {
                    self.page.app.gpu = g.gpu_context();
                }
                self.page.input(g.opened());
                if let Some(scheme) = g.scheme() {
                    self.page.input(scheme);
                }
                #[cfg(feature = "inspector")]
                {
                    self.surfaces = Some(g.surface_maker());
                }
                self.gfx = Some(g);
                self.settle(event_loop);
            }
            Err(e) => {
                self.error = Some(e);
                system::exit(event_loop, self.error.as_deref());
            }
        }
    }

    fn suspended(&mut self, _: &ActiveEventLoop) {
        if let Some(g) = &mut self.gfx {
            if system::TAKES_SURFACE {
                g.suspend();
            }
            self.suspended = true;
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let Some(g) = &self.gfx else { return };
        let mut told = false;
        for input in self.heard.news(&g.window) {
            #[cfg(all(target_os = "ios", feature = "window"))]
            if matches!(input, Input::Scheme(_)) {
                uikit::look_changed();
            }
            self.page.input(input);
            told = true;
        }
        if told {
            self.settle(event_loop);
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        #[cfg(feature = "inspector")]
        if let Some(told) = inspector::window::event(&self.own_window, id, &event) {
            if let Some(told) = told {
                self.page.inspector_event(told);
            }
            self.settle(event_loop);
            return;
        }
        let _ = id;
        #[cfg(target_os = "android")]
        knob::heard(&event);
        let Some(g) = &self.gfx else { return };
        #[cfg(feature = "access")]
        if let Some(access) = &mut self.access {
            access.event(&g.window, &event);
        }
        if let Some(down) = title_bar::primary(&event) {
            self.pressed = down;
        }
        match Input::of(&event, &g.window) {
            Some(Input::Redraw) => {
                if let Err(error) = self.draw() {
                    self.error = Some(error);
                    system::exit(event_loop, self.error.as_deref());
                }
                // Windows tells of a size the app gave the window while it's giving it, in the middle of this frame.
                // winit keeps that until the event after a redraw, which may be the user's next click.
                if cfg!(windows) && self.app.is_some() {
                    _ = self.proxy.send_event(HostEvent::News);
                }
            }
            Some(input) => self.page.input(input),
            None => {}
        }
        self.settle(event_loop);
    }

    fn device_event(&mut self, event_loop: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        if let (true, Some(input)) = (self.page.app.on, Input::of_device(&event)) {
            self.page.input(input);
            self.settle(event_loop);
        }
    }
}

#[cfg(feature = "access")]
mod access;
#[cfg(target_os = "android")]
mod android;
mod app;
mod canvas;
#[cfg(feature = "cast")]
mod cast;
mod clipboard;
mod density;
#[cfg(target_os = "android")]
mod dial;
mod files;
mod fps;
#[cfg(feature = "derive")]
mod game;
mod gfx;
#[cfg(feature = "window")]
mod gpu;
mod hands;
#[cfg(any(target_os = "ios", test))]
mod hover;
mod icon;
mod input;
#[cfg(feature = "inspector")]
mod inspector;
#[cfg(feature = "linux-console-kms")]
mod kms;
#[cfg(target_os = "android")]
mod knob;
mod overlay;
mod pads;
mod pipeline;
#[cfg(feature = "window")]
mod recover;
#[cfg(feature = "remote")]
mod remote;
mod repaint;
#[cfg(feature = "script")]
mod scripts;
mod scroll;
mod setup;
mod software;
#[cfg(feature = "window")]
mod start;
mod system;
mod title_bar;
#[cfg(target_os = "ios")]
mod uikit;

#[cfg(test)]
mod tests;
