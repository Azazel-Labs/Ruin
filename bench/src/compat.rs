//! The bench against every release: what the Ruin it's built against lacks (build.rs finds each API and turns
//! it on as a cfg), how the harness does the same work with an older API where there is one, and why a scene is
//! unavailable where there isn't. A scene is never made to do less: a version that can't do its work, by a
//! missing API or a page it can't read whole (any diagnostic), gets the scene recorded as unavailable, with why.
//!
//! Each shim here does what the newer API does, with what the version has, and the harness says so where it
//! costs Ruin more: see [`adapted`].

use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind};

use ruin::{Document, NodeId};

use crate::scenes::{Library, Scene};

/// Why Ruin's `library` can't run `scene` in this version, from what the version lacks; `None` when it can.
pub fn missing(scene: Scene, library: Library) -> Option<&'static str> {
    match library {
        Library::DearImGui | Library::Egui => None,
        Library::RuinIm => missing_im(scene),
        Library::Ruin => missing_ruin(scene),
    }
}

fn missing_ruin(scene: Scene) -> Option<&'static str> {
    match scene {
        Scene::Scrolling if !cfg!(ruin_scroll) => Some("no scroll containers (Document::scroll_to)"),
        Scene::LongList if !cfg!(all(ruin_scroll, ruin_virtual_list)) => {
            Some("no virtual lists (VirtualList) or scroll containers")
        }
        Scene::Feed if !cfg!(any(ruin_list_edits, ruin_insert_clone)) => {
            Some("no way to add and remove elements from Rust (VirtualList::insert, Document::insert_clone)")
        }
        Scene::Stress if !cfg!(ruin_stress_page) => Some("no animation stress page (examples/stress.html)"),
        Scene::Stress if !cfg!(any(ruin_events, ruin_drain_events)) => {
            Some("no animation events to read (Document::animation_events)")
        }
        Scene::Hud if !cfg!(ruin_hud) => Some("no game HUD sample (examples/rust/hud_demo.rs)"),
        Scene::Gizmos if !cfg!(ruin_gizmos) => Some("no gizmos in 3D views (ruin::view3d::gizmo)"),
        Scene::Layers if !cfg!(ruin_layers) => Some("no layers kept between frames (RenderCore::passes_changed)"),
        Scene::Effects if !cfg!(ruin_effects) => {
            Some("no registered effects with transitioning inputs (Document::register_effect)")
        }
        Scene::ParseSheet if !cfg!(ruin_parse_sheet) => {
            Some("no style sheet parser to call alone (ruin::style::parse_sheet with today's arguments)")
        }
        Scene::ParseSheet | Scene::ParseFrame | Scene::ParseMany if !cfg!(ruin_load_links_with) => {
            Some("no linked sheets read from the host (Document::load_links_with)")
        }
        Scene::HoverRecorded if !cfg!(ruin_recorder) => Some("no recorder of frames (ruin::render::FrameRecorder)"),
        Scene::Document { skips } | Scene::OpenDocument { skips } if skips && !cfg!(ruin_content_visibility) => {
            Some("nothing left out of layout (content-visibility)")
        }
        Scene::Document { .. } if !cfg!(ruin_scroll) => Some("no scroll containers (Document::scroll_to)"),
        _ => None,
    }
}

fn missing_im(scene: Scene) -> Option<&'static str> {
    if !cfg!(ruin_im) {
        return Some("no immediate mode (ruin::im)");
    }
    match scene {
        Scene::Scrolling | Scene::LongList if !cfg!(ruin_scroll) => Some("no scroll containers (Document::scroll_to)"),
        _ => None,
    }
}

/// The work a scene does another way in this version, where that costs Ruin more than the newer API would: so
/// a number that moves where a shim stops being needed says why.
pub fn adapted(scene: Scene, library: Library) -> Option<&'static str> {
    match (library, scene) {
        (Library::Ruin, Scene::Feed) if !cfg!(ruin_list_edits) => Some(
            "every row is an element, added and taken out with Document::insert_clone and remove \
             (VirtualList::insert and remove came later)",
        ),
        _ => None,
    }
}

/// The completed-frame suite's Ruin work done another way in this version, where it costs Ruin more: `cpu` for
/// Ruin's CPU renderer, `scaled` above 1x.
pub fn rendered_adapted(cpu: bool, scaled: bool) -> Option<&'static str> {
    if cpu && !cfg!(ruin_cpu_renderer) {
        Some("the CPU renderer draws the whole list each frame (it keeps its drawing from 0.32)")
    } else if scaled && !cfg!(ruin_patch_scaled) {
        Some("each changed frame's list is scaled whole (patched at a scale from 0.15.77)")
    } else {
        None
    }
}

/// Declarations that set what is already the property's initial value: a release that ignores one does the
/// same work as one that reads it.
const INITIAL_VALUES: &[&str] = &["transition:none"];

/// Whether a diagnostic is about one of [`INITIAL_VALUES`], whitespace aside, or about what the app sheet leaves
/// out on purpose ([`crate::app_sheet::DELIBERATE`]), which every version reports.
fn harmless(doc: &Document, d: &ruin::Diagnostic) -> bool {
    let text = &doc.sources().get(d.source).text;
    let at = text.get(d.span.start as usize..).unwrap_or_default();
    if crate::app_sheet::DELIBERATE.iter().any(|p| at.starts_with(p)) {
        return true;
    }
    let declaration: String = text
        .get(d.span.start as usize..)
        .unwrap_or_default()
        .split([';', '}', '"'])
        .next()
        .unwrap_or_default()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    INITIAL_VALUES.contains(&declaration.as_str())
}

/// Every diagnostic of a document and its live frame, as one line, if it has any: each says a part of the page
/// was ignored, so the scene would do less than it does in a release that reads it.
pub fn problems(doc: &Document) -> Option<String> {
    let mut all = doc.diagnostics();
    if let Some(frame) = doc.current() {
        all.extend(frame.diagnostics.iter().cloned());
    }
    all.retain(|d| !harmless(doc, d));
    if all.is_empty() {
        return None;
    }
    let first: Vec<String> = all
        .iter()
        .take(3)
        .map(|d| format!("{}: {}", d.code, d.message))
        .collect();
    let more = if all.len() > 3 {
        format!(" (and {} more)", all.len() - 3)
    } else {
        String::new()
    };
    Some(format!("the page isn't read whole: {}{more}", first.join("; ")))
}

/// Whether a scene that panics is recorded as unavailable, and the run goes on: when the harness is laid over
/// another version's sources, whose bugs aren't the harness's to fix. On its own sources a panic fails the run.
pub fn tolerate_panics() -> bool {
    cfg!(ruin_overlaid)
}

/// Runs `f`, and with [`tolerate_panics`], turns a panic into why the scene is unavailable.
pub fn guarded<T>(f: impl FnOnce() -> T) -> Result<T, String> {
    if !tolerate_panics() {
        return Ok(f());
    }
    catch_unwind(AssertUnwindSafe(f)).map_err(|p| format!("panicked: {}", panic_message(&*p)))
}

fn panic_message(p: &(dyn Any + Send)) -> String {
    p.downcast_ref::<&str>()
        .map(|s| (*s).to_owned())
        .or_else(|| p.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "(no message)".to_owned())
}

/// Parses `css` alone, as an author sheet, and returns it with its diagnostics (to be let go of outside the time).
#[cfg(ruin_parse_sheet)]
pub fn parse_sheet(css: &str) -> Box<dyn Any> {
    let mut atoms = ruin::dom::Atoms::default();
    let mut diags = Vec::new();
    let sheet = ruin::style::parse_sheet(
        css,
        ruin::dom::SourceId(1),
        0,
        ruin::style::Origin::Author,
        &mut atoms,
        &mut diags,
    );
    Box::new((sheet, diags, atoms))
}

/// Opens `html`, whose `<link rel="stylesheet">`s all read `css`, as a host that keeps its sheets in memory does.
#[cfg(ruin_load_links_with)]
pub fn open_linked(name: &str, html: &str, css: &str) -> Document {
    let mut doc = Document::from_html(name, html);
    doc.load_links_with(|href| Ok((href.to_owned(), css.to_owned())));
    doc
}

/// Adds the Lottie animation `json` to the document as `src`, the scenes' spinner, or says why it can't be read.
pub fn set_animation(doc: &mut Document, src: &str, json: &str) -> Result<(), String> {
    let set = doc.set_animation(src, json);
    #[cfg(ruin_change)]
    let set = set.result();
    set.map(|_| ()).map_err(|e| format!("the spinner doesn't parse: {e}"))
}

/// Reads the animation events the last update reported, naming each one's element, as the playground's log does:
/// the update's own list (0.85 and on), or before, the same events moved into `events`.
#[cfg(any(ruin_events, ruin_drain_events))]
pub fn read_animation_events(doc: &mut Document, events: &mut Vec<ruin::AnimationEvent>) {
    #[cfg(ruin_events)]
    {
        let _ = &events;
        for e in doc.animation_events() {
            std::hint::black_box(doc.selector(e.node));
        }
    }
    #[cfg(not(ruin_events))]
    {
        events.clear();
        doc.drain_animation_events(events);
        for e in events.iter() {
            std::hint::black_box(doc.selector(e.node));
        }
    }
}

/// Hovers `target` as the first user, as the pointer moving onto it does. Before users (0.22), hover took the
/// element hovered before, which `last` keeps.
pub struct Hover {
    #[cfg_attr(ruin_users, allow(dead_code))]
    last: Option<NodeId>,
}

impl Hover {
    pub fn new() -> Hover {
        Hover { last: None }
    }

    pub fn set(&mut self, doc: &mut Document, target: Option<NodeId>) {
        #[cfg(ruin_users)]
        doc.set_hovered(ruin::User::FIRST, target);
        #[cfg(not(ruin_users))]
        {
            doc.set_hovered(self.last, target);
            self.last = target;
        }
    }
}

/// Where element `node` is in the live frame: its box, as laid out, before `Document::element_rect` (0.22).
pub fn element_rect(doc: &Document, node: NodeId) -> Option<ruin::Rect> {
    #[cfg(ruin_element_rect)]
    return doc.element_rect(node);
    #[cfg(not(ruin_element_rect))]
    return doc.current()?.layout.box_of(node).map(|b| b.rect);
}

/// Gives a frame's paint ranges back to the document to reuse, where it takes them (0.15.77); before, they're
/// dropped.
pub fn give_back(doc: &mut Document, ranges: Vec<std::ops::Range<usize>>) {
    #[cfg(ruin_give_back)]
    doc.give_back(ranges);
    #[cfg(not(ruin_give_back))]
    let _ = (doc, ranges);
}

/// Moves the GPU renderer's clock to the list's, for a frame where nothing else changed; before the GPU ran
/// animations of its own, there's nothing to do.
pub fn gpu_time(renderer: &mut ruin_wgpu::Renderer, list: &ruin::DisplayList) {
    #[cfg(ruin_gpu_time)]
    renderer.set_time(list.time);
    #[cfg(not(ruin_gpu_time))]
    let _ = (renderer, list);
}

/// Has the GPU renderer clear to white first, as the other libraries' frames do. Before backdrops (0.72) the GPU
/// renderer drew the page's canvas opaque, which is the same work.
pub fn gpu_backdrop(renderer: &mut ruin_wgpu::Renderer) {
    #[cfg(ruin_gpu_backdrop)]
    renderer.set_backdrop(Some(ruin_wgpu::wgpu::Color::WHITE));
    #[cfg(not(ruin_gpu_backdrop))]
    let _ = renderer;
}

/// Has the GPU renderer draw as Ruin's own windows do: on white, keeping its frame and drawing it again only where
/// the page changed (copying it into the target each frame), where it can.
pub fn gpu_window(renderer: &mut ruin_wgpu::Renderer) {
    gpu_backdrop(renderer);
    #[cfg(ruin_gpu_retained)]
    renderer.set_retained(true);
}

/// Moves the first user's pointer to (`x`, `y`) in the page, as a host passes the mouse on. Before input
/// (0.37), the host found what's under it and hovered that, which is what input does with a move.
pub fn pointer_move(doc: &mut Document, hover: &mut Hover, x: f32, y: f32) {
    #[cfg(ruin_input)]
    {
        let _ = hover;
        doc.input(ruin::User::FIRST, ruin::Input::PointerMove(ruin::Pointer::mouse(x, y)));
    }
    #[cfg(not(ruin_input))]
    {
        let target = doc.hit_test(x, y);
        hover.set(doc, target);
    }
}

/// A front end's copy of the display list at its device scale, kept up to date with each frame's damage: Ruin's
/// own `ScaledList` (0.74), or what it does, with what the version has. Before lists could be patched at a scale
/// (0.15.77) each changed frame is scaled whole.
#[derive(Default)]
pub struct Scaled {
    #[cfg(ruin_scaled_list)]
    list: ruin::ScaledList,
    #[cfg(not(ruin_scaled_list))]
    list: Option<(ruin::DisplayList, f32)>,
}

impl Scaled {
    /// Brings the list up to date with `frame` at `scale`, given what changed since the last update, and returns it.
    pub fn update(&mut self, frame: &ruin::DisplayList, damage: &ruin::Damage, scale: f32) -> &ruin::DisplayList {
        #[cfg(ruin_scaled_list)]
        {
            self.list.update(frame, damage, scale);
            self.list.get().expect("a list after an update").0
        }
        #[cfg(not(ruin_scaled_list))]
        {
            use ruin::Damage;
            let same = self.list.as_ref().is_some_and(|(_, s)| *s == scale);
            match (same, damage) {
                (true, Damage::None) => {}
                #[cfg(ruin_patch_scaled)]
                (true, Damage::Paint(ranges)) => {
                    self.list.as_mut().expect("a list").0.patch_scaled(frame, ranges, scale);
                }
                #[cfg(ruin_splice)]
                (true, Damage::Splice(edit)) => {
                    self.list.as_mut().expect("a list").0.splice_scaled(frame, edit, scale);
                }
                _ => self.list = Some((frame.scaled(scale), scale)),
            }
            &self.list.as_ref().expect("a list after an update").0
        }
    }
}

/// Ruin's CPU renderer, drawing over white: the retained renderer, which redraws only what changed (0.32), or
/// before it, the whole list each frame.
pub struct Cpu {
    #[cfg(ruin_cpu_renderer)]
    renderer: ruin_paint::cpu::Renderer,
    #[cfg(not(ruin_cpu_renderer))]
    image: ruin_paint::cpu::Image,
}

impl Cpu {
    pub fn new() -> Cpu {
        #[cfg(ruin_cpu_renderer)]
        {
            #[allow(unused_mut)]
            let mut renderer = ruin_paint::cpu::Renderer::new();
            #[cfg(ruin_cpu_backdrop)]
            renderer.set_backdrop(ruin::style::values::Color::WHITE);
            Cpu { renderer }
        }
        #[cfg(not(ruin_cpu_renderer))]
        Cpu {
            image: ruin_paint::cpu::Image {
                width: 0,
                height: 0,
                pixels: Vec::new(),
            },
        }
    }

    /// Draws `list`; `changed` is what changed in place since the last (`None` when it's new).
    pub fn render(
        &mut self,
        list: &ruin::DisplayList,
        engine: &mut ruin::TextEngine,
        changed: Option<&[std::ops::Range<usize>]>,
    ) -> &ruin_paint::cpu::Image {
        #[cfg(ruin_cpu_renderer)]
        return self.renderer.render(list, engine, changed);
        #[cfg(not(ruin_cpu_renderer))]
        {
            let _ = changed;
            self.image = ruin_paint::cpu::render(list, engine);
            &self.image
        }
    }

    /// The last drawing.
    pub fn image(&self) -> &ruin_paint::cpu::Image {
        #[cfg(ruin_cpu_renderer)]
        return self.renderer.image();
        #[cfg(not(ruin_cpu_renderer))]
        &self.image
    }
}
