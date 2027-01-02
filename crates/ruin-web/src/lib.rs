//! The playground's renderer for the web, built with wasm-bindgen for `wasm32-unknown-unknown`. It keeps one
//! page between frames and brings it up to date with what changed, as a game or an app keeps its UI: a frame of
//! a playing animation moves the clock, and only what that repaints is uploaded and drawn. Ruin's GPU renderer
//! draws it into the page's canvas with WebGPU where the browser has it; elsewhere it's drawn on the CPU, or with
//! WebGL 2 by a build with the feature `webgl`, which the page loads instead where a graphics card is behind that.
//!
//! The page takes the browser's input as a game or an app would hand it its own: pointer events (mouse, touch,
//! pen, with pressure and tilt), the wheel and trackpad pinches, keys as the browser names them, text and
//! input-method compositions from a hidden text box over the field being typed into, the clipboard's events,
//! and gamepads. Each answers with what it did ([`Page::input`]).
//!
//! The page tells it all of that, and edits to the page from gameplay beside it, in messages ([`protocol`]),
//! which a [`Session`] takes: in a worker that owns the canvas, or in the page itself, the same way.
//!
//! The browser side is in `web` (wasm32 only). What's here builds anywhere, and is what the tests run: the page
//! kept between frames ([`Page`]), the messages and what takes them ([`protocol`], [`Session`]), the display
//! list kept on the GPU ([`Screen`]), and the size drawn at ([`Canvas`]).

use ruin::Change;
use ruin::gpu::{Renderer, wgpu};
use ruin::reflector::PageUpdate;
use ruin::{
    AnimationEvent, AnimationEventKind, Damage, Document, DragData, DragItem, Input, KeyOutcome, KeyboardMode,
    ListChange, Modifiers, Pointer, PointerKind, Response, ScaledList, ScreenDensity, User, Viewport,
};

#[cfg_attr(feature = "samples", path = "../../ruin/src/bin/ruin/samples.rs")]
#[cfg_attr(not(feature = "samples"), path = "no_samples.rs")]
#[allow(dead_code)]
mod samples;

#[cfg(all(target_arch = "wasm32", not(feature = "webgl")))]
mod ahead;
#[cfg(all(target_arch = "wasm32", feature = "webgl"))]
mod ahead_gl;
mod files;
#[cfg_attr(not(any(feature = "inspector", debug_assertions)), path = "no_inspector.rs")]
pub mod inspector;
pub mod protocol;
mod session;
pub mod start;
#[cfg(target_arch = "wasm32")]
mod web;

pub use session::{Pane, Session, edit_json, reply_json};

/// The largest image side the CPU draws, in device pixels.
pub const CPU_MAX_SIDE: u32 = 8192;

/// A page kept between frames.
pub struct Page {
    pub doc: Document,
    /// What it was drawn on the CPU as last, at what scale and time: drawn again where it changed.
    cpu: ruin::paint::cpu::Renderer,
    cpu_list: ScaledList,
    /// What the last update scrolled past what's on the page (a fling, a gamepad's stick): the pane scrolls by
    /// it.
    pub unscrolled: (f32, f32),
    /// How much further down the pane is to scroll after the last update, for what's in view to stay there: what's
    /// above it turned out another size (see [`ruin::Document::take_page_shift`]).
    pub shift: f32,
    /// Where the page's keyframe animations got to in the last update.
    pub animations: Vec<AnimationEvent>,
    /// The Rust that builds the page's UI, for a sample that has it: run each frame, before the update.
    app: Option<Box<dyn samples::App>>,
    /// What draws the page's canvases, if its app draws any (a game's world under its HUD), and the last CPU
    /// drawing of a page with them: drawn whole each frame, as they may change any frame.
    canvases: Option<std::sync::Arc<dyn samples::Canvases>>,
    /// The users whose keyboard the page's app chose (each player of a split-screen game on their own on-screen
    /// keyboard, say): the playground's keyboard setting leaves them as the app has them.
    own_keyboards: [bool; 8],
    hosted: ruin::Image,
    /// The diagnostics last sent with a drawing, which later drawings leave out while they're the same.
    sent_diagnostics: Option<String>,
    /// Markup inserted by edits, parsed once each as a template to copy.
    templates: Vec<(String, ruin::Template)>,
    /// The files the page asked for.
    files: files::PageFiles,
}

impl Page {
    /// Parses `html`, and mounts the app that builds its UI if the sample has one. The style sheets, animations,
    /// images and fonts it names come later, as they're fetched (see [`Session::files_to_fetch`]).
    pub fn new(name: &str, html: &str) -> Page {
        let mut doc = samples::document(name, html);
        doc.set_effects(samples::effects());
        doc.set_layouts(samples::layouts());
        doc.set_event_log(true);
        // One browser tries every player of a sample: pressing into a player's UI plays as them. An app may choose
        // otherwise.
        doc.set_player_input(ruin::PlayerInput::Follow);
        let mut app = samples::app(name, &mut doc);
        let canvases = app.as_mut().and_then(|app| app.canvases(&mut doc));
        let own_keyboards = std::array::from_fn(|i| {
            User::new(i as u8 + 1).is_some_and(|user| doc.keyboard_mode(user) != KeyboardMode::Host)
        });
        Page {
            app,
            canvases,
            own_keyboards,
            hosted: ruin::Image::default(),
            sent_diagnostics: None,
            templates: Vec::new(),
            files: files::PageFiles::new(&doc),
            doc,
            cpu: on_white(),
            cpu_list: ScaledList::new(),
            unscrolled: (0.0, 0.0),
            shift: 0.0,
            animations: Vec::new(),
        }
    }

    /// Brings the page up to date at `time` seconds into its animations, laid out `width` CSS pixels wide in a
    /// pane `height` tall (the page as tall as it is), and returns what changed in its display list.
    pub fn update(&mut self, width: f32, height: f32, time: f64) -> Damage {
        self.doc.set_time(time);
        // The app sees what input did since the last frame (the document's events) and builds before the update.
        if let Some(app) = &mut self.app {
            app.frame(&mut self.doc, time);
        }
        let damage = self.doc.update(Viewport {
            width,
            height,
            auto_height: true,
        });
        // An app may have named a file the page didn't: a new picture's.
        if self.app.is_some() && !matches!(damage, Damage::None) {
            self.files.page_changed();
        }
        self.files.tick(time);
        self.unscrolled = self.doc.take_unscrolled();
        self.shift = self.doc.take_page_shift();
        self.animations.clear();
        self.animations.extend_from_slice(self.doc.animation_events());
        damage
    }

    /// Tells the page's app what the host measured its last frame to cost, in milliseconds: the app's frame and
    /// the update, then drawing, and the GPU's time for the newest frame it timed, where it has one (the app's
    /// `timing`). WebAssembly has no clock in `std` for it to read.
    pub fn report_timing(&mut self, update_ms: f64, draw_ms: f64, gpu: Option<GpuTime>) {
        let gpu_ms = match gpu {
            Some(GpuTime::Busy(ms)) => Some(ms),
            _ => None,
        };
        if let Some(app) = &mut self.app {
            app.timing(update_ms, draw_ms, gpu_ms);
        }
    }

    /// [`Page::animations`] as JSON: `[{"kind":"iteration","target":"#spin","name":"spin","elapsed":2}, ...]`,
    /// `kind` as the event's name in a browser without its `animation` (`start`, `iteration`, `end`, `cancel`).
    pub fn animations_json(&self) -> String {
        let events: Vec<String> = self
            .animations
            .iter()
            .map(|e| {
                let kind = match e.kind {
                    AnimationEventKind::Start => "start",
                    AnimationEventKind::Iteration => "iteration",
                    AnimationEventKind::End => "end",
                    AnimationEventKind::Cancel => "cancel",
                    _ => "other",
                };
                format!(
                    "{{\"kind\":\"{kind}\",\"target\":{},\"name\":{},\"elapsed\":{}}}",
                    samples::json_string(&self.doc.selector(e.node)),
                    samples::json_string(&e.name),
                    e.elapsed
                )
            })
            .collect();
        format!("[{}]", events.join(","))
    }

    /// The page's diagnostics and the live frame's, as JSON on one line.
    pub fn diagnostics_json(&self) -> String {
        let mut diagnostics = self.doc.diagnostics();
        if let Some(frame) = self.doc.current() {
            diagnostics.extend(frame.diagnostics.iter().cloned());
        }
        // On one line: the list puts each diagnostic on its own, and strings in it never hold a raw newline.
        self.doc.render_diagnostics_json(&diagnostics).replace('\n', "")
    }

    /// [`Page::diagnostics_json`] if it changed since the last time this was asked, else `None`.
    pub fn diagnostics_json_if_changed(&mut self) -> Option<String> {
        let json = self.diagnostics_json();
        if self.sent_diagnostics.as_ref() == Some(&json) {
            return None;
        }
        self.sent_diagnostics = Some(json.clone());
        Some(json)
    }

    /// Whether the CPU has to draw the page again after an update that changed `damage`, at `scale`: something
    /// changed, the scale did, or the clock moved and the page draws something from it. Transitions and
    /// animations the GPU plays from the clock change nothing in the display list but its time, so a page
    /// whose every animation is one updates with no damage, and still moves.
    pub fn cpu_behind(&self, damage: &Damage, scale: f32) -> bool {
        let Some(frame) = self.doc.current() else {
            return false;
        };
        let list = &frame.display_list;
        let Some((drawn, drawn_scale)) = self.cpu_list.get() else {
            return true;
        };
        // What the app draws in its canvases may change any frame.
        self.canvases.is_some()
            || !matches!(damage, Damage::None)
            || scale != drawn_scale
            || list.time != drawn.time
                && (!list.animated.is_empty() || list.cmds.iter().any(|c| matches!(c, ruin::paint::Cmd::Effect { .. })))
    }

    /// Lets go of what the CPU drew: the GPU draws from here on.
    pub fn end_cpu(&mut self) {
        self.cpu = on_white();
        self.cpu_list.forget();
        self.hosted = ruin::Image::default();
    }

    /// What draws the page's canvases, if its app draws any.
    pub fn canvases(&self) -> Option<&dyn samples::Canvases> {
        self.canvases.as_deref()
    }

    /// Whether an animation or transition is running, so the next frame differs.
    pub fn is_animating(&self) -> bool {
        self.doc.is_animating()
    }

    /// Types into fields on Ruin's on-screen keyboard (`true`) or the browser's own, for every user but those
    /// whose keyboard the page's app chose.
    pub fn set_on_screen_keyboard(&mut self, on: bool) -> Change {
        let mode = if on { KeyboardMode::OnScreen } else { KeyboardMode::Host };
        let mut changed = false;
        for n in 1..=8 {
            if let Some(user) = User::new(n)
                && !self.own_keyboards[usize::from(n) - 1]
            {
                changed |= self.doc.set_keyboard_mode(user, mode).changed();
            }
        }
        Change::when(changed)
    }

    /// Hands `input` to user `user` (1 to 8) and says what it did, as JSON on one line: whether the page took
    /// it, what it did (`outcome`, on `target`, with `value` the field's value after an edit), what scrolled past
    /// what's on the page (`unscrolled`, for the pane to scroll by) and a pinch the page left to the host
    /// (`gesture`); then what the browser shows for the user: the pointer's `cursor`, the `control` a press
    /// would act on where it hovers ([`Document::hovered_control`]) or `null`, and `typing`, the field the
    /// user types into on the browser's keyboard (its box, caret and kind) or `null`.
    pub fn input(&mut self, user: u8, input: Input<'_>) -> String {
        let user = User::new(user).unwrap_or(User::FIRST);
        let r = self.doc.input(user, input);
        response_json(&self.doc, user, &r)
    }
}

/// The density the page's script says the screen has: `css_px_per_inch`, `measured` or `guessed` (anything else
/// is unknown, CSS's inch). A browser says nothing of a screen's size, so a page guesses, from whether its
/// pointer is coarse (a phone's finger, about 150 CSS pixels an inch) or fine (a desktop's, about 96).
pub fn screen_density(css_px_per_inch: f32, source: &str) -> ScreenDensity {
    match source {
        "measured" => ScreenDensity::measured(css_px_per_inch, 1.0).unwrap_or(ScreenDensity::UNKNOWN),
        "guessed" => ScreenDensity::guessed(css_px_per_inch),
        _ => ScreenDensity::UNKNOWN,
    }
}

/// What a browser's drag carries, from its `DataTransfer`'s items: records joined by U+001E, each `kind`
/// (`file` or `string`), `type`, a file's `name` and a string's text joined by U+001F. A file's name (and a
/// string's text) is empty while the drag hovers: the browser tells them at the drop. Of its strings it's a link
/// (`text/uri-list`) if it carries one, else text (`text/plain`), else what another page put in it, of its type.
pub fn drag_data(records: &str) -> DragData {
    let mut files = Vec::new();
    let (mut url, mut text, mut other) = (None, None, None);
    for record in records.split('\u{1e}').filter(|r| !r.is_empty()) {
        let mut f = record.split('\u{1f}');
        let mut next = || f.next().unwrap_or("");
        let (kind, mime, name, value) = (next(), next(), next(), next());
        if kind == "file" {
            files.push(DragItem::named_file(name, mime));
        } else if mime.eq_ignore_ascii_case("text/uri-list") {
            // Its first link: lines starting with # are comments.
            let link = value
                .lines()
                .map(str::trim)
                .find(|l| !l.is_empty() && !l.starts_with('#'));
            url.get_or_insert(DragItem::url(link.unwrap_or("")));
        } else if mime.eq_ignore_ascii_case("text/plain") || mime.eq_ignore_ascii_case("text") {
            text.get_or_insert(DragItem::text(value));
        } else if !mime.starts_with("text/") {
            other.get_or_insert(DragItem::custom(mime, value));
        }
    }
    files.extend(url.or(text).or(other));
    DragData::new(files)
}

/// What a drag carries, as JSON: its items, each with its `kind` (`file`, `text`, `url`, `other`), `type`,
/// `name` and `value`.
pub fn drag_json(data: &DragData) -> String {
    let items: Vec<String> = data
        .items
        .iter()
        .map(|i| {
            format!(
                "{{\"kind\":\"{}\",\"type\":{},\"name\":{},\"value\":{}}}",
                i.kind.name(),
                samples::json_string(&i.mime),
                samples::json_string(&i.name),
                samples::json_string(&i.value)
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

/// The eraser's bit in a `PointerEvent`'s `buttons`.
pub const PEN_ERASER: u16 = 32;

/// A pointer as a browser's `PointerEvent` has it: `pointerType` (`mouse`, `touch`, `pen`), its `buttons`, which
/// have the pen's eraser, and tilt, twist and contact size where it says them.
#[allow(clippy::too_many_arguments)]
pub fn pointer(
    kind: &str,
    buttons: u16,
    id: u64,
    (x, y): (f32, f32),
    pressure: f32,
    tilt: (f32, f32),
    twist: f32,
    size: (f32, f32),
    seconds: f64,
) -> Pointer {
    let kind = match kind {
        "mouse" => PointerKind::Mouse,
        "touch" => PointerKind::Touch,
        "pen" if buttons & PEN_ERASER != 0 => PointerKind::Eraser,
        "pen" => PointerKind::Pen,
        _ => PointerKind::Other,
    };
    Pointer::new(kind, id, x, y)
        .with_pressure(pressure)
        .with_tilt(tilt.0, tilt.1)
        .with_twist(twist)
        .with_size(size.0.max(1.0), size.1.max(1.0))
        .at_time(seconds)
}

/// Modifier keys from bits: 1 Shift, 2 Control, 4 Alt, 8 Meta, 16 AltGraph.
pub fn modifiers(bits: u32) -> Modifiers {
    let on = |b: u32| bits & b != 0;
    Modifiers::NONE
        .with_shift(on(1))
        .with_ctrl(on(2))
        .with_alt(on(4))
        .with_meta(on(8))
        .with_alt_graph(on(16))
}

/// What an input did, and what the browser shows after it, as JSON on one line (see [`Page::input`]).
pub fn response_json(doc: &Document, user: User, r: &Response) -> String {
    response_json_typing(doc, user, r, &typing_json(doc, user))
}

/// [`response_json`] with `typing` (JSON) for where the field being typed into is.
pub(crate) fn response_json_typing(doc: &Document, user: User, r: &Response, typing: &str) -> String {
    let (outcome, target) = match r.outcome {
        KeyOutcome::Ignored => ("ignored", None),
        KeyOutcome::Pressed => ("pressed", None),
        KeyOutcome::Focused(n) => ("focused", Some(n)),
        KeyOutcome::Activated(n) => ("activated", Some(n)),
        KeyOutcome::Edited(n) => ("edited", Some(n)),
        KeyOutcome::Caret(n) => ("caret", Some(n)),
        KeyOutcome::Submitted(n) => ("submitted", Some(n)),
        KeyOutcome::Copied(n) => ("copied", Some(n)),
        KeyOutcome::Cut(n) => ("cut", Some(n)),
        KeyOutcome::Paste(n) => ("paste", Some(n)),
        KeyOutcome::Scrolled(n) => ("scrolled", Some(n)),
        KeyOutcome::Dropped(n) => ("dropped", Some(n)),
        KeyOutcome::Blocked { node, .. } => ("blocked", Some(node)),
        _ => ("other", None),
    };
    let string = |s: Option<String>| s.map_or_else(|| "null".to_string(), |s| samples::json_string(&s));
    let gesture = r.gesture.map_or_else(
        || "null".to_string(),
        |g| format!("{{\"scale\":{},\"rotation\":{}}}", g.scale, g.rotation),
    );
    format!(
        "{{\"taken\":{},\"outcome\":\"{outcome}\",\"target\":{},\"value\":{},\"unscrolled\":[{},{}],\
         \"gesture\":{gesture},\"cursor\":\"{}\",\"control\":{},\"typing\":{typing}}}",
        r.taken,
        string(target.map(|n| doc.selector(n))),
        string(target.and_then(|n| doc.value(n)).map(str::to_string)),
        r.unscrolled.0,
        r.unscrolled.1,
        doc.cursor(doc.acting_as(user)),
        string(doc.hovered_control(doc.acting_as(user)).map(|n| doc.selector(n))),
    )
}

/// Where the field `user` is typing into is, as JSON (`null` for none): its box, its caret (x, y, height), the
/// keyboard it wants (`mode`, `enter`, `capitalize`, `autocorrect`, `secret`, `multiline`: see
/// [`ruin::TextInputHints`]) and its value, for a browser's text box to go over it and a phone to show the
/// right keyboard; and its `node`, as the screen readers' mirror has it.
pub(crate) fn typing_json(doc: &Document, user: User) -> String {
    text_input_json(doc, doc.text_input(doc.acting_as(user)))
}

/// The field a tap `user` has down would have them typing into, as [`typing_json`] says it: the browser's text box is
/// focused as the finger lifts, in that event, as an iPhone shows its keyboard for no other.
pub(crate) fn tap_json(doc: &Document, user: User) -> String {
    text_input_json(doc, doc.text_input_under_tap(doc.acting_as(user)))
}

fn text_input_json(doc: &Document, input: Option<ruin::TextInput>) -> String {
    input.map_or_else(
        || "null".to_string(),
        |t| {
            let (b, c, h) = (t.rect, t.caret, t.hints);
            format!(
                "{{\"x\":{},\"y\":{},\"width\":{},\"height\":{},\"caret\":[{},{},{}],\"mode\":\"{}\",\
                 \"enter\":\"{}\",\"capitalize\":\"{}\",\"autocorrect\":{},\"secret\":{},\"multiline\":{},\
                 \"value\":{},\"node\":\"{}\"}}",
                b.x,
                b.y,
                b.w,
                b.h,
                c.x,
                c.y,
                c.h,
                h.mode.name(),
                h.enter.name(),
                h.capitalize.name(),
                h.autocorrect,
                h.secret,
                h.multiline,
                samples::json_string(doc.value(t.field).unwrap_or("")),
                t.field.to_bits()
            )
        },
    )
}

/// The size a page is drawn at, in device pixels, the scale it's drawn at, and how much of the page that is.
#[derive(Clone, Debug, PartialEq)]
pub struct Canvas {
    pub width: u32,
    pub height: u32,
    pub scale: f32,
    /// How much of the page is above what's drawn, in device pixels: 0 when it's drawn whole.
    pub top: u32,
    /// How far the pane scrolls over the page, in CSS pixels: what's drawn, and the rest of the page.
    pub page_height: f32,
    /// Why it's smaller than asked, if it is.
    pub notes: Vec<String>,
}

impl Canvas {
    /// The canvas for a page `page` CSS pixels in size (as laid out `width` wide) in a pane `pane_height` tall,
    /// at `scale` device pixels per CSS pixel, with no side over `max_side`. A short page still fills the pane, as
    /// a browser window does; a tall one is cut off.
    pub fn new(width: f32, page: (f32, f32), pane_height: f32, scale: f32, max_side: u32) -> Canvas {
        let mut notes = Vec::new();
        let max = max_side as f32;
        let mut s = scale;
        if width * s > max {
            s = max / width;
            notes.push(format!(
                "drawn at {s:.2} device pixels per CSS pixel, not {scale}: the image can be at most {max_side} pixels wide"
            ));
        }
        let mut height = page.1.max(pane_height) * s;
        if height > max {
            notes.push(format!(
                "the page is {:.0} CSS pixels tall: only the top {:.0} are drawn",
                page.1,
                max / s
            ));
            height = max;
        }
        Canvas {
            width: ((width * s).round() as u32).clamp(1, max_side),
            height: (height.round() as u32).clamp(1, max_side),
            scale: s,
            top: 0,
            page_height: height / s,
            notes,
        }
    }

    /// The canvas for the part of the page that shows in the pane, scrolled down by `scroll` CSS pixels, the rest as
    /// for [`Canvas::new`]. A page many screens tall costs what shows of it, and none is cut off. Scrolled past the
    /// page's end, as when it just got shorter, it shows its end.
    pub fn pane(width: f32, page: (f32, f32), pane_height: f32, scroll: f32, scale: f32, max_side: u32) -> Canvas {
        let mut c = Canvas::new(width, (width, pane_height), pane_height, scale, max_side);
        c.page_height = page.1.max(c.page_height);
        let below = ((c.page_height * c.scale).round() - c.height as f32).max(0.0);
        // A whole pixel, so the page is drawn the same wherever it's scrolled to.
        c.top = (scroll * c.scale).round().clamp(0.0, below) as u32;
        c
    }
}

/// How a browser shows a canvas past white: it takes extended sRGB and doesn't say how bright the screen gets, so 4
/// times white is taken for granted. A dimmer one clips there, as the browser does.
pub const BROWSER_HDR: ruin::gpu::Display = ruin::gpu::Display {
    encoding: ruin::gpu::Encoding::ExtendedSrgb,
    headroom: 4.0,
};

/// What the GPU draws: the renderer, and the display list on it (in device pixels) with the scale it was made
/// at, kept between frames as the native window keeps them.
pub struct Screen {
    pub renderer: Renderer,
    list: ScaledList,
}

impl Screen {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Screen {
        Screen::with_renderer(Renderer::new(device, format))
    }

    /// One that keeps colors brighter than white, for [`HdrOutput`](ruin::gpu::HdrOutput) to show.
    pub fn hdr(device: &wgpu::Device) -> Screen {
        let format = ruin::gpu::HdrOutput::PAGE_FORMAT;
        Screen::with_renderer(Renderer::hdr(device, format, ruin::gpu::Blend::Srgb))
    }

    /// Another screen on this one's device and format, reusing its compiled pipelines.
    pub fn sibling(&self) -> Screen {
        Screen::with_renderer(self.renderer.sibling())
    }

    /// Another screen on this one's device and format that leaves what it doesn't draw see-through: for the
    /// inspector, over the page.
    pub fn overlay(&self) -> Screen {
        let mut renderer = self.renderer.sibling();
        renderer.set_backdrop(Some(wgpu::Color::TRANSPARENT));
        Screen {
            renderer,
            list: ScaledList::new(),
        }
    }

    fn with_renderer(mut renderer: Renderer) -> Screen {
        // The playground shows a page as a browser would, on white.
        renderer.set_backdrop(Some(wgpu::Color::WHITE));
        Screen {
            renderer,
            list: ScaledList::new(),
        }
    }

    /// Lets go of what's on the GPU: a new page is coming.
    pub fn forget(&mut self) {
        self.list.forget();
        self.renderer.forget_glyphs();
    }

    /// Uploads what `damage` says changed of `page`'s live frame, drawn at `scale`: nothing when nothing did
    /// (running transitions move with the clock), the changed commands after a paint-only change, the whole list
    /// otherwise.
    pub fn upload(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, page: &mut Page, damage: Damage, scale: f32) {
        self.upload_document(device, queue, &mut page.doc, damage, scale);
    }

    /// [`Screen::upload`] for any document's live frame: the inspector's, say.
    pub fn upload_document(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        doc: &mut Document,
        damage: Damage,
        scale: f32,
    ) {
        let Some(frame) = doc.current() else { return };
        match self.list.update(&frame.display_list, &damage, scale) {
            ListChange::Time(t) => _ = self.renderer.set_time(t),
            ListChange::Patch(list, ranges) => {
                self.renderer.patch(device, queue, list, ranges, doc.engine_mut());
            }
            ListChange::Splice(list, edit) => {
                self.renderer.splice(device, queue, list, edit, doc.engine_mut());
            }
            ListChange::Full(list) => self.renderer.prepare(device, queue, list, doc.engine_mut()),
        }
        // The frame history has the renderer's side: why it built the frame again, naming the element.
        doc.note_render(self.renderer.core().last_update().note());
        doc.give_back_damage(damage);
    }

    /// The render core that drew the last list uploaded, with that list: what the inspector's Cost section
    /// counts. `None` before the first upload.
    pub fn drawn(&self) -> Option<(&ruin::render::RenderCore, &ruin::DisplayList)> {
        self.list.get().map(|(list, _)| (self.renderer.core(), list))
    }
}

/// What a frame took on the GPU, in milliseconds, as the playground measures it with WebGPU: of the newest frame
/// measured, a frame or a few before the one being drawn, as it's read back without waiting for the GPU.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GpuTime {
    /// The GPU's own time, by timestamp queries: from the start of the frame's first render pass to the end of
    /// its last.
    Busy(f64),
    /// Where the browser has no timestamp queries: from submitting the frame to the GPU saying it's done, which
    /// takes in what was queued ahead of it, and the browser's own wait to say so.
    Latency(f64),
}

/// What a drawing is, as JSON on one line, for the playground's status line and problems list: the canvas, how far the
/// pane scrolls over the page (`page_height`, in CSS pixels), the renderer that drew it (`webgpu`, or `wasm` for the CPU), whether the frame changed anything (`changed`), how
/// long the update (`layout_ms`) and the drawing took, the GPU's time (`gpu_ms`, `gpu` `busy` or `latency`: see
/// [`GpuTime`]; both `null` without one), whether it animates, what it scrolled past the page
/// (`unscrolled`), how much further down the pane is to scroll as what's above its view is another size than it was, once
/// it's as tall as this drawing says (`shift`), the animation events since the last drawing (`animations`), and the diagnostics, `null` when
/// they're the ones sent with the drawing before, for the page not to show them again every frame; what the
/// renderer did with the frame's change (`render`, as [`render_json`] writes it); then the inspector's overlay, as
/// [`inspector_json`] writes it.
#[allow(clippy::too_many_arguments)]
pub fn drawn_json(
    canvas: &Canvas,
    renderer: &str,
    update: PageUpdate,
    layout_ms: f64,
    draw_ms: f64,
    gpu: Option<GpuTime>,
    page: &mut Page,
    inspector: &str,
) -> String {
    let diagnostics = page.diagnostics_json_if_changed();
    let notes: Vec<String> = canvas.notes.iter().map(|n| samples::json_string(n)).collect();
    let changed = update == PageUpdate::Changed;
    let gpu = match gpu {
        Some(GpuTime::Busy(ms)) => format!("{ms:.3},\"gpu\":\"busy\""),
        Some(GpuTime::Latency(ms)) => format!("{ms:.3},\"gpu\":\"latency\""),
        None => "null,\"gpu\":null".into(),
    };
    format!(
        "{{\"width\":{},\"height\":{},\"scale\":{},\"page_height\":{},\"renderer\":\"{renderer}\",\"changed\":{changed},\"layout_ms\":{layout_ms:.3},\
         \"draw_ms\":{draw_ms:.3},\"gpu_ms\":{gpu},\"animating\":{},\"animations\":{},\"unscrolled\":[{},{}],\"shift\":{},\"notes\":[{}],\"diagnostics\":{},\"render\":{},\"inspector\":{inspector}}}",
        canvas.width,
        canvas.height,
        canvas.scale,
        canvas.page_height,
        page.is_animating(),
        page.animations_json(),
        page.unscrolled.0,
        page.unscrolled.1,
        page.shift,
        notes.join(","),
        diagnostics.as_deref().unwrap_or("null"),
        render_json(&page.doc, update),
    )
}

/// What the renderer did with the change of the frame `doc` last updated to, as JSON, from its frame history:
/// `{"path":"rebuilt","fallback":"transform-changed","why":"…","element":"div#map"}`, with `fallback`, `why` and
/// `element` `null` when it didn't build the frame again or no one element was why; `null` for a frame that
/// changed nothing, or one the renderer didn't note. What the playground's status line says of rebuilds.
pub fn render_json(doc: &Document, update: PageUpdate) -> String {
    let Some(note) = doc
        .frame_history()
        .last()
        .and_then(|r| r.render)
        .filter(|_| update == PageUpdate::Changed)
    else {
        return "null".into();
    };
    let opt = |s: Option<String>| s.map_or_else(|| "null".to_string(), |s| samples::json_string(&s));
    let why = note
        .fallback
        .and_then(ruin::render::RenderFallback::from_name)
        .map(|f| f.why().to_string());
    let element = note
        .element
        .filter(|&n| doc.tree().element(n).is_some())
        .map(|n| doc.selector(n));
    format!(
        "{{\"path\":{},\"fallback\":{},\"why\":{},\"element\":{}}}",
        samples::json_string(note.path),
        opt(note.fallback.map(str::to_string)),
        opt(why),
        opt(element)
    )
}

/// The overlay canvas in a drawing, as JSON: `null` while neither the inspector nor the perf overlay is shown, else
/// its size in device pixels, whether the inspector is open (`open`) and the perf overlay shown (`perf`), whether
/// the inspector records the page's frames (`recording`) and needs another frame itself (`animating`), whether
/// it changed (`changed`, for the CPU's pixels to be copied), and the code site the panel asked to open
/// since the last drawing (`opened`: `{"file":…,"line":…,"column":…,"site":…}`, or `null`), which the page shows
/// as it can: a browser opens no editor; the captures saved since then (`saved`: `[{"name":…,"data":…}]`, their
/// bytes as base64), which the page downloads; and why it couldn't be drawn, if it couldn't (`error`, else `null`).
pub fn inspector_json(
    overlay: Option<(&Canvas, bool)>,
    error: Option<&str>,
    inspector: &mut inspector::Inspector,
) -> String {
    let opened = inspector.take_opened().map_or_else(
        || "null".to_string(),
        |s| {
            format!(
                "{{\"file\":{},\"line\":{},\"column\":{},\"site\":{}}}",
                samples::json_string(&ruin::reflector::tidy_path(&s.file)),
                s.line,
                s.column,
                samples::json_string(&ruin::reflector::full_site(&s))
            )
        },
    );
    let saved: Vec<String> = inspector
        .take_saves()
        .iter()
        .map(|s| {
            format!(
                "{{\"name\":{},\"data\":\"{}\"}}",
                samples::json_string(&s.name),
                base64(&s.bytes)
            )
        })
        .collect();
    let saved = saved.join(",");
    match overlay {
        Some((c, changed)) => format!(
            "{{\"width\":{},\"height\":{},\"open\":{},\"perf\":{},\"recording\":{},\"animating\":{},\"changed\":{changed},\"opened\":{opened},\"saved\":[{saved}],\"error\":{}}}",
            c.width,
            c.height,
            inspector.is_open(),
            inspector.perf.is_shown(),
            inspector.is_recording(),
            inspector.is_animating(),
            error.map_or_else(|| "null".to_string(), samples::json_string)
        ),
        None => "null".to_string(),
    }
}

/// `bytes` as base64, padded, as a browser's `atob` reads it.
fn base64(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for three in bytes.chunks(3) {
        let at = |i: usize| u32::from(three.get(i).copied().unwrap_or(0));
        let n = at(0) << 16 | at(1) << 8 | at(2);
        for i in 0..4 {
            out.push(if i > three.len() {
                '='
            } else {
                char::from(DIGITS[(n >> (18 - 6 * i) & 63) as usize])
            });
        }
    }
    out
}

/// Draws `page`'s live frame on the CPU on `canvas`: `None` before its first update. `damage` is what its last
/// update changed: what it drew before is drawn again only where that was or is now, unless the page's app draws
/// canvases, when it's drawn whole.
pub fn draw_on_cpu<'a>(page: &'a mut Page, canvas: &Canvas, damage: &Damage) -> Option<&'a ruin::Image> {
    let full = matches!(
        page.cpu_list.update_for_size(
            &page.doc.current()?.display_list,
            damage,
            canvas.scale,
            (canvas.width as f32, canvas.height as f32),
        ),
        ListChange::Full(_)
    );
    let (list, _) = page.cpu_list.get().expect("just updated");
    if let Some(canvases) = &page.canvases {
        let paint = &mut |slot: &_| canvases.paint(slot, list.time, canvas.scale);
        page.hosted = ruin::paint::cpu::render_with(list, page.doc.engine_mut(), paint);
        page.hosted.over(ruin::style::values::Color::WHITE);
        return Some(&page.hosted);
    }
    let changed = match damage {
        _ if full => None,
        Damage::None => Some(&[][..]),
        Damage::Paint(ranges) => Some(&ranges[..]),
        Damage::Splice(_) | Damage::Full => None,
    };
    Some(page.cpu.render(list, page.doc.engine_mut(), changed))
}

#[cfg(all(test, feature = "samples"))]
mod tests;

/// A CPU renderer drawing pages on white, as a browser does.
fn on_white() -> ruin::paint::cpu::Renderer {
    let mut cpu = ruin::paint::cpu::Renderer::new();
    cpu.set_backdrop(ruin::style::values::Color::WHITE);
    cpu
}
