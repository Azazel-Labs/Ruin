//! The perf overlay over the page ([`PerfOverlay`]): the page's thread keeps it with the app's state, records its
//! document into each frame, and the renderer draws it over the page, under the inspector. Also what the overlays
//! share: their documents recorded into a frame, and the window's input routed to them.

use winit::event::MouseScrollDelta;

use super::*;
use crate::document::{FrameDelta, RenderNote};
use crate::render::{FrameCosts, PerfOverlay};

/// An overlay's part of a frame: what changed in its document, whether it's shown, and whether it's a new
/// document, to draw afresh.
#[derive(Default)]
pub(crate) struct OverlayFrame {
    pub(crate) delta: FrameDelta,
    pub(crate) visible: bool,
    pub(crate) fresh: bool,
}

/// The perf overlay, as the page keeps it, and the document and scale it last recorded.
#[derive(Default)]
pub(crate) struct PagePerf {
    pub(crate) overlay: PerfOverlay,
    recorded: Option<(u64, f32)>,
}

impl PagePerf {
    /// The overlay the options ask for: shown or not, with their hotkey.
    pub(crate) fn new(options: &Options) -> PagePerf {
        let mut overlay = PerfOverlay::new();
        if let Err(e) = overlay.set_hotkey(options.perf_overlay_key.as_deref()) {
            eprintln!("perf overlay: {e}");
        }
        overlay.show(options.perf_overlay);
        PagePerf {
            overlay,
            recorded: None,
        }
    }
}

/// Records `doc`, laid out at `view`, into `delta` at `scale`: whole when `full`.
pub(crate) fn record_overlay(doc: &mut Document, view: Viewport, scale: f32, full: bool, delta: &mut FrameDelta) {
    let mut damage = doc.update(view);
    if full {
        doc.give_back_damage(std::mem::replace(&mut damage, Damage::Full));
    }
    doc.record_delta(&damage, scale, delta);
    doc.give_back_damage(damage);
}

impl Page {
    /// After the page's update: the overlay records it (with its costs a few times a second, counted as the GPU
    /// would draw the frame afresh, as the renderer may be on another thread), and its document goes into `out`.
    pub(crate) fn record_perf(&mut self, out: &mut OverlayFrame) {
        let perf = &mut self.app.perf;
        if !perf.overlay.is_shown() {
            perf.recorded = None;
            if out.visible {
                // Recycled frames let go of the overlay's scene.
                *out = OverlayFrame::default();
            }
            return;
        }
        let costs = if perf.overlay.wants_costs(&self.doc) {
            let list = self.doc.current().map(|f| f.display_list.scaled(self.scale));
            list.map(|list| FrameCosts::of_list(&list, self.doc.engine_mut()))
        } else {
            None
        };
        perf.overlay.sync(&self.doc, costs.as_ref(), false);
        let now = (perf.overlay.generation(), self.scale);
        let fresh = perf.recorded.is_none_or(|(g, _)| g != now.0);
        let full = perf.recorded != Some(now);
        perf.recorded = Some(now);
        let view = Viewport {
            width: self.size.0 as f32 / self.scale,
            height: self.size.1 as f32 / self.scale,
            auto_height: false,
        };
        let doc = perf.overlay.document_mut().expect("a shown overlay has its document");
        record_overlay(doc, view, self.scale, full, &mut out.delta);
        out.visible = true;
        out.fresh = fresh;
    }

    /// What the renderer on another thread did with the page's update `frame`.
    pub(crate) fn perf_rendered(&mut self, frame: u64, note: RenderNote) {
        let Some(note) = self.doc.note_render_of(frame, note) else {
            return;
        };
        #[cfg(feature = "remote")]
        self.note_remote(frame, note);
        #[cfg(feature = "inspector")]
        if let Some(inspector) = &mut self.inspector
            && inspector.note_render(&mut self.doc, frame, note)
        {
            self.redraw = true;
        }
        if self.app.perf.overlay.note_render(&self.doc, frame, note) {
            self.redraw = true;
        }
    }

    /// Gives the perf overlay first look at the window's input: its hotkey, and the pointer over it. True when it
    /// took it.
    pub(crate) fn perf_input(&mut self, input: &Input) -> bool {
        if !self.app.perf.overlay.takes_input() {
            return false;
        }
        if let Input::Blur = input {
            self.app.perf.overlay.input(PageInput::Blur);
            return false;
        }
        let (mut cursor, mut last) = (self.cursor, self.last_cursor);
        let route = |page: &mut Page, input: PageInput<'_>| page.app.perf.overlay.input(input);
        let taken = self.through(input, self.scale, (&mut cursor, &mut last), route) == Some(true);
        if taken {
            (self.cursor, self.last_cursor) = (cursor, last);
        }
        taken
    }

    /// Sends a window's `input` through `route` as the page's input, in CSS pixels at `scale` device pixels each:
    /// the pointer (whose place `cursor` keeps, with where it was `last`), touch, the wheel, keys and what they
    /// type, and the input method's. None for the rest.
    pub(crate) fn through(
        &mut self,
        input: &Input,
        scale: f32,
        (cursor, last): (&mut Option<(f32, f32)>, &mut (f32, f32)),
        route: fn(&mut Page, PageInput<'_>) -> bool,
    ) -> Option<bool> {
        let now = self.now();
        let mods = self.modifiers;
        let mods = Modifiers::new(mods.shift_key(), mods.control_key(), mods.alt_key(), mods.super_key());
        Some(match input {
            Input::Cursor(at) => {
                *cursor = *at;
                if let Some(at) = at {
                    *last = *at;
                }
                route(
                    self,
                    match at {
                        Some((x, y)) => PageInput::PointerMove(Pointer::mouse(x / scale, y / scale).at_time(now)),
                        None => PageInput::PointerLeave(Pointer::mouse(0.0, 0.0).at_time(now)),
                    },
                )
            }
            Input::Button { button, down } => {
                let (x, y) = cursor.unwrap_or(*last);
                let pointer = Pointer::mouse(x / scale, y / scale).at_time(now);
                let button = *button;
                route(
                    self,
                    if *down {
                        PageInput::PointerDown { pointer, button }
                    } else {
                        PageInput::PointerUp { pointer, button }
                    },
                )
            }
            Input::Touch { id, phase, at, force } => {
                let mut p = Pointer::touch(*id, at.0 / scale, at.1 / scale).at_time(now);
                if let Some(f) = force {
                    p = p.with_pressure(*f);
                }
                let button = Button::Primary;
                route(
                    self,
                    match phase {
                        TouchPhase::Started => PageInput::PointerDown { pointer: p, button },
                        TouchPhase::Moved => PageInput::PointerMove(p),
                        TouchPhase::Ended => PageInput::PointerUp { pointer: p, button },
                        TouchPhase::Cancelled => PageInput::PointerCancel(p),
                    },
                )
            }
            Input::Wheel(delta) => {
                let (dx, dy) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => (-x * LINE, -y * LINE),
                    MouseScrollDelta::PixelDelta(p) => (-p.x as f32 / scale, -p.y as f32 / scale),
                };
                route(self, PageInput::Wheel { dx, dy })
            }
            Input::Key {
                key,
                code,
                text,
                down,
                repeat,
            } => {
                let event = if *down {
                    KeyEvent::down(key, code)
                } else {
                    KeyEvent::up(key, code)
                };
                let taken = route(self, PageInput::Key(event.with_mods(mods).repeated(*repeat)));
                // What the key types goes where the key went: into the panel's field, or nowhere.
                if taken
                    && *down
                    && !mods.shortcut()
                    && let Some(text) = text
                    && !text.chars().any(char::is_control)
                {
                    route(self, PageInput::Text(text));
                }
                taken
            }
            Input::Preedit(text, cursor) => route(self, PageInput::Compose { text, cursor: *cursor }),
            Input::Commit(text) => route(self, PageInput::Text(text)),
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests;
