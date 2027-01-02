//! A page: read, changed, updated and drawn. Most programs use it through [`ruin::Document`](crate::Document).
//!
//! A [`Document`] holds a parsed page, its style sheets and fonts. [`Document::frame`] runs the pipeline,
//! cascade then layout then paint, and returns a [`Frame`]: the computed styles, the boxes and the display
//! list. Every problem along the way is a [`Diagnostic`] with a code, a source span and usually a fix.
//!
//! A live page keeps its frame. Changes go through the document ([`Document::set_class`],
//! [`Document::set_state`], [`Document::set_style`], [`Document::set_attr`], [`Document::set_text`]) and [`Document::update`] brings
//! the frame up to date doing only the work they need: it restyles the elements a change can reach, skips
//! layout when no geometry changed, patches the display list in place, and returns the [`Damage`] a renderer
//! needs to know about.
//!
//! To see where an update's time goes, turn on [`Document::set_update_timing`]: [`Document::update_timings`]
//! then splits the last update into style, animate, layout and paint ([`UpdateTimings`]). They all run on the
//! thread that updates the document, `ruin::window`'s page thread; recording the frame's delta for a render thread,
//! and the renderer's upload and draw, come after. A pipelined frame costs about the slowest thread's time, so
//! the split says what moving work off the page thread could save.
//!
//! `lottie` elements play Lottie animations by the document's clock: [`Document::set_animation`] (or
//! [`Document::open`]) loads them, [`Document::set_time`] moves the clock, and [`Document::update`] repaints
//! what moved, as for any other change. Each element plays on its own: [`Document::pause_lottie`],
//! [`Document::play_lottie_marker`] and the rest pause it, seek, change its speed or play a stretch of it.
//!
//! `img` elements show images: [`Document::load_image`] (or [`Document::set_image`], or [`Document::open`], which
//! reads them from beside the page) loads what a `src` names, in any format [`ruin::image`] reads (PNG, JPEG,
//! GIF, WebP and more, and DDS or KTX2 with or without compressed blocks), and the next update lays out and repaints
//! the elements that show it. A `background-image: url()` names an image the same way.
//!
//! A list too long to keep a row for every item is a [`VirtualList`]: a screenful of rows in a scroll container,
//! reused as it scrolls.
//!
//! ```
//! use ruin::document::{Document, Viewport};
//!
//! let mut doc = Document::from_html("page.html", r#"<body><p style="color: teal">Hello</p></body>"#);
//! assert!(doc.diagnostics().is_empty());
//! let frame = doc.frame(Viewport { width: 320.0, height: 200.0, auto_height: false });
//! let image = doc.render(&frame, 1.0);
//! assert_eq!((image.width, image.height), (320, 200));
//! ```

use std::fmt::Write as _;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub use crate::dom::{CodeSite, Diagnostic, ElementState, NodeId, Severity, SiteId, SourceId, Sources, Span};
pub use crate::jobs::{Jobs, Pool, Serial};
pub use crate::layout::{BoxLayout, Item, LayoutResult, Layouter, Rect, Viewport};
pub use crate::paint::cpu::Image;
pub use crate::paint::image;
/// 3D views: cameras, lengths, strokes and the recorder [`Document::draw3d`] hands its closure.
pub use crate::paint::view3d;
pub use crate::paint::{Cmd, DisplayList, Fallback, FrameDelta, Mirror, RRect, Splice, Translate};
pub use crate::style::media::{
    ColorScheme, Contrast, DisplayMode, EdgeInsets, EnvRect, Environment as MediaEnvironment,
    InputCapabilities as MediaInput, PointerAccuracy, Preferences as MediaPreferences, Resolution as MediaResolution,
    Screen as MediaScreen, SystemAccent, UpdateRate, Variables as EnvVariables,
};
pub use crate::style::{ComputedStyle, Origin, Styles, spec_json};
pub use crate::text::{FaceInfo, FallbackFont, GlyphSource, Glyphs, TextEngine};
pub use classes::{ClassError, ClassId};
pub use cues::{Cue, CueKind};
pub use data_address::data_address;
#[cfg(feature = "browser")]
pub(crate) use data_address::percent_decoded;
use data_address::short;
pub use density::{DensitySource, InputDistances, ScreenDensity, edid_size_mm};
pub use domain::FocusDomain;
pub use drag::{Drag, DragData, DragItem, DragKind, DragSource};
pub use edit::{EditError, Template};
pub use effect_inputs::EffectInputError;
pub use element::{ElementMut, ElementRef, Which};
pub use event_names::{EVENTS, event_name, is_event_name};
pub use events::{
    AnimationEvent, AnimationEventKind, Event, EventCursor, EventKind, TransitionEvent, TransitionEventKind,
};
pub use field::{
    Capitalize, EnterKey, InputMode, KeyboardFocus, KeyboardLayout, KeyboardMode, Selection, TextInputHints,
};
pub use focus::{FocusFrom, Key, KeyOutcome, Toward, User};
pub use highlight::TextMark;
pub use inline_style::StyleError;
pub use input::{
    Button, Clipboard, Gesture, Input, KeyEvent, Modifiers, PadAxis, PadButton, Pointer, PointerKind, Response, Stick,
    Submit, Swipe, TOUCH_STYLE, Takes, TapArea, TextInput, TouchEvent, TouchEventKind, TouchPad, TouchPadChange,
    TouchPlace, WHEEL_LINE,
};
pub use orbit3d::Orbited;
pub use pads::{PadKind, PlayingWith};
#[cfg(all(feature = "window-software", feature = "derive"))]
pub(crate) use page_files::Later;
pub use page_files::PageFiles;
pub use players::PlayerInput;
pub use property::{Inherits, PropertyError};
pub use scaled::{ListChange, ScaledList};
pub use scene_input::SceneEvent;
pub use small_text::{DECK_SCREEN, DECK_TEXT_HEIGHT};
pub use text_range::{TextPosition, TextRange};
pub use timing::UpdateTimings;
pub use touch_select::ClipboardTap;
pub use typeahead::TypeAhead;
pub use virtual_list::{Row, VirtualList, VirtualListError};

mod access;
pub use access::{
    AccessAction, AccessChanges, AccessLine, AccessMirror, AccessNode, AccessRange, AccessRevision, AccessStates,
    AccessText, AccessTree, Actions, Announcement, Announcer, Live, MIN_TARGET, Narrator, Relevant, Role, Spoken,
    TablePlace, Toggled, role_names,
};
#[cfg(feature = "access")]
pub use access::{accesskit_id, from_accesskit_id, kit_role};
mod anchored;
mod anchoring;
mod animate;
mod bars;
mod capture;
pub(crate) use capture::{Assembly, RecordedFrame, read_record, write_record};
pub use capture::{CapturedDeclaration, CapturedDetail, CapturedElement, NO_ELEMENT, PageCapture};
mod characters;
mod classes;
mod clock;
mod code_made;
pub mod commands;
mod component_files;
mod component_styles;
mod containers;
mod controls;
mod cook;
#[cfg(feature = "cast")]
pub(crate) mod copied;
mod cues;
mod curve;
mod data_address;
mod define;
mod deltas;
pub use define::{Behavior, DefineError, ElementDef, Handled, Pointed};
mod density;
mod discrete;
mod domain;
mod drag;
mod dropdown;
mod dump;
mod early;
mod edit;
mod effect_inputs;
mod element;
mod event_names;
#[cfg(feature = "event-trace")]
mod event_trace;
mod events;
mod transition_events;
#[cfg(feature = "event-trace")]
pub use event_trace::{EventTrace, TRACE_CAPACITY, TraceEvent, TraceRecord, TraceSnapshot};
mod carousel;
mod extent;
mod field;
mod films;
pub(crate) mod focus;
mod fragment;
mod fresh;
mod generated;
mod glide;
mod history;
mod scroll_state;
pub use history::{CAUSE_CAPACITY, FrameRecord, HISTORY_CAPACITY, PaintPath, RenderNote, RestyleCause, UpdateDetail};
#[cfg(feature = "inspect")]
pub mod inspect;
#[cfg(feature = "inspect")]
pub use crate::style::cascade::inspect::{
    CascadeDeclaration, CascadeReport, CascadeStatus, CascadeTarget, DeclarationSite, PropertySource, PropertyStep,
    PropertyTrace,
};
mod geometry;
mod highlight;
mod hit;
mod imports;
mod inline_style;
mod input;
mod into_view;
mod keep;
mod language;
mod layouts;
mod letters;
mod lint;
mod looks;
pub use looks::{ControlTrack, HostControl, LookChange, Pointing};
mod marks;
mod native;
pub use native::{NATIVE_STYLE, Platform};
mod leaving;
mod navigation;
mod open;
mod orbit3d;
mod overlays;
mod pads;
mod page_files;
mod pass;
mod pending;
mod playback;
mod players;
mod preferences;
mod property;
pub mod reconcile;
mod restyle;
mod scaled;
mod scene_input;
mod scenes3d;
mod select;
mod shape_images;
mod skip;
mod small_text;
mod snap;
mod stylesheet;
mod svg;
mod svg_image;
mod text_range;
mod timing;
mod touch_select;
mod trail;
mod transition;
#[cfg(feature = "bind")]
mod translated;
mod tree;
mod typeahead;
mod update;
mod user_settings;
pub use user_settings::UserSettings;
mod view_transition;
mod views3d;
mod virtual_list;
mod web_fonts;
mod words;

use shape_images::ShapeImages;
use snap::SnapIntent;
use svg::*;
use timing::{Stage, Stopwatch, Total};
use transition::*;
use tree::*;

use crate::dom::{Atom, Atoms, Attr, NodeKind, StyleLink, Tree, diag, json};
use crate::hash::SlimMap;
use crate::paint::lottie::Animation;
use crate::paint::{Media, PaintIndex, ParamRamp, Playing};
use crate::style::computed::{PointerEvents, Visibility, WindowDrag};
use crate::style::transition::{Animatable, AnimatedValue, AnimatedValues, Ops, Track, transform_pair};
use crate::style::{CascadeInput, Feature, Place, RestyleRoot, RuleIndex, SharedSheet, StyleSheet, USER_AGENT_CSS};
use extent::Extent;

/// A style sheet's name and the diagnostics parsing it produced.
struct SheetInfo {
    name: String,
    /// Where its text is in its source, when that's a page with a `<style>` in it: the whole source otherwise.
    #[cfg(feature = "cast")]
    within: Option<Range<usize>>,
    owner: Option<NodeId>,
    diagnostics: Vec<Diagnostic>,
    media_diagnostics: Vec<Diagnostic>,
    /// The parse other documents with the same sheet share, kept while the sheet is in use.
    shared: Option<Arc<SharedSheet>>,
    /// What the page calls the sheet by, whatever else changes.
    id: u32,
    /// Where it is, and what's around it when another sheet imports it.
    place: Arc<Place>,
    /// The sheet that imports it, by id, and which of that one's imports it is.
    import: Option<(u32, u32)>,
}

impl SheetInfo {
    /// A sheet that isn't the markup's, nor imported.
    fn new(id: u32, name: &str, diagnostics: Vec<Diagnostic>, shared: Option<Arc<SharedSheet>>) -> SheetInfo {
        SheetInfo {
            name: name.into(),
            #[cfg(feature = "cast")]
            within: None,
            owner: None,
            diagnostics,
            media_diagnostics: Vec::new(),
            shared,
            id,
            place: Arc::default(),
            import: None,
        }
    }
}

/// A page: markup, style sheets and fonts.
pub struct Document {
    #[cfg(feature = "inspect")]
    motion_captures: inspect::triggers::Captures,
    /// Fields that were a password's before their type changed: see [`Document::was_password`].
    #[cfg(feature = "cast")]
    passwords: crate::hash::FastSet<NodeId>,
    /// Identity for document-scoped typed handles; moving the document preserves it.
    handle_scope: u64,
    /// Counts what may have changed the accessibility tree: see [`Document::access_revision`].
    access_edits: u64,
    /// What Ruin says itself, in the page's language: see [`Document::set_word`].
    words: Arc<words::Words>,
    words_shown: words::WordsShown,
    /// See [`Document::set_language`].
    language_shown: language::Shown,
    media_preferences: MediaPreferences,
    media_input: MediaInput,
    media_resolution: MediaResolution,
    media_screen: MediaScreen,
    env_variables: EnvVariables,
    /// The system's accent color, if the host said: see [`Document::set_system_accent`].
    accent: Option<SystemAccent>,
    /// What it was last told of the user's settings: see [`Document::set_user_settings`].
    told: user_settings::Told,
    /// The system's own that it follows, and which reading of them it has: `Some(None)` where the system isn't asked. See
    /// [`Document::follow_user_settings`].
    #[cfg(feature = "settings")]
    follows: Option<Option<(Arc<crate::settings::Shared>, u64)>>,
    /// The system whose look the native style has; see [`Document::set_platform`].
    platform: Option<Platform>,
    sources: Sources,
    atoms: Atoms,
    tree: Tree,
    page: SourceId,
    parse_diagnostics: Vec<Diagnostic>,
    #[cfg(feature = "bind")]
    missing_fields: std::collections::HashSet<(NodeId, String)>,
    /// What's wrong with what code gave the page, and where that code is.
    code_made: code_made::CodeMade,
    /// The user-agent sheet first, then markup-owned sheets in tree order, then host-added sheets.
    sheets: Vec<StyleSheet>,
    /// Parallel to `sheets`.
    sheet_info: Vec<SheetInfo>,
    index: Option<RuleIndex>,
    engine: TextEngine,
    /// How many of the engine's fonts the last [`Document::record_delta`] passed on.
    fonts_sent: usize,
    /// Linked style sheets not loaded yet (see [`Document::load_links`]).
    pending_links: Vec<StyleLink>,
    imports: imports::Imports,
    linked: Vec<PathBuf>,
    /// The live frame [`Document::update`] keeps up to date, and where its display list's commands came from.
    current: Option<(Frame, PaintIndex)>,
    /// How many updates changed what's drawn (see [`Document::picture`]).
    pictures: u64,
    /// Whether a model was ever bound to it ([`Document::note_bound`]).
    #[cfg(feature = "bind")]
    bound: bool,
    /// Whether an edit may have named a picture or animation that isn't loaded (see [`page_files::Later`]).
    named_file: bool,
    /// Where to restyle from at the next update.
    restyle: Vec<RestyleRoot>,
    /// Where each of `restyle`'s nodes is in it, so marking a node again is a lookup, not a search.
    restyle_at: SlimMap<NodeId, u32>,
    /// Text nodes whose text changed since the last update.
    texts_changed: Vec<NodeId>,
    /// Svg and lottie elements whose drawing changed with an attribute, an animation or the clock.
    svgs_changed: Vec<NodeId>,
    /// Scroll containers scrolled since the last update.
    scrolled: Vec<NodeId>,
    /// Elements moved by [`Document::set_translate`] since the last update.
    translated: Vec<NodeId>,
    /// Labels pinned to points in 3D views ([`Document::pin3d`]), each update moving them where theirs are seen.
    pins: SlimMap<NodeId, views3d::Pin>,
    /// The labels among them that make room for each other.
    pin_ranks: SlimMap<NodeId, views3d::PinRank>,
    /// What 3D views' cameras keep in view ([`Document::fit_camera3d`]), by view.
    fits: SlimMap<NodeId, views3d::Fitted>,
    /// Users' holds on 3D views' cameras ([`Document::orbit3d`]).
    orbits: SlimMap<(NodeId, User), orbit3d::Hold>,
    /// The scenes 3D views show ([`Document::scene3d_mut`]), by view.
    scenes: SlimMap<NodeId, scenes3d::SceneSlot>,
    /// Boxes to paint again whole with nothing else about them changed: those whose background image was set or
    /// removed since the last update.
    repainted: Vec<NodeId>,
    /// How far each scroll container asked about can scroll in the live frame's layout (see
    /// [`Document::scroll_range`]), until it's laid out again.
    scroll_ranges: Vec<(NodeId, (f32, f32))>,
    /// The boxes that follow an anchor or hold their place as the page scrolls, as the live frame's layout placed them
    /// (see [`anchored`]).
    movers: anchored::Movers,
    /// The scrollbars that come and go.
    bars: bars::Bars,
    /// What each scroll container's content reaches in the live frame's layout, kept to take in a layout
    /// changed in place, and for their scrollbars.
    extents: Vec<Extent>,
    /// Whether `extents` may not hold every scroll container: they're found again at the next layout.
    extents_stale: bool,
    /// Loaded animations, the clock, and the scroll offsets.
    media: Media,
    /// The animated pictures, and which frame of each shows.
    films: films::Films,
    /// The font files `@font-face` rules named, and the faces added from them.
    web_fonts: web_fonts::WebFonts,
    /// The `lottie` elements, found again whenever nodes are added.
    lotties: Vec<NodeId>,
    /// The `img` elements, those added since the page was read after the ones it had.
    imgs: Vec<NodeId>,
    /// Whether the tree has an `svg` element, found again whenever nodes are added: without one, a text that
    /// changes is never part of a drawing, and [`Document::set_text`] needn't look for one above it.
    has_svg: bool,
    /// Whether the tree changed since the last update in a way that runs the whole pipeline.
    restructured: bool,
    /// The structure edits since the last update, which it takes in place.
    splices: edit::Splices,
    /// The `src` and `loop` attributes' names.
    lottie_attrs: [Atom; 2],
    /// The live frame's layout tree, kept to update in place.
    layouter: Layouter,
    /// The loaded images, for `layouter`.
    shape_images: Arc<ShapeImages>,
    /// An update's lists, kept for the next.
    work: UpdateWork,
    generated_context: generated::ContextState,
    /// Scroll buttons, markers and initial targets.
    carousels: carousel::Carousels,
    /// What an attribute change restyles for, kept for the next.
    features: Vec<Feature>,
    /// Each user's pointer and focus.
    users: focus::Users,
    /// Focus to check once the new style is known.
    deferred_focus: pending::Pending<(NodeId, Option<NodeId>)>,
    /// Each user's directional moves, for the opposite direction to go back.
    trails: [trail::Trail; crate::dom::USERS as usize],
    /// The users whose focus a nav-* route granted (bit `user.index()`), which may be on an element outside the
    /// Tab order. One mask, so an update with none of them checks nothing.
    navigation_focus: u8,
    /// The focus domain the document shares its users' focus in, if any.
    domain: Option<domain::Membership>,
    /// The text fields, and each user's editing and on-screen keyboard.
    fields: field::Fields,
    /// The checkboxes, radio buttons and sliders.
    controls: controls::Controls,
    /// The elements the app defined ([`Document::define_element`]).
    definitions: define::Definitions,
    selects: dropdown::Selects,
    /// The dialogs and popovers that are open.
    overlays: overlays::Overlays,
    /// The target element (`:target`): see [`Document::set_target`].
    target: Option<NodeId>,
    /// Each user's pointers, gamepad and the rest of their input.
    input: input::InputState,
    /// What input did, while it's logged.
    events: events::EventLog,
    /// What input did that a sound answers, while cues are kept.
    cues: cues::Cues,
    /// Drags going on, and what was dropped: see [`Document::drag`].
    drags: drag::Drags,
    density: density::Density,
    /// The controls the app draws: see [`Document::claim_look`].
    looks: looks::Looks,
    /// The elements with a transition of `-ruin-move`.
    gliders: glide::Gliders,
    /// The view transition that's starting or running: see [`Document::start_view_transition`].
    view_transition: Option<view_transition::View>,
    /// What was taken out of the page and is on its way out, as `@-ruin-exit-style` has it.
    pub(crate) leaving: Vec<leaving::Leaving>,
    /// When something outside the page's styles changes next, on the clock's time ([`Document::wake_at`]).
    wake: f64,
    /// A layout since the last update ([`Document::lay_out_now`]).
    early: early::Early,
    /// The keyframe animations' state between updates.
    animating: animate::Animating,
    /// The custom properties the host registered (see [`Document::register_property`]).
    registered: Arc<[Arc<crate::style::property::Registration>]>,
    /// Each user's selection on the page, outside text fields.
    selections: select::Selections,
    /// The text the app marks: see [`Document::set_highlight`].
    text_marks: highlight::TextMarks,
    /// The handles and menus of what users selected with a finger.
    touch_tools: touch_select::TouchTools,
    /// How far the host scrolled its view of the page: see [`Document::set_page_scroll`].
    page_scroll: (f32, f32),
    /// Which content is left out of layout and paint while nobody sees it: see [`skip`].
    skip: skip::Skipping,
    /// What stays in view as what's above it changes size: see [`anchoring`].
    anchoring: anchoring::Anchoring,
    /// The system's clipboard, when the host plugged it in.
    clipboard: Option<Box<dyn Clipboard>>,
    /// Whether updates time their stages, and the last one's times.
    timing: timing::Timing,
    history: history::History,
}

/// The lists an update fills, emptied after it so the next one reuses their memory: the changes it takes in
/// (swapped with the document's), the nodes layout has to take in, the nodes and texts paint has to redo.
#[derive(Default)]
pub(crate) struct UpdateWork {
    roots: Vec<RestyleRoot>,
    texts_changed: Vec<NodeId>,
    svgs_changed: Vec<NodeId>,
    scrolled: Vec<NodeId>,
    translated: Vec<NodeId>,
    repainted: Vec<NodeId>,
    moved: Vec<NodeId>,
    nodes: Vec<NodeId>,
    /// Of `nodes`, those restyled in their colors alone, in order, when nothing else moved or changed them.
    recolored: Vec<NodeId>,
    /// Of `nodes`, those only translated (or moved by a transform animation paint follows), in order.
    only_moved: Vec<NodeId>,
    texts: Vec<usize>,
    changes: Vec<crate::style::StyleChange>,
    /// For [`svg_roots`].
    path: Vec<(NodeId, Option<NodeId>)>,
    /// For [`Document::set_time`]: which of the display list's tracks a painted command draws with.
    tied: Vec<bool>,
}

impl UpdateWork {
    fn clear(&mut self) {
        self.changes.clear();
        self.roots.clear();
        self.texts_changed.clear();
        self.svgs_changed.clear();
        self.scrolled.clear();
        self.translated.clear();
        self.repainted.clear();
        self.moved.clear();
        self.nodes.clear();
        self.recolored.clear();
        self.only_moved.clear();
        self.texts.clear();
    }
}

/// Whether a tree has an `svg` element.
fn has_svg(tree: &Tree, atoms: &Atoms) -> bool {
    atoms.svg().is_some_and(|svg| {
        tree.descendants(tree.root())
            .any(|n| tree.element(n).is_some_and(|e| e.tag == svg))
    })
}

/// The `lottie` elements in a tree.
fn find_lotties(tree: &Tree, atoms: &Atoms) -> Vec<NodeId> {
    find_tagged(tree, atoms, "lottie")
}

/// The elements with tag `name`, in tree order.
fn find_tagged(tree: &Tree, atoms: &Atoms, name: &str) -> Vec<NodeId> {
    let Some(tag) = atoms.get(name) else {
        return Vec::new();
    };
    tree.descendants(tree.root())
        .filter(|&n| tree.element(n).is_some_and(|e| e.tag == tag))
        .collect()
}

/// The natural size in CSS pixels, a pixel of it to a pixel, of the image an `img` shows (turned upright, as
/// [`Media::images`] keeps it), shown as `node`'s `image-orientation` says: with `none`, a quarter-turned image's
/// width and height swap back.
fn natural_size(styles: &Styles, node: NodeId, sprite: &crate::paint::Sprite) -> crate::style::NaturalSize {
    if let Some(picture) = &sprite.picture {
        return picture.natural;
    }
    let (w, h) = sprite.natural_size();
    let turned = sprite.image.orientation() >= 5;
    let none = styles
        .get(node)
        .is_some_and(|s| s.image_orientation == crate::style::computed::ImageOrientation::None);
    let (w, h) = if turned && none { (h, w) } else { (w, h) };
    crate::style::NaturalSize::of(w, h)
}

/// Has layout size the `img` at `node` by the image it shows, unless its `content` has another in its place.
fn set_natural_size(styles: &mut Styles, node: NodeId, sprite: &crate::paint::Sprite) {
    if content_image(styles, node).is_none() {
        let size = natural_size(styles, node, sprite);
        styles.natural_sizes.insert(node, size);
    }
}

/// The image in the place of `node`, if its `content` is one alone.
fn content_image(styles: &Styles, node: NodeId) -> Option<&Arc<crate::style::values::BgImage>> {
    styles.get(node)?.content.replacement()
}

/// Has layout size what was styled with an image in its place, since it was last asked, by that image: as nothing when
/// its file isn't loaded, and without a size of its own when it has none, as a gradient.
fn size_content(styles: &mut Styles, media: &Media) {
    let nothing = crate::style::NaturalSize::of(0.0, 0.0);
    let mut nodes = std::mem::take(&mut styles.replaced);
    for node in nodes.drain(..) {
        let Some(image) = content_image(styles, node) else {
            continue;
        };
        let size = match image.picture() {
            Some((src, density)) => {
                let sprite = (styles.get(node)).and_then(|s| media.sprite(src, s.image_orientation));
                Some(sprite.map_or(nothing, |s| s.natural().at(density)))
            }
            None => matches!(**image, crate::style::values::BgImage::Set(_)).then_some(nothing),
        };
        match size {
            Some(size) => {
                styles.natural_sizes.insert(node, size);
            }
            None => {
                styles.natural_sizes.remove(&node);
            }
        }
    }
    styles.replaced = nodes;
}

/// [`Document::scroll_range`] in a layout.
fn scroll_range_in(styles: &Styles, layout: &LayoutResult, node: NodeId) -> Option<(f32, f32)> {
    Extent::new(node).measure(styles, layout, extent::Keep::Nothing)
}

/// Measures how far every scroll container scrolls in a new layout, for its scrollbars (`media.scroll_range`),
/// and keeps each scroll offset in `media` within its range: content that shrank scrolls back with it, and a box
/// that's no longer a scroll container isn't scrolled. Each container whose offset or range changes goes in
/// `moved`, to repaint. The ranges it finds go in `ranges`, kept until the next layout, and what each container's
/// content reaches in `extents`, one for every scroll container. With `rescan`, the scroll containers are found
/// again in the layout; without, they're those in `extents`. With `in_place`, the layout is the last one changed
/// in place: the boxes in `moved` from that index on and the texts given were laid out again, and nothing was
/// restyled, so `extents` takes in only those.
#[allow(clippy::too_many_arguments)]
fn clamp_scrolls(
    tree: &Tree,
    styles: &Styles,
    layout: &LayoutResult,
    media: &mut Media,
    moved: &mut Vec<NodeId>,
    ranges: &mut Vec<(NodeId, (f32, f32))>,
    extents: &mut Vec<Extent>,
    rescan: bool,
    in_place: Option<(usize, &[usize])>,
) {
    let end = moved.len();
    if rescan {
        let scrolls = |node: NodeId| styles.get(node).is_some_and(crate::paint::scrolls);
        extents.retain(|e| layout.box_index(e.node).is_some() && scrolls(e.node));
        for b in &layout.boxes {
            if scrolls(b.node) && !extents.iter().any(|e| e.node == b.node) {
                extents.push(Extent::new(b.node));
            }
        }
    }
    // Only a restyle, a structure edit or a layout of other boxes adds or takes away one.
    debug_assert!(
        layout
            .boxes
            .iter()
            .filter(|b| styles.get(b.node).is_some_and(crate::paint::scrolls))
            .all(|b| extents.iter().any(|e| e.node == b.node))
            && extents.iter().all(|e| layout.box_index(e.node).is_some()),
        "the scroll containers are those found before"
    );
    // What's left out for now is scrolled as it was once it's back.
    media
        .scroll
        .retain(|node, _| extents.iter().any(|e| e.node == *node) || styles.in_skipped(tree, *node));
    media
        .scroll_range
        .retain(|node, _| extents.iter().any(|e| e.node == *node));
    for e in extents.iter_mut() {
        let node = e.node;
        let range = in_place
            .and_then(|(from, texts)| e.update(styles, layout, &moved[from..end], texts))
            .or_else(|| e.measure(styles, layout, extent::Keep::Parts));
        if let Some(r) = range {
            ranges.push((node, r));
        }
        // Its scrollbars show where it overflows.
        let shown = range.filter(|&(w, h)| w > 0.0 || h > 0.0);
        let resized = match shown {
            Some(r) => media.scroll_range.insert(node, r) != Some(r),
            None => media.scroll_range.remove(&node).is_some(),
        };
        let offset = media.scroll_offset(node);
        let skipped = styles.get(node).is_some_and(|s| styles.skips.skips(node, s));
        let to = match range {
            _ if skipped => offset,
            Some((w, h)) => (offset.0.clamp(0.0, w), offset.1.clamp(0.0, h)),
            None => (0.0, 0.0),
        };
        if to != offset {
            if to == (0.0, 0.0) {
                media.scroll.remove(&node);
            } else {
                media.scroll.insert(node, to);
            }
        }
        if to != offset || resized {
            moved.push(node);
        }
    }
}

/// What changed in the display list at an [`Document::update`], for a renderer to redraw.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Damage {
    /// Nothing: the last frame is still right.
    None,
    /// Only these commands changed, in place; the list kept its length and every other command (the canvas
    /// color may have changed too, and when it changed alone there are no ranges). A range can take in a few unchanged transform commands between two that
    /// changed (the end of one group and the start of the next), to join them.
    Paint(Vec<Range<usize>>),
    /// Commands were taken out of the list and others put in (a scroll container's children sliding into and out
    /// of view, a background that shows on hover), and some changed in place: a renderer that kept the list before draws only what was added (see
    /// [`Splice`]). Drawn as [`Damage::Full`] is, it's right too.
    Splice(Splice),
    /// The whole list is new.
    Full,
}

/// One run of the pipeline.
#[derive(Clone, Debug)]
pub struct Frame {
    pub viewport: Viewport,
    pub styles: Styles,
    pub layout: LayoutResult,
    pub display_list: DisplayList,
    /// Problems found while computing styles (such as undefined custom properties).
    pub diagnostics: Vec<Diagnostic>,
}

impl Default for Document {
    fn default() -> Document {
        Document::new()
    }
}

#[cfg(test)]
mod tests;
