//! A window for a Ruin page, drawn on the GPU or CPU and reloaded live.
//!
//! Feature `gpu` (on by default) enables wgpu; Ruin's CPU renderer, presenting through softbuffer, is always in.
//! [`Options::renderer`] selects either one explicitly or tries the GPU and falls back to the CPU when
//! initialization fails or the only adapter is a CPU standing in for a GPU. Without `gpu`, automatic selection
//! goes straight to the CPU with no GPU dependency.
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
//! With feature `inspector`, Ctrl+Shift+W opens the widget reflector over the page; Escape closes it first.
//! Omit the feature to compile out the overlay, shortcut and its dependency. The inspected document and the
//! inspector have separate trees, styles, focus and renderers, in either threading mode.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

/// What a clipboard given in [`Options::clipboard`] implements.
pub use crate::document::Clipboard;
use crate::document::{
    Button, ColorScheme, Damage, Document, DragData, DragItem, EdgeInsets, EnvVariables, Gesture, Input as PageInput,
    InputMode, KeyEvent, KeyOutcome, KeyboardLayout, KeyboardMode, MediaInput, MediaPreferences, MediaResolution,
    Modifiers, NodeId, Platform, Pointer, PointerKind, Response, ScaledList, ScreenDensity, Severity, User, Viewport,
};
use crate::fx::effect::Effects;
use crate::render::{ATLAS_BUDGET, IMAGE_ATLAS_BUDGET};
#[cfg(feature = "window")]
pub use app::GpuContext;
pub use app::{AppFrame, AppInput, CursorGrab, TouchPhase as AppTouchPhase};
#[cfg(feature = "window")]
pub use canvas::{CanvasDraw, CanvasFrame};
pub use canvas::{Canvases, SharedCanvases};
pub use clipboard::SharedClipboard;
pub use repaint::RepaintHandle;
#[cfg(feature = "script")]
pub use scripts::ScriptSetup;
/// The windowing library the host is built on, for what [`AppFrame::window`] offers.
pub use winit;
use winit::application::ApplicationHandler;
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event::{DeviceEvent, DeviceId, MouseScrollDelta, StartCause, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::keyboard::ModifiersState;
use winit::window::{CursorIcon, ImePurpose, Window, WindowId};

use clipboard::WindowClipboard;
use gfx::Gfx;
pub use gfx::Renderer;
use input::{FileDrag, Input};
use pipeline::{HostEvent, Piped};

/// Whether this is a phone, which has no other keyboard than its input method's.
const PHONE: bool = cfg!(any(target_os = "android", target_os = "ios"));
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
    /// Type into text fields on Ruin's on-screen keyboard (see [`KeyboardMode::OnScreen`]).
    pub on_screen_keyboard: bool,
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
    /// The layouts pages can name in CSS (`display: layout(<name>)`), given to the page each time it's read (see
    /// [`Document::set_layouts`]). None by default.
    pub layouts: crate::layout::custom::Layouts,
    /// Fonts for characters no font a page chose nor the built-in has, given to the page each time it's read
    /// (see [`Document::add_fallback_font`]). None by default.
    pub fallback_fonts: Vec<crate::document::FallbackFont>,
    /// The GPU atlas budget for glyph and path masks, [`ATLAS_BUDGET`] (16 MiB) by default.
    /// Past it, the least recently used pages are let go of. Does not configure CPU raster caches.
    pub atlas_budget: u64,
    /// The GPU image atlas budget, [`IMAGE_ATLAS_BUDGET`] (64 MiB) by default. GPU only.
    pub image_atlas_budget: u64,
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
    /// Explicit initial media preferences. None preserves the document's values, except that a page with the
    /// native style ([`crate::document::NATIVE_STYLE`]) follows the system's light or dark setting, where the
    /// system tells its windows (Windows, macOS and Android). Nothing else is read from the system.
    /// Apps can change them through `Document::set_media_preferences` on the page thread.
    pub media_preferences: Option<MediaPreferences>,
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
    /// The window's title. `None` (the default) is the page's file name and Ruin's for [`run`], and the name
    /// [`run_app`] is given.
    pub title: Option<String>,
    /// The window's icon, where the system shows one (Windows and X11).
    pub icon: Option<Icon>,
    /// Open filling the screen, without a border.
    pub fullscreen: bool,
    /// The system's border and title bar (the default); without them the page can draw its own (see
    /// [`AppFrame::drag_window`]).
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
}

/// A window's icon: `width` by `height` pixels, RGBA, 8 bits each, row by row from the top.
#[derive(Clone, PartialEq, Eq)]
pub struct Icon {
    pub rgba: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

impl std::fmt::Debug for Icon {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Icon({}x{})", self.width, self.height)
    }
}

/// What builds an app's UI each frame, from Rust: called with the page and the frame before each update, it
/// handles what input did since the last frame (the document's events, and [`AppFrame::input`] for what the page
/// didn't take) and builds or changes the UI.
pub type FrameFn = Box<dyn FnMut(&mut Document, &mut AppFrame<'_>)>;

/// Makes the app on the page's thread, given the page to mount on and the first frame (with the GPU, to make
/// textures): see [`run_app`]. It's sent to that thread, so it's `Send`; the app it makes stays there and needn't
/// be.
pub type MakeApp = Box<dyn FnOnce(&mut Document, &mut AppFrame<'_>) -> FrameFn + Send>;

impl Default for Options {
    fn default() -> Options {
        Options {
            renderer: Renderer::Auto,
            size: (1000.0, 750.0),
            system_fonts: false,
            on_screen_keyboard: false,
            keyboard_layout: KeyboardLayout::Qwerty,
            threads: true,
            event_driven: false,
            repaint: None,
            clipboard: None,
            effects: Effects::new(),
            layouts: crate::layout::custom::Layouts::new(),
            fallback_fonts: Vec::new(),
            atlas_budget: ATLAS_BUDGET,
            image_atlas_budget: IMAGE_ATLAS_BUDGET,
            vsync: true,
            show_fps: false,
            perf_overlay: false,
            perf_overlay_key: None,
            gpu_passes: false,
            screen_density: None,
            media_preferences: None,
            platform: None,
            media_input: None,
            media_resolution: None,
            #[cfg(target_os = "android")]
            android_app: None,
            canvases: None,
            inspector_window: true,
            #[cfg(feature = "script")]
            scripts: None,
            title: None,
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
        }
    }
}

/// Sets a newly read document up as the options say.
fn configure(doc: &mut Document, options: &Options) {
    if let Some(preferences) = options.media_preferences {
        doc.set_media_preferences(preferences);
    }
    if options.platform.is_some() {
        doc.set_platform(options.platform);
    }
    if let Some(input) = options.media_input {
        doc.set_media_input(input);
    }
    doc.set_system_fonts(options.system_fonts);
    for font in &options.fallback_fonts {
        doc.add_fallback_font(font);
    }
    doc.set_effects(options.effects.clone());
    doc.set_layouts(options.layouts.clone());
    if options.on_screen_keyboard {
        doc.set_keyboard_mode(User::FIRST, KeyboardMode::OnScreen);
    }
    doc.set_keyboard_layout(User::FIRST, options.keyboard_layout);
}

/// Opens `page` in a window and runs until it's closed.
pub fn run(page: &Path, options: Options) -> Result<(), String> {
    let mut doc = Document::open(page).map_err(|e| format!("can't read {}: {e}", page.display()))?;
    configure(&mut doc, &options);
    report(&doc, page, "opened");
    run_page(Page::new(page.to_path_buf(), options, doc))
}

/// Opens a window titled `name` on `doc` (an empty `Document::new()`, or one an app's markup made) and runs the
/// app `make` mounts on it until the window's closed, as an app would run: the page and the app on a thread of
/// their own, drawn on another (unless [`Options::threads`] is off). Each frame the app builds before the page's
/// update; nothing is reloaded from files.
pub fn run_app(name: &str, doc: Document, mut options: Options, make: MakeApp) -> Result<(), String> {
    let mut doc = doc;
    configure(&mut doc, &options);
    options.title.get_or_insert_with(|| name.to_owned());
    let mut page = Page::new(PathBuf::from(name), options, doc);
    page.watched.clear();
    page.set_make(Some(make));
    run_page(page)
}

fn run_page(page: Page) -> Result<(), String> {
    let threads = page.options.threads;
    let event_loop = system::event_loop(&page.options)?;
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
            #[cfg(feature = "access")]
            proxy: event_loop.create_proxy(),
            #[cfg(feature = "access")]
            access: None,
            page,
            app: None,
            gfx: None,
            suspended: false,
            heard: system::Heard::from(&event_loop.create_proxy()),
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

/// Prints a document's diagnostics, and returns how many are errors.
fn report(doc: &Document, page: &Path, what: &str) -> usize {
    let diagnostics = doc.diagnostics();
    let errors = diagnostics.iter().filter(|d| d.severity == Severity::Error).count();
    eprint!("{}", doc.render_diagnostics(&diagnostics));
    let warnings = diagnostics.len() - errors;
    eprintln!(
        "{what} {}: {errors} error{}, {warnings} warning{}",
        page.display(),
        if errors == 1 { "" } else { "s" },
        if warnings == 1 { "" } else { "s" },
    );
    errors
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

fn watch_list(page: &Path, doc: &Document) -> Vec<(PathBuf, Option<SystemTime>)> {
    std::iter::once(page.to_path_buf())
        .chain(doc.linked_files().iter().cloned())
        .map(|p| {
            let t = modified(&p);
            (p, t)
        })
        .collect()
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
    /// What the window was last asked of its input method: its purpose (off for a password) and where the caret
    /// is, while a field's being typed into.
    asked_ime: Option<(ImePurpose, (i32, i32, u32, u32))>,
    /// A finger tapped a text field since the window last heard what the page wants of it.
    tapped_field: bool,
    /// The field last kept in sight, and the height it had room in then: see [`Page::keep_typing_in_sight`].
    typed_in: Option<(NodeId, i32)>,
    /// Where the next frame scrolls the page.
    scroll_next: Option<f32>,
    /// The cursor the window shows.
    shown_cursor: String,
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
    /// The system's light or dark setting, not yet told to the page: it waits for a page with the native style.
    scheme: Option<ColorScheme>,
    /// How far in the system's bars and cutouts reach, in device pixels, not yet told to the page.
    safe_area: Option<EdgeInsets>,
    /// The scheme the icons on the system's bars were last colored for.
    #[cfg(target_os = "android")]
    bars: Option<ColorScheme>,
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
}

impl Page {
    /// Both host threading models use the same decision, including the optional inspector's clock.
    fn needs_frame(&self) -> bool {
        let active = !self.options.event_driven || self.redraw || self.doc.is_animating();
        #[cfg(feature = "inspector")]
        let active = active || self.inspector.as_ref().is_some_and(|i| i.is_animating());
        active
    }

    fn needs_poll(&self) -> bool {
        let poll = !self.watched.is_empty() || !self.files.dropped.is_empty();
        #[cfg(feature = "script")]
        let poll = poll || self.scripts.watching();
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
            typed_in: None,
            scroll_next: None,
            shown_cursor: "default".to_owned(),
            composing: false,
            touch_scroll: None,
            clipboard,
            started: Instant::now(),
            redraw: true,
            exit: false,
            scheme: None,
            safe_area: None,
            #[cfg(target_os = "android")]
            bars: None,
            reloaded: false,
            make: None,
            #[cfg(feature = "access")]
            access: access::PageAccess::default(),
            #[cfg(feature = "access")]
            access_update: None,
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

    /// Reads the page again if any of its files changed.
    fn poll_files(&mut self) {
        profiling::scope!("ruin check files");
        #[cfg(feature = "script")]
        self.poll_scripts();
        if self.watched.is_empty() {
            return;
        }
        let changed = self.watched.iter().any(|(p, t)| modified(p) != *t);
        if !changed {
            return;
        }
        match Document::open(&self.path) {
            Ok(mut doc) => {
                configure(&mut doc, &self.options);
                let errors = report(&doc, &self.path, "reloaded");
                // Watch what the new version links to, so fixing an error is noticed too.
                self.watched = watch_list(&self.path, &doc);
                if errors == 0 {
                    // Scrolled places, focus, and what's been typed, checked and picked carry over.
                    doc.keep_state_from(&self.doc);
                    doc.set_clipboard(Some(Box::new(self.clipboard.clone())));
                    doc.set_screen_density(self.doc.screen_density());
                    #[cfg(feature = "script")]
                    self.reopen_scripts(&mut doc);
                    self.doc = doc;
                    #[cfg(feature = "inspector")]
                    if let Some(inspector) = &mut self.inspector {
                        inspector.reset_selection(&mut self.doc);
                    }
                    self.printed = 0;
                    self.started = Instant::now();
                    self.reloaded = true;
                    self.redraw = true;
                } else {
                    eprintln!("still showing the last version without errors");
                }
            }
            Err(e) => {
                // Editors often replace a file by deleting and renaming; the next poll sees the new one.
                eprintln!("can't read {}: {e}", self.path.display());
                for (p, t) in &mut self.watched {
                    *t = modified(p);
                }
            }
        }
    }

    /// Tells the page of the files the system drags over the window, or dropped on it, as they're known: the
    /// system tells them one by one, so they're told together, before the next frame. A drop waits for the
    /// first move of the pointer after it (where it is), or a tenth of a second, unless it's `now`.
    fn tell_file_drag(&mut self, now: bool) {
        let files =
            |paths: &[PathBuf]| DragData::new(paths.iter().map(|p| DragItem::file(p.to_string_lossy())).collect());
        let (x, y) = self.on_page(self.cursor.unwrap_or(self.last_cursor));
        if !self.files.told && !self.files.hovered.is_empty() {
            let data = files(&self.files.hovered);
            let r = self.doc.input(User::FIRST, PageInput::DragEnter { data: &data, x, y });
            self.files.told = true;
            self.respond(r);
        }
        let waited = self
            .files
            .dropped_at
            .is_some_and(|t| t.elapsed() >= Duration::from_millis(100));
        if !self.files.dropped.is_empty() && (now || waited) {
            let data = files(&self.files.dropped);
            let r = self.doc.input(
                User::FIRST,
                PageInput::Drop {
                    data: Some(&data),
                    x,
                    y,
                },
            );
            if let KeyOutcome::Dropped(n) = r.outcome
                && self.options.log_events
            {
                println!("dropped {} file(s) on {}", data.items.len(), self.doc.selector(n));
            }
            self.respond(r);
            self.files = FileDrag::default();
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
        self.follow_scheme();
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
        let damage = self.doc.update(Viewport {
            width: self.size.0 as f32 / self.scale,
            height: self.height(),
            auto_height: true,
        });
        let frame = self.doc.current().expect("a frame after an update");
        // Fewer than there were, when what they're of is gone.
        for d in &frame.diagnostics[self.printed.min(frame.diagnostics.len())..] {
            eprint!("{}", self.doc.render_diagnostics(std::slice::from_ref(d)));
        }
        self.printed = frame.diagnostics.len();
        self.page_height = frame.layout.size.1;
        // A page that got shorter, or longer than it was when it was asked to scroll.
        self.scroll = wanted;
        self.clamp_scroll();
        if self.doc.page_scroll().1 != self.shown_scroll() {
            self.redraw = true;
        }
        // Where the page ends, so does its fling: the next touch is a tap. The page never scrolls sideways.
        let rest = if dy == 0.0 { 0.0 } else { wanted - self.scroll };
        self.doc.page_stopped((dx, rest));
        if PHONE {
            self.keep_typing_in_sight();
        }
        self.sync_window();
        #[cfg(feature = "access")]
        {
            self.access_update = self.access.update(&self.doc, &damage, self.scale, self.scroll);
        }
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
            Input::Scheme(scheme) => self.scheme = Some(scheme),
            Input::SafeArea(covered) => self.safe_area = Some(covered),
            Input::TextScale(text_scale) => {
                let variables = self.doc.env_variables();
                self.doc.set_env_variables(EnvVariables {
                    text_scale,
                    ..variables
                });
            }
            Input::Modifiers(m) => self.modifiers = m,
            Input::Key {
                key,
                code,
                text,
                down,
                repeat,
            } => self.key(&key, &code, text.as_deref(), down, repeat),
            Input::Wheel(delta) => self.wheel(delta),
            Input::Cursor(at) => {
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
                let Some(pointer) = self.mouse() else { return };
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
                self.app.blur();
                self.composing = false;
                let r = self.doc.input(User::FIRST, PageInput::Blur);
                self.respond(r);
            }
            Input::Redraw => self.redraw = true,
            Input::CloseRequested | Input::Motion(..) | Input::Focused => {}
        }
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

    /// A point on the window, in window pixels, on the page in CSS pixels, scrolled.
    fn on_page(&self, (x, y): (f32, f32)) -> (f32, f32) {
        (x / self.scale, y / self.scale + self.scroll)
    }

    /// The mouse on the page, now, if it's over the window.
    fn mouse(&self) -> Option<Pointer> {
        let (x, y) = self.on_page(self.cursor?);
        Some(Pointer::mouse(x, y).at_time(self.now()))
    }

    /// Tells the page where the mouse is on it; it moves `:hover` (and `:active`, with a button down, or a text
    /// selection being dragged) to what's under it.
    fn hover(&mut self) {
        let r = match self.mouse() {
            Some(p) => self.doc.input(User::FIRST, PageInput::PointerMove(p)),
            None => self
                .doc
                .input(User::FIRST, PageInput::PointerLeave(Pointer::mouse(0.0, 0.0))),
        };
        self.respond(r);
    }

    /// A finger: it presses and taps, drags to scroll (the page too, with what no scroll container under it
    /// takes) and flings, and two of them pinch.
    fn touch(&mut self, id: u64, phase: TouchPhase, at: (f32, f32), force: Option<f32>) {
        // While fingers are down they're on the page as it was scrolled when the first came down: the page
        // scrolling under a finger mustn't read as the finger moving.
        let scroll = *self.touch_scroll.get_or_insert(self.scroll);
        let (x, y) = (at.0 / self.scale, at.1 / self.scale + scroll);
        let mut pointer = Pointer::touch(id, x, y).at_time(self.now());
        if let Some(f) = force {
            pointer = pointer.with_pressure(f);
        }
        let button = Button::Primary;
        let app_phase = match phase {
            TouchPhase::Started => app::TouchPhase::Started,
            TouchPhase::Moved => app::TouchPhase::Moved,
            TouchPhase::Ended => app::TouchPhase::Ended,
            TouchPhase::Cancelled => app::TouchPhase::Cancelled,
        };
        let ui = self.ui_at(x, y).1;
        self.app.touch(id, app_phase, (x, y), ui);
        if phase == TouchPhase::Ended {
            self.tapped_field = self.doc.text_input_under_tap(User::FIRST).is_some();
        }
        let r = match phase {
            TouchPhase::Started => self.doc.input(User::FIRST, PageInput::PointerDown { pointer, button }),
            TouchPhase::Moved => self.doc.input(User::FIRST, PageInput::PointerMove(pointer)),
            TouchPhase::Ended => self.doc.input(User::FIRST, PageInput::PointerUp { pointer, button }),
            TouchPhase::Cancelled => self.doc.input(User::FIRST, PageInput::PointerCancel(pointer)),
        };
        if self
            .doc
            .pointers(User::FIRST)
            .all(|(p, _)| p.kind != PointerKind::Touch)
        {
            self.touch_scroll = None;
        }
        self.respond(r);
    }

    /// A key going down or up: the page takes what moves the focus, acts on it or edits a field, and then what
    /// it types goes in; the window scrolls the page with what's left, and Escape closes it if the options say
    /// so. The app hears whether any of that happened.
    fn key(&mut self, key: &str, code: &str, text: Option<&str>, down: bool, repeat: bool) {
        let scroll = self.scroll;
        let taken = self.key_on_page(key, code, text, down, repeat);
        let taken = taken || self.scroll != scroll || self.exit;
        self.app.key(key, code, down, repeat, taken);
    }

    /// [`Page::key`] on the page, saying whether the page took it.
    fn key_on_page(&mut self, key: &str, code: &str, text: Option<&str>, down: bool, repeat: bool) -> bool {
        let m = self.modifiers;
        let mods = Modifiers::new(m.shift_key(), m.control_key(), m.alt_key(), m.super_key());
        let event = if down {
            KeyEvent::down(key, code)
        } else {
            KeyEvent::up(key, code)
        };
        let r = self
            .doc
            .input(User::FIRST, PageInput::Key(event.with_mods(mods).repeated(repeat)));
        // Text comes after its key, unless the key was a shortcut or is part of an input method's composition
        // (which commits its own).
        let typed = text.filter(|t| {
            down && !mods.shortcut() && !self.composing && key != "Process" && !t.chars().any(char::is_control)
        });
        let mut taken = r.taken || r.outcome != KeyOutcome::Ignored;
        if let Some(text) = typed {
            let typed = self.doc.input(User::FIRST, PageInput::Text(text));
            taken |= typed.taken || typed.outcome != KeyOutcome::Ignored;
            self.respond(typed);
        }
        if down && !r.taken && typed.is_none() {
            let h = self.height();
            let page = (self.page_height - h).max(0.0);
            let shift = mods.shift;
            self.scroll = match key {
                "Escape" if self.options.escape_closes => {
                    self.exit = true;
                    return true;
                }
                "ArrowUp" => self.scroll - LINE,
                "ArrowDown" => self.scroll + LINE,
                "PageUp" => self.scroll - PAGE * h,
                "PageDown" => self.scroll + PAGE * h,
                " " if shift => self.scroll - PAGE * h,
                " " => self.scroll + PAGE * h,
                "Home" => 0.0,
                "End" => page,
                _ => self.scroll,
            };
            self.scrolled();
        }
        self.respond(r);
        taken
    }

    /// Takes in what an input did: prints what's the window's to act on, scrolls to
    /// what was focused and scrolls the page by what nothing on it took.
    fn respond(&mut self, r: Response) {
        let doc = &self.doc;
        let log = self.options.log_events;
        match r.outcome {
            KeyOutcome::Activated(n) if log => println!("activated {}", doc.selector(n)),
            KeyOutcome::Edited(n) if log => println!("edited {}: {:?}", doc.selector(n), doc.value(n).unwrap_or("")),
            KeyOutcome::Submitted(n) if log => {
                println!("submitted {}: {:?}", doc.selector(n), doc.value(n).unwrap_or(""))
            }
            KeyOutcome::Focused(n) => {
                // The page scrolls as little as shows it.
                let h = self.height();
                if let Some(r) = self.doc.element_rect(n) {
                    if r.y < self.scroll {
                        self.scroll = r.y;
                    } else if r.bottom() > self.scroll + h {
                        self.scroll = (r.bottom() - h).min(r.y);
                    }
                }
                self.scrolled();
            }
            _ => {}
        }
        if r.unscrolled.1 != 0.0 {
            self.scroll += r.unscrolled.1;
            self.scrolled();
        }
        if r.taken || r.outcome != KeyOutcome::Ignored {
            self.redraw = true;
        }
    }

    fn wheel(&mut self, delta: MouseScrollDelta) {
        let scale = self.scale;
        // The system's deltas are positive up; the page's, down.
        let (dx, dy) = match delta {
            MouseScrollDelta::LineDelta(x, y) => (-x * LINE, -y * LINE),
            MouseScrollDelta::PixelDelta(p) => (-p.x as f32 / scale, -p.y as f32 / scale),
        };
        // The innermost scroll container under the pointer that can move takes the wheel, or else the page does.
        let r = self.doc.input(User::FIRST, PageInput::Wheel { dx, dy });
        let (scroll, unscrolled) = (self.scroll, r.unscrolled);
        self.respond(r);
        if self.app.on {
            let over = self.mouse().is_some_and(|p| self.ui_at(p.x, p.y).1);
            let taken = over || unscrolled != (dx, dy) || self.scroll != scroll;
            self.app.push(AppInput::Wheel { dx, dy, taken });
        }
    }

    /// Tells the window what the page wants of it: the system's input method on (and where its caret is, for
    /// the candidates) while a field is being typed into, and the pointer's cursor.
    fn sync_window(&mut self) {
        #[cfg(feature = "inspector")]
        self.sync_inspector_window();
        let (doc, scroll) = (&self.doc, self.scroll);
        #[cfg(feature = "inspector")]
        let (doc, scroll) = self
            .inspector
            .as_ref()
            .and_then(|i| i.keyboard_document(&self.inspector_input))
            .map_or((doc, scroll), |doc| (doc, 0.0));
        let typing = doc.text_input(User::FIRST);
        // On a phone the input method is a keyboard on the screen, which the field asks not to have.
        let typing = typing.filter(|t| !PHONE || t.hints.mode != InputMode::None).map(|t| {
            let s = self.scale;
            let c = t.caret;
            let area = (
                (c.x * s).round() as i32,
                ((c.y - scroll) * s).round() as i32,
                (c.w * s).ceil().max(1.0) as u32,
                (c.h * s).ceil().max(1.0) as u32,
            );
            (ime_purpose(t.hints), area)
        });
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
        let Some(window) = &self.window else { return };
        let tapped = std::mem::take(&mut self.tapped_field);
        if PHONE && tapped && typing.is_some() && self.asked_ime.is_some() {
            // The user may have put the keyboard away since it was asked for.
            window.set_ime_allowed(true);
        }
        if typing != self.asked_ime {
            let (was, now) = (self.asked_ime.map(|t| t.0), typing.map(|t| t.0));
            if was != now {
                // A phone types passwords on the keyboard the input method shows, too.
                window.set_ime_allowed(now.is_some_and(|p| PHONE || p != ImePurpose::Password));
                #[cfg(target_os = "android")]
                android::typing(now.is_some());
                if let Some(p) = now {
                    window.set_ime_purpose(p);
                }
            }
            if let Some((p, (x, y, w, h))) = typing
                && p != ImePurpose::Password
            {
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
    page: Page,
    /// The app building the page from Rust, if there is one, once it's made.
    app: Option<FrameFn>,
    gfx: Option<Gfx>,
    /// The system took the window's surface back and hasn't given another.
    suspended: bool,
    heard: system::Heard,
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
    #[cfg(feature = "access")]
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
        self.page.redraw = false;
        self.prepare()?;
        let Some(g) = &mut self.gfx else { return Ok(()) };
        let view = self.page.view();
        let (list, _) = self.list.get().expect("prepared list");
        let retry = !g.present(list, self.page.doc.engine_mut(), view)?;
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
        event_loop.set_control_flow(deadline.map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
        if self.page.exit {
            event_loop.exit();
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
        if matches!(cause, StartCause::ResumeTimeReached { .. } | StartCause::Init) {
            if Instant::now() >= self.next_poll {
                self.page.poll_files();
                self.page.tell_file_drag(false);
                self.next_poll = Instant::now() + POLL;
            }
            self.settle(event_loop);
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: HostEvent) {
        match event {
            HostEvent::Closed => event_loop.exit(),
            HostEvent::Failed(error) => {
                self.error = Some(error);
                event_loop.exit();
            }
            HostEvent::Repaint => {
                if let Some(repaint) = &self.page.options.repaint {
                    repaint.acknowledge();
                }
                self.settle(event_loop);
            }
            // It's read when the events are done, in `about_to_wait`.
            #[cfg(target_os = "android")]
            HostEvent::News => {}
            // One thread asks itself in settle.
            #[cfg(feature = "inspector")]
            HostEvent::InspectorWindow(_) => {}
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
                match g.surfaces().make(&g.window).and_then(|surface| g.resume(surface)) {
                    Ok(()) => self.page.redraw = true,
                    Err(e) => {
                        self.error = Some(e);
                        event_loop.exit();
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
                event_loop.exit();
            }
        }
    }

    fn suspended(&mut self, _: &ActiveEventLoop) {
        if let Some(g) = &mut self.gfx {
            g.suspend();
            self.suspended = true;
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let Some(g) = &self.gfx else { return };
        let mut told = false;
        for input in self.heard.news(&g.window) {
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
        let Some(g) = &self.gfx else { return };
        #[cfg(feature = "access")]
        if let Some(access) = &mut self.access {
            access.event(&g.window, &event);
        }
        match Input::of(&event, &g.window) {
            Some(Input::Redraw) => {
                if let Err(error) = self.draw() {
                    self.error = Some(error);
                    event_loop.exit();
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

/// What winit is told a field being typed into is for: a password, a field whose words aren't corrected (a
/// code, an address, a number: winit's nearest is a terminal's), or ordinary text. winit takes no more of
/// [`ruin::document::TextInputHints`] than this: the mode's keys, the Enter key's label and capitalizing are
/// the system keyboard's own on a desktop, and `inputmode=none` leaves the input method on there, as a
/// physical keyboard still types and composes.
fn ime_purpose(hints: crate::document::TextInputHints) -> ImePurpose {
    if hints.secret {
        ImePurpose::Password
    } else if !hints.autocorrect {
        ImePurpose::Terminal
    } else {
        ImePurpose::Normal
    }
}

#[cfg(feature = "access")]
mod access;
#[cfg(target_os = "android")]
mod android;
mod app;
mod canvas;
mod clipboard;
mod density;
mod fps;
mod gfx;
#[cfg(feature = "window")]
mod gpu;
mod input;
#[cfg(feature = "inspector")]
mod inspector;
mod overlay;
mod pipeline;
mod repaint;
#[cfg(feature = "script")]
mod scripts;
mod scroll;
mod software;
#[cfg(feature = "window")]
mod start;
mod system;

#[cfg(test)]
mod tests;
