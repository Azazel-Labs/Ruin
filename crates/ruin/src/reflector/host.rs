//! The inspector for a host that draws Ruin itself: a game engine, a browser, an app with a renderer of its own.
//!
//! [`InspectorPanel::follow`] is what such a host does each frame, whatever draws its panel. [`PageInspector`] is the
//! whole of it over one page, as [`crate::render::PerfOverlay`] is the perf overlay: the host gives it the page's
//! input first and the page's frame after, and draws its document over the page as it draws the page.

use crate::Change;
use crate::document::{Document, Input, KeyEvent, Modifiers, NodeId, RenderNote, User};
use crate::paint::DisplayList;
use crate::reflector::{InspectorInput, InspectorOverlay, InspectorPanel, InspectorRoute, PageUpdate};
use crate::render::capture::FrameCapture;
use crate::render::{CostCounter, RenderCore};

/// A page's frame, as the host drew it or is about to: what the inspector is told after each update of the page.
#[derive(Clone, Copy)]
pub struct PageFrame<'a> {
    /// Whether the update changed anything: its damage wasn't [`crate::document::Damage::None`].
    pub changed: bool,
    /// Device pixels per CSS pixel.
    pub scale: f32,
    /// How far the host scrolls the whole page itself, in CSS pixels: 0 when the page does its own scrolling.
    pub scroll: f32,
    /// The core that has this frame and the list it has it from, in device pixels, when they're at hand. Without
    /// them (the page is drawn on the CPU, or on another thread) the costs are counted as a GPU would draw the frame
    /// afresh.
    pub drawn: Option<(&'a RenderCore, &'a DisplayList)>,
}

impl PageFrame<'_> {
    /// A frame at `scale` device pixels per CSS pixel, that an update changed, of a page that does its own scrolling,
    /// with no core at hand.
    pub fn new(scale: f32) -> Self {
        PageFrame {
            changed: true,
            scale,
            scroll: 0.0,
            drawn: None,
        }
    }

    /// Whether the update changed anything: `damage != Damage::None`.
    pub fn with_changed(self, changed: bool) -> Self {
        PageFrame { changed, ..self }
    }
}

impl InspectorPanel {
    /// Brings the panel up to date with `page` after its update, before `overlay`'s own: [`InspectorPanel::sync`],
    /// and what the Cost and Draw sections ask for, so they work wherever this is called. The costs are counted while
    /// they're shown, a few times a second, and a recorded frame's when it's gone to; for Capture frame, the page's next
    /// update records what it touched, and the frame it makes is captured.
    ///
    /// A core that has the frame says what it did with it first ([`Document::note_render`]); one on another thread
    /// says so later, with [`InspectorPanel::note_render`]. The host then asks for what only it can do:
    /// [`InspectorPanel::take_close_request`] and [`InspectorPanel::take_open_request`].
    pub fn follow(&mut self, overlay: &mut Document, page: &mut Document, frame: PageFrame<'_>) {
        self.reflector.record_frame(page);
        if self.costs_wanted(page) {
            let costs = match frame.drawn {
                Some((core, list)) => Some(core.costs(list)),
                None => self.counter.count(page, frame.scale),
            };
            if let Some(costs) = costs {
                self.show_costs(page, &costs, frame.drawn.is_some());
            }
        } else if !self.reflector.may_want_costs() {
            self.counter = CostCounter::default();
        }
        self.sync(overlay, page, PageUpdate::when(frame.changed), frame.scroll);
        if self.reflector.follow_draw(page, frame.scale) {
            self.reflector.update(overlay);
        }
        if std::mem::take(&mut self.capturing) {
            if let Some(capture) = FrameCapture::current(page, frame.scale) {
                self.show_capture(capture);
            }
        } else if self.take_capture_request() {
            page.record_update_detail();
            self.capturing = true;
        }
    }

    /// Adds what a renderer on another thread did with `page`'s update `frame`
    /// ([`FrameRecord::frame`](crate::document::FrameRecord::frame)), which it says a frame or so later: the page's
    /// history has it, the Cost section says why the frame was built again, and a capture of it what the renderer did.
    /// Returns whether the panel has something new to show.
    pub fn note_render(&mut self, page: &mut Document, frame: u64, note: RenderNote) -> bool {
        page.note_render_of(frame, note)
            .is_some_and(|note| self.reflector.note_render(page, frame, note))
    }

    /// Watches `page`, which took the place of `old`: what was picked is picked again, and the outline's closed rows stay
    /// closed, where `page` has an element of the same kind in the same place.
    pub fn replace_page(&mut self, old: Option<&Document>, page: &mut Document) {
        // The old page's ids name nothing in the new one.
        let to = |node| find(page, &place(old?, node)?);
        self.revealed = self.revealed.and_then(to);
        self.reflector.carry_over(to);
        let picked = self.selected();
        self.observe(page);
        self.select(picked);
        self.capturing = false;
    }
}

/// The inspector over one page, for a host that draws Ruin itself: closed, or open in a document of its own that the
/// host draws over the page.
///
/// ```
/// # #[cfg(feature = "reflector")] {
/// use ruin::reflector::{PageFrame, PageInspector};
/// use ruin::{Damage, Document, KeyEvent, Input, Modifiers, User, Viewport};
///
/// let mut page = Document::from_html("hud.html", "<button>Play</button>");
/// let mut inspector = PageInspector::default();
/// let viewport = Viewport { width: 800.0, height: 600.0, auto_height: false };
///
/// // Input goes to it first: Ctrl+Shift+W opens it.
/// let key = KeyEvent::down("W", "KeyW").with_mods(Modifiers::SHIFT | Modifiers::CTRL);
/// if !inspector.input(&mut page, Input::Key(key)) {
///     page.input(User::FIRST, Input::Key(key));
/// }
///
/// // Each frame, after the page's update.
/// let damage = page.update(viewport);
/// inspector.follow(&mut page, PageFrame::new(1.0).with_changed(damage != Damage::None));
/// page.give_back_damage(damage);
/// if let Some(overlay) = inspector.document_mut() {
///     let damage = overlay.update(viewport); // Draw its frame over the page's.
///     overlay.give_back_damage(damage);
/// }
/// assert!(inspector.is_open());
/// # }
/// ```
///
/// It takes the page's input and is laid out as the page is, at the same size and scale.
#[derive(Default)]
pub struct PageInspector {
    input: InspectorInput,
    open: Option<Box<Open>>,
    generation: u64,
}

struct Open {
    doc: Document,
    panel: InspectorPanel,
}

impl PageInspector {
    /// Whether it's open.
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Opens it over `page`, or closes it, as Ctrl+Shift+W does: for a game's own debug menu, or where there's no
    /// keyboard.
    pub fn set_open(&mut self, page: &mut Document, open: bool) -> Change {
        let change = Change::when(open != self.is_open());
        if change.changed() {
            // What the page had of the keyboard and the pointer is let go.
            page.input(User::FIRST, Input::Blur);
            self.toggle(page);
        }
        change
    }

    fn toggle(&mut self, page: &mut Document) {
        self.open = match self.open.take() {
            Some(_) => None,
            None => {
                let (doc, panel) = InspectorPanel::create(page);
                self.generation += 1;
                Some(Box::new(Open { doc, panel }))
            }
        };
    }

    /// Gives the inspector first look at `input` of user 1, in `page`'s CSS pixels. Returns whether it took it: the
    /// page isn't given what it took.
    ///
    /// Ctrl+Shift+W opens and closes it. A browser keeps that for itself, so on the web Alt+Shift+W does too.
    pub fn input(&mut self, page: &mut Document, input: Input<'_>) -> bool {
        let input = match input {
            Input::Key(e) if cfg!(target_family = "wasm") && web_shortcut(&e) => {
                Input::Key(e.with_mods(Modifiers::SHIFT | Modifiers::CTRL))
            }
            other => other,
        };
        let overlay = self.open.as_mut().map(|o| InspectorOverlay {
            document: &mut o.doc,
            panel: &mut o.panel,
        });
        match self.input.route(page, overlay, input) {
            InspectorRoute::Page => false,
            InspectorRoute::Consumed => true,
            InspectorRoute::Toggle => {
                self.toggle(page);
                true
            }
        }
    }

    /// Whether `key` is the one that opens and closes it: a host with several pages chooses which one it goes to.
    pub fn is_shortcut(key: &KeyEvent<'_>) -> bool {
        let m = key.mods;
        let w = key.code == "KeyW" || key.key.eq_ignore_ascii_case("w");
        let chord = w && m.ctrl && m.shift && !m.alt && !m.meta && !m.alt_graph;
        chord || (cfg!(target_family = "wasm") && web_shortcut(key))
    }

    /// Whether it has something to do with input at all: it's open, or a key that closed it is still down. A host
    /// that doesn't give its page all input gives the inspector all of it while this is true.
    pub fn wants_input(&self) -> bool {
        self.is_open() || self.input.holds_keys()
    }

    /// Whether the pointer is the inspector's: over the panel, picking on the page, or held since a press there.
    pub fn has_pointer(&self) -> bool {
        self.open
            .as_ref()
            .is_some_and(|o| o.panel.picking() || self.input.captures_pointer())
    }

    /// Whether a pointer that went down is still down, wherever it is now: its moves and its release go to the
    /// inspector even off the page.
    pub fn holds_pointer(&self) -> bool {
        self.input.holds_pointer()
    }

    /// Whether what's typed goes to the panel.
    pub fn has_keyboard(&self) -> bool {
        self.is_open() && self.input.captures_keyboard()
    }

    /// The panel's pointer cursor, as CSS names it, while the pointer is over the panel.
    pub fn cursor(&self) -> Option<&str> {
        let open = self.open.as_ref()?;
        self.input.captures_pointer().then(|| open.doc.cursor(User::FIRST))
    }

    /// After `page`'s update, and before the panel's document's own: see [`InspectorPanel::follow`]. The panel's Close
    /// button closes it here.
    pub fn follow(&mut self, page: &mut Document, frame: PageFrame<'_>) {
        let Some(open) = &mut self.open else { return };
        open.doc.set_time(page.time());
        open.panel.follow(&mut open.doc, page, frame);
        if open.panel.take_close_request() {
            self.set_open(page, false);
        }
    }

    /// What a renderer on another thread did with `page`'s update `frame`: see [`InspectorPanel::note_render`].
    pub fn note_render(&mut self, page: &mut Document, frame: u64, note: RenderNote) -> bool {
        self.open
            .as_mut()
            .is_some_and(|o| o.panel.note_render(page, frame, note))
    }

    /// `page` took the place of `old`, whose files changed say: see [`InspectorPanel::replace_page`].
    pub fn replace_page(&mut self, old: Option<&Document>, page: &mut Document) {
        if let Some(open) = &mut self.open {
            open.panel.replace_page(old, page);
        }
    }

    /// The open panel's document, which the host updates at the page's size and draws over the page: `None` while
    /// it's closed.
    pub fn document_mut(&mut self) -> Option<&mut Document> {
        self.open.as_mut().map(|o| &mut o.doc)
    }

    /// The open panel's document, to read.
    pub fn document(&self) -> Option<&Document> {
        self.open.as_ref().map(|o| &o.doc)
    }

    /// Which opening it is: when it changes, the document is another one, and a renderer that keeps the last one's
    /// frame starts afresh.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// The open panel, for what it asks of the host ([`InspectorPanel::take_open_request`]) and to drive it from code.
    pub fn panel_mut(&mut self) -> Option<&mut InspectorPanel> {
        self.open.as_mut().map(|o| &mut o.panel)
    }

    /// The open panel, to read.
    pub fn panel(&self) -> Option<&InspectorPanel> {
        self.open.as_ref().map(|o| &o.panel)
    }
}

/// Whether `e` is Alt+Shift+W, the inspector's key in a browser: Ctrl+Shift+W closes the browser's window, and the page
/// never hears of it.
fn web_shortcut(e: &KeyEvent<'_>) -> bool {
    let m = e.mods;
    (e.code == "KeyW" || e.key.eq_ignore_ascii_case("w")) && m.alt && m.shift && !m.ctrl && !m.meta && !m.alt_graph
}

/// Where element `node` is in `doc`: its tag, and its index among its parent's elements at each level down from the
/// root.
fn place(doc: &Document, node: NodeId) -> Option<(String, Vec<usize>)> {
    let tree = doc.tree();
    let tag = doc.atoms().name(tree.element(node)?.tag).to_owned();
    let mut path = Vec::new();
    let mut n = node;
    while let Some(parent) = tree.get(n).and_then(|x| x.parent()) {
        let i = tree
            .children(parent)
            .filter(|&c| tree.element(c).is_some())
            .position(|c| c == n)?;
        path.push(i);
        n = parent;
    }
    path.reverse();
    Some((tag, path))
}

/// The element at `place` in `doc`, if it has the same tag there.
fn find(doc: &Document, (tag, path): &(String, Vec<usize>)) -> Option<NodeId> {
    let tree = doc.tree();
    let mut n = tree.root();
    for &i in path {
        n = tree.children(n).filter(|&c| tree.element(c).is_some()).nth(i)?;
    }
    (doc.atoms().name(tree.element(n)?.tag) == tag).then_some(n)
}

#[cfg(test)]
mod tests;
