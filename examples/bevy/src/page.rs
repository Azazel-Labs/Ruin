//! Pages: a document as a component, made when its asset is loaded and updated every frame.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use bevy::asset::AssetEvent;
use bevy::camera::{NormalizedRenderTarget, RenderTarget};
use bevy::ecs::entity::EntityHashSet;
use bevy::ecs::event::EntityEvent;
use bevy::platform::cell::SyncCell;
use bevy::prelude::*;
use bevy::time::Real;
use bevy::window::{PrimaryWindow, RequestRedraw};
use ruin::cook::Cooked;
use ruin::document::RenderNote;
use ruin::dom::NodeKind;
use ruin::render::Bend;
use ruin::{
    Change, Damage, Document, EventCursor, FrameDelta, MediaInput, MediaResolution, Narrator, NodeId, PointerAccuracy,
    Takes,
};
use ruin::{Spoken, User, Viewport};

use crate::asset::{RuinHtml, report};
use crate::input::PageInput;
use crate::panel::{RuinPanel, Standing, clip_from_local};
use crate::picture::{Bound, PageImage, Pictures};

/// A page of HTML and CSS over a camera's viewport, or in the world with a [`RuinPanel`] beside it.
///
/// Spawn it on an entity of its own. Despawning the entity takes the page down.
#[derive(Component)]
pub struct RuinPage {
    /// The page's zoom: CSS pixels to Bevy's logical pixels. The page is laid out in the viewport divided by it.
    pub zoom: f32,
    /// The camera it covers and is drawn with. `None` is the active camera of the primary window that draws last, and for
    /// one in the world, every 3D camera that sees it.
    pub camera: Option<Entity>,
    /// Which of a camera's pages is over which: higher is over lower, and gets input first.
    pub order: i32,
    /// Whether it's drawn and takes input. A hidden page keeps its state, and its clock stands still.
    pub visible: bool,
    /// Which input it's given.
    pub input: PageInput,
    /// What it keeps of that from what's behind it, the game and the pages under it: what's on something it shows
    /// ([`Takes::Shown`], the default), all of it, as a window does ([`Takes::Everywhere`]), or nothing, for a page that only
    /// watches ([`Takes::Nothing`]).
    pub takes: Takes,
    /// Whether it's told what the player set in their system: less motion (`prefers-reduced-motion`), more contrast, the
    /// text size and the accent color. It is unless you turn it off, for a game that has settings of its own for them.
    pub follow_user_settings: bool,
    /// Whether [`crate::RuinSpoken`] is sent with what a screen reader would say of the page, for a voice of the game's own
    /// to read it to a player who has no reader. It's off unless you turn it on.
    pub read_aloud: bool,
    /// What finds the lines to say: it can say them in the page's language, follow the pointer too, or read the page out.
    pub narrator: Narrator,
    /// Whether it was read aloud after the last update.
    reading: bool,
    asset: Option<Handle<RuinHtml>>,
    pictures: Pictures,
    /// A `Document` is `Send` but not `Sync`, so it's only ever reached through `&mut`.
    live: SyncCell<Option<Live>>,
}

/// A page's document, and where the page is.
pub(crate) struct Live {
    pub doc: Document,
    /// The events sent to the game so far.
    pub cursor: EventCursor,
    /// Where it was at the last update: what input positions are on.
    pub place: Option<Place>,
    /// How it's bent, when it's on a panel in the world and shown.
    pub bent: Option<Bend>,
    /// Whether the mouse is on the page, and whether it's on one of its elements.
    pub pointed: bool,
    pub over: bool,
    pub drawn: Drawn,
    /// The open inspector's panel, a document drawn over it.
    pub panel: Option<Drawn>,
    /// The game asked for the inspector to open, or to close.
    #[cfg(feature = "inspector")]
    pub inspect: Option<bool>,
}

/// What the renderer is told of a document.
pub(crate) struct Drawn {
    /// The last update's change, until the renderer takes it.
    pub delta: FrameDelta,
    pub waiting: bool,
    pub animating: bool,
    /// Whether something moves with every frame, as an animated picture doesn't.
    pub moves: bool,
    /// Physical pixels to a CSS one, at the last update; none for one that wasn't shown.
    pub scale: Option<f32>,
    /// The game's images on the page, kept as they are now for the renderer.
    pub images: Vec<Bound>,
    /// Which document it is, of all so far: the renderer lets go of the last one's glyphs when it changes.
    pub generation: u64,
    /// The number of the last update, when what the renderer does with it is to come back in `noted`.
    pub frame: Option<u64>,
    pub noted: Option<(u64, RenderNote)>,
}

/// Where a page is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Place {
    pub camera: Entity,
    pub camera_order: isize,
    /// The window it's in, if its camera draws to one.
    pub window: Option<Entity>,
    /// The viewport in the camera's target, in physical pixels.
    pub rect: URect,
    /// Physical pixels to a logical one, and to a CSS one.
    pub logical: f32,
    pub scale: f32,
    /// Where its panel is, for one in the world.
    pub standing: Option<Standing>,
}

impl Place {
    /// A point of the window, in logical pixels, in the page's CSS pixels.
    pub fn on_page(&self, at: Vec2) -> Vec2 {
        if let Some(standing) = &self.standing {
            return standing.follow(self.in_view(at));
        }
        (at * self.logical - self.rect.min.as_vec2()) / self.scale
    }

    /// Whether a point of the window, in logical pixels, is in the page's viewport, and on its panel for one in the world.
    pub fn contains(&self, at: Vec2) -> bool {
        let px = at * self.logical;
        let inside = px.cmpge(self.rect.min.as_vec2()).all() && px.cmplt(self.rect.max.as_vec2()).all();
        inside && self.standing.is_none_or(|s| s.hits(self.in_view(at)))
    }

    /// A point of the window, in logical pixels, in the camera's view: from (-1, -1) to (1, 1) with y up.
    fn in_view(&self, at: Vec2) -> Vec2 {
        let at = (at * self.logical - self.rect.min.as_vec2()) / self.rect.size().as_vec2();
        Vec2::new(at.x * 2.0 - 1.0, 1.0 - at.y * 2.0)
    }

    /// A point of the page, in CSS pixels, in the window's logical pixels.
    pub fn in_window(&self, at: Vec2) -> Vec2 {
        if let Some(standing) = &self.standing {
            let seen = standing.seen(at);
            let at = Vec2::new(seen.x + 1.0, 1.0 - seen.y) / 2.0;
            return (at * self.rect.size().as_vec2() + self.rect.min.as_vec2()) / self.logical;
        }
        (at * self.scale + self.rect.min.as_vec2()) / self.logical
    }
}

/// Sent to a page's entity when its document is made, from its asset or again after its files changed: the time to
/// look up elements, set what the page shows first, or register effects. For a page made from HTML or a document it's
/// sent in the page's first frame.
#[derive(EntityEvent, Clone, Copy, Debug, PartialEq, Eq)]
pub struct RuinReady {
    #[event_target]
    pub page: Entity,
    /// Whether it replaced an earlier document, whose elements' [`ruin::NodeId`]s mean nothing in this one.
    pub reloaded: bool,
}

impl RuinPage {
    fn with(asset: Option<Handle<RuinHtml>>, doc: Option<Document>) -> RuinPage {
        RuinPage {
            zoom: 1.0,
            camera: None,
            order: 0,
            visible: true,
            input: PageInput::default(),
            takes: Takes::default(),
            follow_user_settings: true,
            read_aloud: false,
            narrator: Narrator::default(),
            reading: false,
            asset,
            pictures: Pictures::default(),
            live: SyncCell::new(doc.map(Live::new)),
        }
    }

    /// The page in an asset: `RuinPage::load(asset_server.load("hud.html"))`. It shows once the file and what it links
    /// to are loaded, and again when they change.
    pub fn load(html: Handle<RuinHtml>) -> RuinPage {
        RuinPage::with(Some(html), None)
    }

    /// A page from HTML the game has. `name` is what its diagnostics call it.
    pub fn from_html(name: &str, html: &str) -> RuinPage {
        let doc = document(name, html, None);
        report(&doc);
        RuinPage::from_document(doc)
    }

    /// A page of a document made some other way.
    pub fn from_document(doc: Document) -> RuinPage {
        RuinPage::with(None, Some(doc))
    }

    /// Covers `camera`'s viewport, instead of the primary window's last camera's.
    pub fn on_camera(mut self, camera: Entity) -> RuinPage {
        self.camera = Some(camera);
        self
    }

    pub fn with_order(mut self, order: i32) -> RuinPage {
        self.order = order;
        self
    }

    pub fn with_zoom(mut self, zoom: f32) -> RuinPage {
        self.zoom = zoom;
        self
    }

    /// Keeps `takes` of its input from what's behind it.
    pub fn with_takes(mut self, takes: Takes) -> RuinPage {
        self.takes = takes;
        self
    }

    pub fn with_input(mut self, input: PageInput) -> RuinPage {
        self.input = input;
        self
    }

    /// The document, to read and change: `None` until its asset is loaded. What's changed shows this frame.
    pub fn doc_mut(&mut self) -> Option<&mut Document> {
        self.live_mut().map(|l| &mut l.doc)
    }

    /// Sets the text of the element with `id`. Returns whether there is one.
    pub fn set_text(&mut self, id: &str, text: &str) -> bool {
        self.with_element(id, |doc, node| {
            fill(doc, node, text);
        })
    }

    /// Puts a class on the element with `id`, or takes it off. Returns whether there is one.
    pub fn set_class(&mut self, id: &str, class: &str, on: bool) -> bool {
        self.with_element(id, |doc, node| {
            doc.set_class(node, class, on);
        })
    }

    /// Sets one CSS property of the element with `id`, a bar's `width` say, and leaves the rest of its `style`; `None`
    /// takes it away. Returns whether there is one. One that Ruin doesn't take is a warning in the log.
    pub fn set_style(&mut self, id: &str, property: &str, value: Option<&str>) -> bool {
        self.with_element(id, |doc, node| {
            if let Change::Failed(e) = doc.set_style(node, property, value) {
                warn!("{e}");
            }
        })
    }

    /// Sets an attribute of the element with `id`, or removes it. Returns whether there is one.
    pub fn set_attr(&mut self, id: &str, name: &str, value: Option<&str>) -> bool {
        self.with_element(id, |doc, node| {
            doc.set_attr(node, name, value);
        })
    }

    /// Draws a Bevy image wherever the page draws the picture `src`: an `img`'s `src`, or a `url()` in its styles. The page
    /// draws from its texture as it is, so what a camera draws into a render target shows on the page each frame, with the
    /// page's corners, fits and filters. It stays when the page's files change.
    ///
    /// ```ignore
    /// page.set_image("map", map_target.clone());
    /// ```
    pub fn set_image(&mut self, src: &str, image: impl Into<PageImage>) {
        self.pictures.set(src, image.into());
    }

    /// Takes back what [`RuinPage::set_image`] gave for `src`.
    pub fn remove_image(&mut self, src: &str) {
        self.pictures.remove(src);
    }

    /// Opens Ruin's inspector over the page, or closes it, from the next update on: for a debug menu, say. Ctrl+Shift+W
    /// does it for the page under the mouse.
    #[cfg(feature = "inspector")]
    pub fn show_inspector(&mut self, open: bool) {
        if let Some(live) = self.live_mut() {
            live.inspect = Some(open);
        }
    }

    /// Whether Ruin's inspector is open over the page.
    #[cfg(feature = "inspector")]
    pub fn inspector_shown(&mut self) -> bool {
        self.live_mut().is_some_and(|l| l.panel.is_some())
    }

    fn with_element(&mut self, id: &str, change: impl FnOnce(&mut Document, ruin::NodeId)) -> bool {
        let Some(doc) = self.doc_mut() else { return false };
        let Some(node) = doc.element_by_id(id) else {
            return false;
        };
        change(doc, node);
        true
    }

    /// What there is to say of it since the last call.
    pub(crate) fn take_lines(&mut self) -> Vec<Spoken> {
        let read = self.read_aloud && self.visible;
        if std::mem::replace(&mut self.reading, read) != read {
            self.narrator.restart();
        }
        match self.live.get() {
            Some(live) if read => self.narrator.update(&live.doc, User::FIRST).to_vec(),
            _ => Vec::new(),
        }
    }

    pub(crate) fn live_mut(&mut self) -> Option<&mut Live> {
        self.live.get().as_mut()
    }
}

impl Drawn {
    pub fn new() -> Drawn {
        static MADE: AtomicU64 = AtomicU64::new(1);
        Drawn {
            delta: FrameDelta::new(),
            waiting: false,
            animating: false,
            moves: false,
            scale: None,
            images: Vec::new(),
            generation: MADE.fetch_add(1, Ordering::Relaxed),
            frame: None,
            noted: None,
        }
    }

    /// Keeps `doc`'s update, which had `damage`, for a renderer that is `drawing`.
    pub fn record(&mut self, doc: &mut Document, mut damage: Damage, scale: f32, drawing: bool) {
        self.animating = doc.is_animating();
        self.moves = doc.next_frame_at().is_some_and(|t| t <= doc.time());
        if drawing {
            // Each change is against the one before it: when that one wasn't taken, or was at another scale, the
            // whole list goes.
            if self.waiting || self.scale != Some(scale) {
                doc.give_back_damage(std::mem::replace(&mut damage, Damage::Full));
            }
            doc.record_delta(&damage, scale, &mut self.delta);
            self.waiting = true;
        }
        self.scale = Some(scale);
        doc.give_back_damage(damage);
    }
}

impl Live {
    fn new(mut doc: Document) -> Live {
        doc.set_event_log(true);
        if doc.media_input() == MediaInput::default() {
            doc.set_media_input(pointers());
        }
        Live {
            doc,
            cursor: EventCursor::default(),
            place: None,
            bent: None,
            pointed: false,
            over: false,
            drawn: Drawn::new(),
            panel: None,
            #[cfg(feature = "inspector")]
            inspect: None,
        }
    }
}

/// What the page's `@media (pointer)` and `(hover)` see, until the game says otherwise.
fn pointers() -> MediaInput {
    let mut input = MediaInput::default();
    if cfg!(any(target_os = "android", target_os = "ios")) {
        input.pointer = PointerAccuracy::Coarse;
        input.any_coarse = true;
    } else {
        input.pointer = PointerAccuracy::Fine;
        input.hover = true;
        input.any_fine = true;
        input.any_hover = true;
    }
    input
}

/// Makes the documents of pages whose assets were loaded, or loaded again.
pub(crate) fn make_pages(
    mut pages: Query<(Entity, &mut RuinPage)>,
    assets: Res<Assets<RuinHtml>>,
    mut changes: MessageReader<AssetEvent<RuinHtml>>,
    mut greeted: Local<EntityHashSet>,
    mut gone: RemovedComponents<RuinPage>,
    mut commands: Commands,
    #[cfg(feature = "inspector")] mut inspectors: NonSendMut<crate::inspect::Inspectors>,
) {
    for entity in gone.read() {
        greeted.remove(&entity);
    }
    let changed: Vec<AssetId<RuinHtml>> = changes
        .read()
        .filter_map(|e| match e {
            AssetEvent::Modified { id } => Some(*id),
            _ => None,
        })
        .collect();
    for (entity, mut page) in &mut pages {
        let page = &mut *page;
        let live = page.live.get();
        let mut reloaded = false;
        if let Some(asset) = &page.asset
            && (live.is_none() || changed.contains(&asset.id()))
        {
            let Some(html) = assets.get(asset) else { continue };
            let mut new = Live::new(html.document());
            if let Some(old) = live.as_ref() {
                new.doc.keep_state_from(&old.doc);
                #[cfg(feature = "inspector")]
                inspectors.replaced(entity, &old.doc, &mut new);
                reloaded = true;
            }
            *live = Some(new);
        }
        if live.is_some() && (greeted.insert(entity) || reloaded) {
            commands.trigger(RuinReady { page: entity, reloaded });
        }
    }
}

/// There's a renderer to take pages' frames: an app without one lays pages out and records nothing.
#[derive(Resource)]
pub(crate) struct Drawing;

/// What a page in the world is on, and where.
type OnPanel = Option<(
    &'static RuinPanel,
    &'static GlobalTransform,
    &'static InheritedVisibility,
)>;

/// A camera, where it is, and whether it's one that sees the world in 3D.
type Eye = (
    Entity,
    &'static Camera,
    &'static RenderTarget,
    Option<&'static GlobalTransform>,
    Has<Camera3d>,
);

/// Styles, lays out and paints each page as the game left it, and keeps the change for the renderer.
pub(crate) fn update_pages(
    mut pages: Query<(Entity, &mut RuinPage, OnPanel)>,
    cameras: Query<Eye>,
    primary: Query<Entity, With<PrimaryWindow>>,
    (time, images): (Res<Time<Real>>, Option<Res<Assets<Image>>>),
    drawing: Option<Res<Drawing>>,
    mut redraw: MessageWriter<RequestRedraw>,
    #[cfg(feature = "inspector")] mut inspectors: NonSendMut<crate::inspect::Inspectors>,
) {
    #[cfg(feature = "inspector")]
    inspectors.retain(|page| pages.contains(page));
    let primary = primary.iter().next();
    let mut animating = false;
    #[cfg_attr(not(feature = "inspector"), allow(unused_variables))]
    for (entity, mut page, on) in &mut pages {
        let page = &mut *page;
        // One in the world is hidden as anything there is.
        let shown = page.visible && on.is_none_or(|(p, _, visible)| p.is_real() && visible.get());
        let mut place = shown
            .then(|| place(page.camera, page.zoom, on.is_some(), &cameras, primary))
            .flatten();
        let Some(live) = page.live.get() else { continue };
        live.doc.set_in_world(on.is_some());
        let bend = on.map(|(panel, ..)| live.doc.host_bend().unwrap_or(panel.bend));
        live.bent = bend.filter(|_| shown);
        let mut layout = place.map(|p| (p.rect.size().as_vec2() / p.scale, p.scale));
        if let (Some((panel, at, _)), Some(bend)) = (on, live.bent) {
            // Laid out whether a window's camera sees it or not: others may.
            layout = Some((panel.size, panel.resolution));
            if let Some((place, eye)) = place.as_mut().and_then(|p| {
                let (_, camera, _, eye, _) = cameras.get(p.camera).ok()?;
                Some((p, (camera.clip_from_view(), eye?)))
            }) {
                place.scale = panel.resolution;
                place.standing = Some(Standing {
                    clip_from_local: clip_from_local(eye.0, eye.1, at),
                    shape: panel.shape(bend),
                    distance: eye.1.translation().distance(at.translation()),
                });
            }
        }
        place = place.filter(|p| p.standing.is_some() == on.is_some());
        live.place = place;
        if place.is_none() {
            live.pointed = false;
            live.over = false;
        }
        let Some((size, scale)) = layout else {
            live.drawn.scale = None;
            if let Some(panel) = &mut live.panel {
                panel.scale = None;
            }
            continue;
        };
        #[cfg(feature = "inspector")]
        inspectors.noted(entity, live);
        let doc = &mut live.doc;
        if let Some(resolution) = MediaResolution::dppx(scale) {
            doc.set_media_resolution(resolution);
        }
        doc.set_time(time.elapsed_secs_f64());
        if page.follow_user_settings {
            doc.follow_user_settings();
        }
        page.pictures.tell(doc, live.drawn.generation, images.as_deref());
        page.pictures.list(images.as_deref(), &mut live.drawn.images);
        let view = Viewport {
            width: size.x,
            height: size.y,
            auto_height: false,
        };
        let damage = doc.update(view);
        #[cfg(feature = "inspector")]
        let changed = damage != Damage::None;
        live.drawn.record(doc, damage, scale, drawing.is_some());
        #[cfg(feature = "inspector")]
        match place {
            Some(place) if on.is_none() => inspectors.follow(entity, live, changed, place, view, drawing.is_some()),
            _ => {
                live.panel = None;
                if live.inspect.take() == Some(true) {
                    warn!(
                        "Ruin's inspector opens over pages on the screen: take the RuinPanel off to look into this one"
                    );
                }
            }
        }
        animating |= live.drawn.animating || live.panel.as_ref().is_some_and(|p| p.animating);
    }
    // An app that only runs on events (Bevy's `WinitSettings::desktop_app`) keeps going while a page moves.
    if animating {
        redraw.write(RequestRedraw);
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

/// Where a page for `camera` goes: `None` without a camera, or before its target has a size.
fn place(
    camera: Option<Entity>,
    zoom: f32,
    in_world: bool,
    cameras: &Query<Eye>,
    primary: Option<Entity>,
) -> Option<Place> {
    let window = |target: &RenderTarget| match target.normalize(primary) {
        Some(NormalizedRenderTarget::Window(w)) => Some(w.entity()),
        _ => None,
    };
    let sees = |c: &Camera, three: bool| c.is_active && (three || !in_world);
    let (entity, camera, target, ..) = match camera {
        Some(camera) => cameras.get(camera).ok().filter(|(_, c, .., three)| sees(c, *three))?,
        None => cameras
            .iter()
            .filter(|(_, c, t, _, three)| sees(c, *three) && primary.is_some() && window(t) == primary)
            .max_by_key(|(e, c, ..)| (c.order, *e))?,
    };
    let rect = camera.physical_viewport_rect().filter(|r| !r.is_empty())?;
    let logical = camera.target_scaling_factor().filter(|s| *s > 0.0)?;
    let scale = logical * zoom;
    (scale.is_finite() && scale > 0.0).then_some(Place {
        camera: entity,
        camera_order: camera.order,
        window: window(target),
        rect,
        logical,
        scale,
        standing: None,
    })
}

/// The document of `html`, with emoji to draw.
#[cfg_attr(not(feature = "emoji"), allow(unused_mut))]
pub(crate) fn document(name: &str, html: &str, cooked: Option<&Arc<Cooked>>) -> Document {
    let mut doc = Document::from_cooked(name, html, cooked);
    #[cfg(feature = "emoji")]
    ruin_emoji::add_to(&mut doc);
    doc
}
