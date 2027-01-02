//! The inspector in the browser: the reflector's own panel ([`InspectorPanel`]), the one `ruin view` and
//! `ruin record` open with Ctrl+Shift+W, in a document of its own that Ruin draws into a second canvas laid over
//! the visible part of the page's. Input goes to it or to the page through the routing every host shares
//! ([`InspectorInput`]), so the shortcut, Escape, picking and the panel's own pointer and keys work as they do
//! natively. The page's canvas is as tall as the page and the browser scrolls it; the overlay stays over the pane,
//! told how far the pane is scrolled ([`crate::protocol::Message::Scroll`]) to pick and outline in the page.
//!
//! The browser keeps Ctrl+Shift+W for itself on Windows and Linux (it closes the window, and the page never sees
//! the key), so Alt+Shift+W opens the inspector too, here alone; the playground's toolbar has a button for it.
//!
//! The perf overlay ([`PerfOverlay`]) shows in the same canvas, under the inspector's panel: the page's last
//! frames, the costliest elements and why the page was last built again, as a game shows it in its own window.

use ruin::reflector::{InspectorInput, InspectorOverlay, InspectorPanel, InspectorRoute, PageFrame, PageUpdate};
use ruin::render::{CostSource, PerfOverlay, RenderCore};
use ruin::{Change, Modifiers};
use ruin::{CodeSite, Damage, DisplayList, Document, Input, KeyEvent, ScaledList, User, Viewport};

use crate::Pane;

/// Why a message that asks for it opens nothing: it's here (`no_inspector.rs` is the build without it).
pub(crate) const MISSING: Option<&str> = None;

/// The inspector of the page a session shows: closed, or open over it.
#[derive(Default)]
pub struct Inspector {
    input: InspectorInput,
    open: Option<Open>,
    /// How far the pane is scrolled, in CSS pixels: where the overlay's top left is on the page.
    scroll: (f32, f32),
    /// The last code site the panel asked to open, for the page to show: a browser opens no editor.
    opened: Option<CodeSite>,
    /// Whether the inspector opened or closed since the page was last told.
    toggled: bool,
    /// What the panel last copied that the page was told of.
    copied: String,
    /// The perf overlay, its document's generation last drawn, and its CPU drawing.
    pub perf: PerfOverlay,
    perf_drawn: Option<u64>,
    perf_cpu: CpuLayer,
}

/// An overlay's document drawn on the CPU, see-through where it draws nothing, and the list it drew last.
#[derive(Default)]
pub struct CpuLayer {
    cpu: ruin::paint::cpu::Renderer,
    list: ScaledList,
}

/// The open inspector: its document and panel, and what it was drawn on the CPU as last.
pub struct Open {
    pub doc: Document,
    panel: InspectorPanel,
    cpu: CpuLayer,
    /// Whether the overlay's renderer has to start afresh: it was just opened.
    pub fresh: bool,
}

/// What routing one input did.
pub enum Routed {
    /// The page takes it.
    Page,
    /// The inspector took it (or opened or closed for it).
    Inspector,
}

impl Inspector {
    /// Whether it's open.
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// The open inspector.
    pub fn open(&self) -> Option<&Open> {
        self.open.as_ref()
    }

    pub fn open_mut(&mut self) -> Option<&mut Open> {
        self.open.as_mut()
    }

    /// Where the pane is scrolled to.
    pub fn set_scroll(&mut self, x: f32, y: f32) -> Change {
        self.input.set_page_offset(x, y);
        Change::set(&mut self.scroll, (x, y))
    }

    /// Opens it over `page` (`true`) or closes it, as the toolbar's button does.
    pub fn set_open(&mut self, page: &mut Document, open: bool) -> Change {
        let change = Change::when(open != self.open.is_some());
        if change.changed() {
            self.toggle(page);
        }
        change
    }

    /// Records `page`'s frames to say what to change in them, opening it for that, or stops, as the toolbar's button
    /// does.
    pub(crate) fn record(&mut self, page: &mut Document, on: bool) {
        if on {
            self.set_open(page, true);
        }
        if let Some(open) = &mut self.open {
            match on {
                true => open.panel.record_to_fix(),
                false => open.panel.stop_recording_to_fix(),
            }
        }
    }

    /// Whether the panel records the page's frames.
    pub fn is_recording(&self) -> bool {
        self.open.as_ref().is_some_and(|o| o.panel.recorder().is_recording())
    }

    /// Whether the panel needs another frame, though the page may be at rest.
    pub fn is_animating(&self) -> bool {
        let moves = |o: &Open| o.doc.is_animating() || o.panel.wants_frame();
        self.open.as_ref().is_some_and(moves)
    }

    fn toggle(&mut self, page: &mut Document) {
        // What the page had of the keyboard and the pointer is let go: the panel or the page takes them afresh.
        page.input(User::FIRST, Input::Blur);
        self.open = match self.open.take() {
            Some(_) => None,
            None => {
                let (doc, mut panel) = InspectorPanel::create(page);
                // A browser has no files to write: the page downloads what's saved.
                panel.set_saves_to_host(true);
                self.copied = doc.copied().to_string();
                Some(Open {
                    doc,
                    panel,
                    cpu: CpuLayer::default(),
                    fresh: true,
                })
            }
        };
        self.toggled = true;
    }

    /// Whether it opened or closed since this was last asked.
    pub fn take_toggled(&mut self) -> bool {
        std::mem::take(&mut self.toggled)
    }

    /// The code site the panel asked to open since this was last asked.
    pub fn take_opened(&mut self) -> Option<CodeSite> {
        self.opened.take()
    }

    /// What the panel's and the perf overlay's Save buttons saved since this was last asked, for the page to download.
    pub fn take_saves(&mut self) -> Vec<ruin::render::SavedCapture> {
        let panel = self
            .open
            .iter_mut()
            .flat_map(|o| std::iter::from_fn(|| o.panel.take_save()));
        let mut saves: Vec<_> = panel.collect();
        saves.extend(std::iter::from_fn(|| self.perf.take_save()));
        saves
    }

    /// Routes `input`, in page pixels, of user 1 between the panel and `page`, opening or closing the inspector
    /// for its shortcut. With [`Routed::Page`] the caller hands `input` to the page.
    pub fn route(&mut self, page: &mut Document, input: Input<'_>) -> Routed {
        // The perf overlay under the panel has the pointer over it, when it's shown.
        if self.perf.takes_input() && self.perf.input(on_overlay(input, self.scroll)) {
            return Routed::Inspector;
        }
        let input = match input {
            // Alt+Shift+W is the web's own key for it: the routing knows Ctrl+Shift+W.
            Input::Key(e) if web_shortcut(&e) => Input::Key(e.with_mods(Modifiers::SHIFT | Modifiers::CTRL)),
            other => other,
        };
        let overlay = self.open.as_mut().map(|o| InspectorOverlay {
            document: &mut o.doc,
            panel: &mut o.panel,
        });
        match self.input.route(page, overlay, on_overlay(input, self.scroll)) {
            InspectorRoute::Page => Routed::Page,
            InspectorRoute::Consumed => Routed::Inspector,
            InspectorRoute::Toggle => {
                self.toggle(page);
                Routed::Inspector
            }
        }
    }

    /// Shows the perf overlay (`true`) or hides it, as the toolbar's button does.
    pub fn set_perf(&mut self, on: bool) -> Change {
        let change = Change::when(on != self.perf.is_shown());
        if change.changed() {
            self.perf.set_saves_to_host(true);
            self.perf.set_shown(on);
        }
        change
    }

    /// A page was loaded afresh: a shown perf overlay starts over on it.
    fn restart_perf(&mut self) {
        if self.perf.is_shown() {
            self.perf.set_shown(false);
            self.perf.set_shown(true);
        }
    }

    /// Brings the shown perf overlay up to date with `page` after its update, laid out over the pane, and returns
    /// what changed in its display list, and whether it's a new document, to draw afresh; `None` while it's
    /// hidden. `drawn` is as for [`Inspector::update`]: the costs are the GPU's own where there's one.
    pub fn update_perf(
        &mut self,
        page: &mut Document,
        pane: Pane,
        drawn: Option<(&RenderCore, &DisplayList)>,
    ) -> Option<(Damage, bool)> {
        if !self.perf.is_shown() {
            self.perf_drawn = None;
            return None;
        }
        let costs = match drawn {
            Some((core, list)) => self.perf.wants_costs(page).then(|| core.costs(list)),
            None => self.perf.count_costs(page, pane.scale),
        };
        self.perf.sync(page, costs.as_ref(), CostSource::when(drawn.is_some()));
        let generation = self.perf.generation();
        let fresh = self.perf_drawn != Some(generation);
        self.perf_drawn = Some(generation);
        let doc = self.perf.document_mut()?;
        Some((doc.update(overlay_viewport(pane)), fresh))
    }

    /// The shown perf overlay's document and the open inspector, to draw one over the other.
    pub fn overlays_mut(&mut self) -> (Option<&mut Document>, Option<&mut Open>) {
        (self.perf.document_mut(), self.open.as_mut())
    }

    /// The shown perf overlay's document, and what draws it on the CPU.
    pub fn perf_on_cpu(&mut self) -> Option<(&mut Document, &mut CpuLayer)> {
        Some((self.perf.document_mut()?, &mut self.perf_cpu))
    }

    /// Whether the panel's Pick is on: a click on the page picks what's there.
    pub fn picking(&self) -> bool {
        self.open.as_ref().is_some_and(|o| o.panel.picking())
    }

    /// What the panel copied (its filter's text) since this was last asked, for the browser's clipboard.
    pub fn take_copied(&mut self) -> Option<String> {
        let copied = self.open.as_ref()?.doc.copied();
        if copied == self.copied {
            return None;
        }
        self.copied = copied.to_string();
        Some(self.copied.clone())
    }

    /// Whether the panel has the keyboard.
    pub fn captures_keyboard(&self) -> bool {
        self.open.is_some() && self.input.captures_keyboard()
    }

    /// The pointer's cursor over the panel, when the panel has the pointer.
    pub fn cursor(&self) -> Option<&str> {
        let open = self.open.as_ref()?;
        self.input.captures_pointer().then(|| open.doc.cursor(User::FIRST))
    }

    /// The page was loaded afresh (its markup edited): the panel watches the new one, with the element picked in
    /// the old one picked again where the new one has an element of the same kind in the same place.
    pub fn reload(&mut self, old: Option<&Document>, page: &mut Document) {
        self.restart_perf();
        let Some(open) = &mut self.open else { return };
        open.panel.replace_page(old, page);
    }

    /// Brings the open inspector up to date with `page`, after the page's `update`, laid out over the pane, and
    /// returns what changed in its display list; `None` when it's closed (or the panel's Close button just closed it).
    /// `drawn` is the GPU renderer's core and the list it drew the page's frame from, for the Cost section; without
    /// one (on the CPU) the costs are counted as the GPU would draw the frame afresh.
    pub fn update(
        &mut self,
        page: &mut Document,
        update: PageUpdate,
        pane: Pane,
        drawn: Option<(&RenderCore, &DisplayList)>,
    ) -> Option<Damage> {
        let open = self.open.as_mut()?;
        open.doc.set_time(page.time());
        let frame = PageFrame {
            changed: update == PageUpdate::Changed,
            scale: pane.scale,
            scroll: self.scroll.1,
            drawn,
        };
        open.panel.follow(&mut open.doc, page, frame);
        if let Some(site) = open.panel.take_open_request() {
            self.opened = Some(site);
        }
        if open.panel.take_close_request() {
            self.toggle(page);
            return None;
        }
        Some(open.doc.update(overlay_viewport(pane)))
    }
}

impl Open {
    /// Draws the overlay on the CPU at `canvas`, see-through where the panel isn't: `damage` is what its last
    /// update changed.
    pub fn draw_on_cpu(&mut self, canvas: &crate::Canvas, damage: &Damage) -> Option<&ruin::Image> {
        self.cpu.draw(&mut self.doc, canvas, damage)
    }

    /// Whether the CPU has to draw the overlay again after an update that changed `damage`, at `scale`.
    pub fn cpu_behind(&self, damage: &Damage, scale: f32) -> bool {
        self.cpu.behind(&self.doc, damage, scale)
    }
}

impl CpuLayer {
    /// Draws `doc`'s live frame at `canvas`, see-through where it draws nothing: `damage` is what its last update
    /// changed.
    pub fn draw(&mut self, doc: &mut Document, canvas: &crate::Canvas, damage: &Damage) -> Option<&ruin::Image> {
        let full = matches!(
            self.list.update_for_size(
                &doc.current()?.display_list,
                damage,
                canvas.scale,
                (canvas.width as f32, canvas.height as f32),
            ),
            ruin::ListChange::Full(_)
        );
        let (list, _) = self.list.get().expect("just updated");
        let changed = match damage {
            _ if full => None,
            Damage::None => Some(&[][..]),
            Damage::Paint(ranges) => Some(&ranges[..]),
            Damage::Splice(_) | Damage::Full => None,
        };
        Some(self.cpu.render(list, doc.engine_mut(), changed))
    }

    /// Whether the CPU has to draw `doc` again after an update that changed `damage`, at `scale`.
    pub fn behind(&self, doc: &Document, damage: &Damage, scale: f32) -> bool {
        let Some(frame) = doc.current() else {
            return false;
        };
        let Some((drawn, drawn_scale)) = self.list.get() else {
            return true;
        };
        !matches!(damage, Damage::None)
            || scale != drawn_scale
            || frame.display_list.time != drawn.time && !frame.display_list.animated.is_empty()
    }

    /// Lets go of what it drew: the next drawing is whole.
    pub fn forget(&mut self) {
        self.list.forget();
    }
}

/// The overlay is laid out over the pane as it shows, not as tall as the page.
pub fn overlay_viewport(pane: Pane) -> Viewport {
    Viewport {
        width: pane.width,
        height: pane.height,
        auto_height: false,
    }
}

/// Whether `e` is Alt+Shift+W, the inspector's key in the browser.
fn web_shortcut(e: &KeyEvent<'_>) -> bool {
    let m = e.mods;
    (e.code == "KeyW" || e.key.eq_ignore_ascii_case("w")) && m.alt && m.shift && !m.ctrl && !m.meta && !m.alt_graph
}

/// `input`, in page pixels, where it is on the overlay, which sits over the part of the page the pane shows.
fn on_overlay(input: Input<'_>, (sx, sy): (f32, f32)) -> Input<'_> {
    let at = |mut p: ruin::Pointer| {
        p.x -= sx;
        p.y -= sy;
        p
    };
    match input {
        Input::PointerMove(p) => Input::PointerMove(at(p)),
        Input::PointerDown { pointer, button } => Input::PointerDown {
            pointer: at(pointer),
            button,
        },
        Input::PointerUp { pointer, button } => Input::PointerUp {
            pointer: at(pointer),
            button,
        },
        Input::PointerLeave(p) => Input::PointerLeave(at(p)),
        Input::PointerCancel(p) => Input::PointerCancel(at(p)),
        Input::DragEnter { data, x, y } => Input::DragEnter {
            data,
            x: x - sx,
            y: y - sy,
        },
        Input::DragOver { x, y } => Input::DragOver { x: x - sx, y: y - sy },
        Input::Drop { data, x, y } => Input::Drop {
            data,
            x: x - sx,
            y: y - sy,
        },
        other => other,
    }
}

#[cfg(test)]
mod tests;
