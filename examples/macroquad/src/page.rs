//! Pages: a document over the screen, or a part of it.

use std::sync::atomic::{AtomicU64, Ordering};

use macroquad::Error;
use macroquad::camera::{pop_camera_state, push_camera_state, set_default_camera};
use macroquad::color::WHITE;
use macroquad::input::is_mouse_button_down;
use macroquad::logging::warn;
use macroquad::math::{Rect, Vec2, vec2};
use macroquad::miniquad::window::{dpi_scale, screen_size};
use macroquad::texture::{DrawTextureParams, Texture2D, draw_texture_ex};
use macroquad::time::get_time;
use ruin::{Change, Document, EventCursor, MediaInput, MediaResolution, NodeId, Takes, User, Viewport};

use crate::event::{self, RuinEvent};
use crate::input::{self, Feed, Left, PageInput, Router};
use crate::inspect::Inspector;
use crate::load::{self, Watch};
use crate::paint::{self, Gpu, Painter};
use crate::window::{Asked, SystemClipboard};

/// A page of HTML and CSS over the screen, or a part of it.
///
/// Each frame, call [`RuinPage::update`] before the game looks at its input, and [`RuinPage::draw`] once the game has
/// drawn what's under the page.
pub struct RuinPage {
    /// The page's zoom: CSS pixels to macroquad's logical pixels. The page is laid out in its area divided by it. The
    /// screen's own scale is applied besides, when `Conf::high_dpi` is on.
    pub zoom: f32,
    /// Whether it's drawn and takes input. A hidden page keeps its state, and its clock stands still.
    pub visible: bool,
    /// Which input it's given.
    pub input: PageInput,
    /// The part of the screen it covers, in macroquad's logical pixels: all of it, for `None`.
    pub area: Option<Rect>,
    doc: Document,
    /// The events the game has had, and those it hasn't yet.
    cursor: EventCursor,
    events: Vec<RuinEvent>,
    feed: Feed,
    router: Router,
    painter: Painter<Gpu>,
    inspector: Inspector,
    /// Which of the game's pages it is.
    id: PageId,
    asked: Asked,
    /// Where it was drawn last: what input positions are on.
    place: Option<Place>,
    /// Its clock, which runs while it's visible, and macroquad's when it was last looked at.
    time: f64,
    seen: Option<f64>,
    watch: Option<Watch>,
    reloaded: bool,
}

/// The number of a page, different for each.
struct PageId(u64);

impl Default for PageId {
    fn default() -> PageId {
        static MADE: AtomicU64 = AtomicU64::new(0);
        PageId(MADE.fetch_add(1, Ordering::Relaxed))
    }
}

impl Drop for PageId {
    fn drop(&mut self) {
        input::forget(self.0);
    }
}

/// Where a page is, in the window's physical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Place {
    pub at: Vec2,
    pub size: (u32, u32),
    /// Physical pixels to a logical one, and to a CSS one.
    pub dpi: f32,
    pub scale: f32,
}

impl Place {
    /// `area` of a window of `screen` physical pixels, on whole pixels. `None` when there's nothing of it.
    pub fn new(area: Option<Rect>, screen: (f32, f32), dpi: f32, zoom: f32) -> Option<Place> {
        let scale = dpi * zoom;
        let (from, to) = match area {
            Some(r) => (vec2(r.x, r.y) * dpi, vec2(r.x + r.w, r.y + r.h) * dpi),
            None => (Vec2::ZERO, vec2(screen.0, screen.1)),
        };
        let (from, to) = (from.round(), to.round());
        // macroquad's textures are at most this big each way.
        let size = (to - from).min(Vec2::splat(f32::from(u16::MAX)));
        let shows = from.is_finite() && size.x >= 1.0 && size.y >= 1.0 && scale.is_finite() && scale > 0.0;
        shows.then_some(Place {
            at: from,
            size: (size.x as u32, size.y as u32),
            dpi,
            scale,
        })
    }

    /// A point of the window in the page's CSS pixels.
    pub fn on_page(&self, at: Vec2) -> Vec2 {
        (at - self.at) / self.scale
    }

    /// A point of the page, in CSS pixels, in the window.
    pub fn in_window(&self, at: Vec2) -> Vec2 {
        at * self.scale + self.at
    }

    /// Whether a point of the window is on the page.
    pub fn contains(&self, at: Vec2) -> bool {
        let at = at - self.at;
        at.x >= 0.0 && at.y >= 0.0 && at.x < self.size.0 as f32 && at.y < self.size.1 as f32
    }
}

impl RuinPage {
    /// The page in a file, with the style sheets, images, animations and fonts it links to, from beside it. They're
    /// read as macroquad's `load_file` reads any: from the disk, a phone app's assets, or the web. What's wrong with
    /// the page is logged.
    ///
    /// In a debug build on a computer, the page is made again when its HTML or a style sheet changes, and keeps what
    /// the player did on it. See [`RuinPage::reloaded`].
    pub async fn load(path: &str) -> Result<RuinPage, Error> {
        let (doc, watch) = load::open(path).await?;
        let mut page = RuinPage::from_document(doc);
        page.watch = load::LIVE.then_some(watch);
        Ok(page)
    }

    /// A page from HTML the game has, `include_str!`'s say. `name` is what its diagnostics call it.
    pub fn from_html(name: &str, html: &str) -> RuinPage {
        let doc = load::document(name, html);
        load::report(&doc);
        RuinPage::from_document(doc)
    }

    /// A page of a document made some other way.
    pub fn from_document(doc: Document) -> RuinPage {
        RuinPage {
            zoom: 1.0,
            visible: true,
            input: PageInput::default(),
            area: None,
            doc: prepare(doc),
            cursor: EventCursor::default(),
            events: Vec::new(),
            feed: Feed::default(),
            router: Router::new(),
            painter: Painter::new(Gpu::default()),
            inspector: Inspector::default(),
            id: PageId::default(),
            asked: Asked::default(),
            place: None,
            time: 0.0,
            seen: None,
            watch: None,
            reloaded: false,
        }
    }

    pub fn with_zoom(mut self, zoom: f32) -> RuinPage {
        self.zoom = zoom;
        self
    }

    pub fn with_input(mut self, input: PageInput) -> RuinPage {
        self.input = input;
        self
    }

    /// Keeps `takes` of its input from what's behind it, the game and the pages updated after it: what's on something it shows
    /// ([`Takes::Shown`], the default), all of it, as a window does ([`Takes::Everywhere`]), or nothing, for a page that only
    /// watches ([`Takes::Nothing`]).
    pub fn with_takes(mut self, takes: Takes) -> RuinPage {
        self.doc.set_takes(takes);
        self
    }

    /// Covers `area` of the screen, in logical pixels, rather than all of it.
    pub fn with_area(mut self, area: Rect) -> RuinPage {
        self.area = Some(area);
        self
    }

    /// Gives the page the player's input since the last call, and returns what they did to it. Call it every frame,
    /// before the game looks at its own input, for hidden pages too: macroquad keeps each page's input until then.
    ///
    /// With several pages, update the one in front first, and draw it last: each has what those before it left.
    pub fn update(&mut self) -> Vec<RuinEvent> {
        let now = get_time();
        let passed = self.seen.replace(now).map_or(0.0, |seen| now - seen);
        self.reload(now);
        let elsewhere = self.inspector.begin();
        let events = self.feed.read();
        let mut left = Left::begin(self.id.0, &mut self.doc, events.len());
        match self.place.filter(|_| self.visible) {
            Some(place) => {
                self.time += passed.max(0.0);
                let page = (&mut self.doc, place, &mut self.inspector);
                let takes = (self.input, elsewhere);
                self.router
                    .route(page, takes, self.time, (events, &mut left), is_mouse_button_down);
                let over = self.router.over().then(|| self.doc.cursor(User::FIRST));
                let typed_in = self.inspector.document().filter(|_| self.inspector.has_keyboard());
                self.asked
                    .sync(typed_in.unwrap_or(&self.doc), place, self.inspector.cursor().or(over));
            }
            None => {
                self.router.blur(&mut self.doc);
                self.inspector.blur(&mut self.doc);
                self.asked.put_back();
            }
        }
        left.end(self.id.0, &self.doc, self.visible, events);
        self.inspector.end();
        event::read(&self.doc, &mut self.cursor, &mut self.events);
        std::mem::take(&mut self.events)
    }

    /// Draws the page over what's been drawn so far, whatever the camera. Changes the game made to it this frame show.
    ///
    /// A material or a scissor rectangle the game set is used for it too, so put those back first.
    pub fn draw(&mut self) {
        let Some(texture) = self.texture() else { return };
        let Some(place) = self.place else { return };
        #[cfg(feature = "inspector")]
        {
            self.inspector.shown = true;
        }
        let panel = self.inspector.texture(&mut self.doc, place);
        self.inspector.end();
        let (at, size) = (place.at / place.dpi, vec2(place.size.0 as f32, place.size.1 as f32));
        push_camera_state();
        set_default_camera();
        for texture in std::iter::once(texture).chain(panel) {
            draw_texture_ex(
                &texture,
                at.x,
                at.y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(size / place.dpi),
                    ..Default::default()
                },
            );
        }
        pop_camera_state();
    }

    /// Opens Ruin's inspector over the page, or closes it: for a debug menu, say, or where there's no keyboard.
    /// Ctrl+Shift+W (Alt+Shift+W on the web) does it for the page under the mouse. [`RuinPage::draw`] draws it.
    #[cfg(feature = "inspector")]
    pub fn show_inspector(&mut self, open: bool) {
        self.inspector.over.set_open(&mut self.doc, open);
        self.inspector.end();
    }

    /// Whether Ruin's inspector is open over the page.
    #[cfg(feature = "inspector")]
    pub fn inspector_shown(&self) -> bool {
        self.inspector.over.is_open()
    }

    /// The page as it is now, in a texture as big as its [`area`](RuinPage::area) on the screen: for the game to draw
    /// itself, on something in its world say, instead of calling [`RuinPage::draw`]. `None` while it's hidden.
    ///
    /// The texture is the page's: draw with it this frame, and ask again the next. The mouse is taken to be on the
    /// screen's `area` whatever the game draws; for a page somewhere else, set [`PageInput::NONE`] and give
    /// [`RuinPage::doc_mut`] input with positions of the game's own.
    pub fn texture(&mut self) -> Option<Texture2D> {
        paint::delete_gone();
        let place = Place::new(self.area, screen_size(), dpi_scale(), self.zoom).filter(|_| self.visible);
        self.place = place;
        let place = place?;
        // What the game's own code raised since `update`: the document's update starts the next frame's list.
        event::read(&self.doc, &mut self.cursor, &mut self.events);
        if let Some(resolution) = MediaResolution::dppx(place.scale) {
            self.doc.set_media_resolution(resolution);
        }
        self.doc.set_time(self.time);
        let damage = self.doc.update(Viewport {
            width: place.size.0 as f32 / place.scale,
            height: place.size.1 as f32 / place.scale,
            auto_height: false,
        });
        #[cfg(feature = "inspector")]
        {
            self.inspector.changed |= damage != ruin::Damage::None;
        }
        self.painter.paint(&mut self.doc, damage, place.scale, place.size);
        self.painter.target.texture()
    }

    /// Whether the mouse or a touch is the page's this frame, and not the game's: it's on one of the page's elements,
    /// or dragging one. A drag that began in the game stays the game's over the page, until it's let go.
    pub fn wants_pointer(&self) -> bool {
        self.visible && (self.router.has_pointer() || self.inspector.has_pointer())
    }

    /// Whether the keyboard is the page's this frame: the player is typing in one of its fields, or it took a key.
    pub fn wants_keyboard(&self) -> bool {
        self.visible && (self.router.has_keys() || input::typing(&self.doc) || self.inspector.has_keyboard())
    }

    /// Whether the last [`RuinPage::update`] made the page again, as its files changed. What the game set on it is to
    /// be set again, and [`NodeId`]s of before mean nothing in it.
    pub fn reloaded(&self) -> bool {
        self.reloaded
    }

    /// Takes the page down, and puts the mouse cursor back if it's the page's. A page that's only dropped leaves the
    /// cursor as it is.
    pub fn close(mut self) {
        self.asked.put_back();
        drop(self);
        paint::delete_gone();
    }

    /// The document, to read.
    pub fn doc(&self) -> &Document {
        &self.doc
    }

    /// The document, to change. What's changed shows at the next [`RuinPage::draw`].
    pub fn doc_mut(&mut self) -> &mut Document {
        &mut self.doc
    }

    /// Sets the text of the element with `id`. Returns whether there is one.
    pub fn set_text(&mut self, id: &str, text: &str) -> bool {
        self.with_element(id, |doc, node| {
            doc.set_text(node, text);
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

    fn with_element(&mut self, id: &str, change: impl FnOnce(&mut Document, NodeId)) -> bool {
        let Some(node) = self.doc.element_by_id(id) else {
            return false;
        };
        change(&mut self.doc, node);
        true
    }

    /// Makes the page again if its files changed.
    fn reload(&mut self, now: f64) {
        let doc = self.watch.as_mut().and_then(|w| w.changed(now));
        self.reloaded = doc.is_some();
        if let Some(mut doc) = doc {
            // What the old one has yet to tell, before it goes.
            event::read(&self.doc, &mut self.cursor, &mut self.events);
            doc.keep_state_from(&self.doc);
            doc.set_takes(self.doc.takes());
            self.router.blur(&mut self.doc);
            let mut doc = prepare(doc);
            self.inspector.replace_page(&self.doc, &mut doc);
            self.doc = doc;
            self.cursor = EventCursor::default();
            self.painter.forget();
            // Nothing of it is laid out yet: input waits for the next drawing.
            self.place = None;
        }
    }
}

/// Sets a document up as a page.
fn prepare(mut doc: Document) -> Document {
    doc.set_event_log(true);
    doc.set_clipboard(Some(Box::new(SystemClipboard)));
    if doc.media_input() == MediaInput::default() {
        doc.set_media_input(input::media(cfg!(any(target_os = "android", target_os = "ios"))));
    }
    doc
}
