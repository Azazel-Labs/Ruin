//! An optional, separate document over the page, or in a window of its own. Its fonts and deltas never enter the
//! inspected document.

use crate::document::{FrameDelta, RenderNote};
use crate::reflector::{InspectorPanel, PageHighlight, PanelPlace};

use crate::window::overlay::record_overlay;
use crate::window::*;

mod input;
#[cfg(feature = "window")]
mod render;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_window;
pub(crate) mod window;

use window::{OwnFrame, WindowSurface};

pub(crate) struct Inspector {
    doc: Document,
    panel: InspectorPanel,
    /// Device pixels per CSS pixel the panel's document was last recorded at, and whether in its own window (or
    /// over the page). A change records it whole.
    recorded: Option<(f32, bool)>,
    /// What the page's window last showed over the page: the panel (false) or the highlight alone (true).
    over_page: Option<bool>,
    /// With the panel in a window of its own, the page's window shows the highlight alone, from this document.
    highlight: Option<(Document, PageHighlight)>,
    /// Which opening of a window of its own the panel wants, while it wants one, and the window once it's open.
    want: Option<u64>,
    own: Option<Own>,
    /// Whether the page's next update records what it touched, for the frame capture taken after it.
    capturing: bool,
}

/// The inspector's own window, as the page sees it: how big it is, the pointer over it, and what it was last
/// asked for (its cursor, its input method).
pub(crate) struct Own {
    generation: u64,
    window: Option<Arc<Window>>,
    /// What draws in it, until the first frame after it opened takes it to the renderer.
    surface: Option<Box<WindowSurface>>,
    /// Its inner size in device pixels, and device pixels per CSS pixel.
    size: (u32, u32),
    scale: f32,
    cursor: Option<(f32, f32)>,
    last_cursor: (f32, f32),
    shown_cursor: String,
    asked_ime: Option<bool>,
    /// Whether its next frame is the first since it opened.
    fresh: bool,
}

/// What the window's thread tells the page about the inspector's own window.
pub(crate) enum InspectorEvent {
    /// The window for opening `generation` opened: the window, what draws in it, and its size.
    Opened {
        generation: u64,
        window: Option<Arc<Window>>,
        surface: Option<Box<WindowSurface>>,
        opened: Input,
    },
    /// It couldn't open: the panel goes back into the page's window.
    Failed { generation: u64, error: String },
    /// Its input.
    Input(Input),
    /// Its close button: the inspector closes.
    Closed(u64),
}

#[derive(Default)]
pub(crate) struct InspectorFrame {
    /// Over the page in its window: the panel, or with the panel in a window of its own, the highlight alone.
    pub(crate) delta: FrameDelta,
    pub(crate) visible: bool,
    pub(crate) fresh: bool,
    /// The panel in its own window.
    pub(crate) own: OwnFrame,
}

impl Inspector {
    pub(crate) fn is_animating(&self) -> bool {
        self.doc.is_animating()
    }

    fn in_window(&self) -> bool {
        self.panel.place() == PanelPlace::Window
    }

    /// The inspector's document, when it has the page window's keyboard (`input` says whether it does).
    pub(crate) fn keyboard_document<'a>(&'a self, input: &crate::reflector::InspectorInput) -> Option<&'a Document> {
        (input.captures_keyboard() && !self.in_window()).then_some(&self.doc)
    }

    /// The panel's pointer cursor, when it has the page window's pointer (`input` says whether it does).
    pub(crate) fn cursor<'a>(&'a self, input: &crate::reflector::InspectorInput) -> Option<&'a str> {
        (input.captures_pointer() && !self.in_window()).then(|| self.doc.cursor(User::FIRST))
    }

    fn new(page: &mut Document, place: PanelPlace) -> Self {
        let (doc, mut panel) = InspectorPanel::create(page);
        panel.set_windows(true);
        panel.set_place(place);
        Self {
            doc,
            panel,
            recorded: None,
            over_page: None,
            highlight: None,
            want: None,
            own: None,
            capturing: false,
        }
    }

    pub(crate) fn reset_selection(&mut self, page: &mut Document) {
        // A reloaded document can reuse node indices; they do not name the same elements.
        self.panel.observe(page);
    }

    /// Tells the panel what the renderer on another thread did with `page`'s update `frame`. Returns whether it has
    /// something new to show.
    pub(crate) fn note_render(&mut self, page: &Document, frame: u64, note: RenderNote) -> bool {
        self.panel.note_render(page, frame, note)
    }

    /// Which opening of a window of its own the panel wants, numbering a new one from `count` when it starts
    /// wanting one; none, and no window, when it's in the page's window.
    fn wish(&mut self, count: &mut u64) -> Option<u64> {
        if self.in_window() {
            if self.want.is_none() {
                *count += 1;
                self.want = Some(*count);
            }
        } else {
            self.want = None;
            self.own = None;
        }
        self.want
    }

    fn record(
        &mut self,
        page: &Document,
        changed: bool,
        view: Viewport,
        scroll: f32,
        scale: f32,
        out: &mut InspectorFrame,
    ) {
        self.panel.sync(&mut self.doc, page, changed, scroll);
        let in_window = self.in_window();
        // Over the page: the panel, or the highlight alone.
        let fresh = self.over_page != Some(in_window);
        self.over_page = Some(in_window);
        if in_window {
            let (doc, highlight) = self.highlight.get_or_insert_with(PageHighlight::create);
            highlight.sync(doc, &self.panel, page);
            record_overlay(doc, view, scale, fresh, &mut out.delta);
        } else {
            self.highlight = None;
            let full = fresh || self.recorded != Some((scale, false));
            record_overlay(&mut self.doc, view, scale, full, &mut out.delta);
            self.recorded = Some((scale, false));
        }
        out.visible = true;
        out.fresh = fresh;
        // In its own window, once that's open.
        out.own.visible = false;
        if let Some(own) = self.own.as_mut().filter(|_| in_window) {
            let view = Viewport {
                width: own.size.0 as f32 / own.scale,
                height: own.size.1 as f32 / own.scale,
                auto_height: false,
            };
            let fresh = std::mem::take(&mut own.fresh);
            let full = fresh || self.recorded != Some((own.scale, true));
            record_overlay(&mut self.doc, view, own.scale, full, &mut out.own.delta);
            self.recorded = Some((own.scale, true));
            out.own.visible = true;
            out.own.fresh = fresh;
            out.own.size = own.size;
            out.own.surface = own.surface.take();
        }
    }
}

impl Page {
    pub(crate) fn record_inspector(&mut self, damage: &Damage, out: &mut InspectorFrame) {
        let view = Viewport {
            width: self.size.0 as f32 / self.scale,
            height: self.height(),
            auto_height: false,
        };
        if let Some(inspector) = &mut self.inspector {
            inspector.doc.set_time(self.doc.time());
            inspector.record(&self.doc, *damage != Damage::None, view, self.scroll, self.scale, out);
            if let Some(site) = inspector.panel.take_open_request()
                && let Err(e) = crate::reflector::open_in_editor(&site)
            {
                eprintln!(
                    "can't open {} in an editor (set RUIN_EDITOR): {e}",
                    crate::reflector::full_site(&site)
                );
            }
            // Capture frame: the next update records what it touched, and the frame after it is captured.
            if inspector.capturing {
                inspector.capturing = false;
                if let Some(capture) = crate::render::capture::FrameCapture::current(&mut self.doc, self.scale) {
                    inspector.panel.show_capture(capture);
                }
            } else if inspector.panel.take_capture_request() {
                self.doc.record_update_detail();
                inspector.capturing = true;
            }
            // The Cost section's, while it's shown or recording: counted as the GPU would draw the frame afresh,
            // the renderer being on another thread.
            if inspector.panel.costs_wanted(&self.doc)
                && let Some(list) = self.doc.current().map(|f| f.display_list.scaled(self.scale))
            {
                let costs = crate::render::FrameCosts::of_list(&list, self.doc.engine_mut());
                inspector.panel.show_costs(&self.doc, &costs, false);
            }
            if inspector.panel.take_close_request() {
                // The panel's Close button, as Ctrl+Shift+W: the next frame drops its scene.
                self.toggle_inspector();
            }
        } else if out.visible || out.own.visible {
            // Recycled packets release the old inspector scene after closing.
            *out = InspectorFrame::default();
        }
    }

    /// Opens a saved `.ruincap` in the inspector: a frame capture in its Draw section, a recording in its Cost
    /// section. What a file dropped on the page's window with the inspector open does.
    pub(crate) fn open_capture_file(&mut self, path: &Path) {
        let Some(inspector) = &mut self.inspector else { return };
        self.redraw = true;
        match crate::render::capture::CaptureFile::read_file(path) {
            Ok(crate::render::capture::CaptureFile::Frame(capture)) => {
                inspector.panel.show_capture(*capture);
                inspector.panel.show_section("Draw");
            }
            Ok(crate::render::capture::CaptureFile::Recording(recording)) => {
                inspector.panel.show_recording(recording);
            }
            Err(e) => eprintln!("can't open {}: {e}", path.display()),
        }
    }

    /// What the inspector's window calls the page: its file's name.
    pub(crate) fn window_name(&self) -> String {
        self.path
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
    }

    /// Which opening of a window of its own the inspector wants, if it wants one: the window's thread opens a
    /// window for each new one and closes it when it's no longer wanted.
    pub(crate) fn inspector_window_wish(&mut self) -> Option<u64> {
        let count = &mut self.inspector_windows;
        self.inspector.as_mut()?.wish(count)
    }

    /// Opens the inspector's own window anew, if it has one: what drew in it was lost.
    #[cfg(feature = "window")]
    pub(crate) fn reopen_inspector_window(&mut self) {
        if let Some(inspector) = &mut self.inspector {
            (inspector.want, inspector.own) = (None, None);
        }
    }

    /// Takes in what the window's thread says of the inspector's own window.
    pub(crate) fn inspector_event(&mut self, event: InspectorEvent) {
        self.redraw = true;
        let Some(inspector) = &mut self.inspector else { return };
        match event {
            InspectorEvent::Opened {
                generation,
                window,
                surface,
                opened,
            } if inspector.want == Some(generation) => {
                inspector.own = Some(Own {
                    generation,
                    window,
                    surface,
                    size: (1, 1),
                    scale: 1.0,
                    cursor: None,
                    last_cursor: (0.0, 0.0),
                    shown_cursor: String::new(),
                    asked_ime: None,
                    fresh: true,
                });
                self.inspector_window_input(opened);
            }
            InspectorEvent::Failed { generation, error } if inspector.want == Some(generation) => {
                eprintln!("can't open the inspector's window ({error}); it shows in the page's window");
                inspector.panel.set_place(PanelPlace::Docked);
            }
            InspectorEvent::Input(input) => self.inspector_window_input(input),
            InspectorEvent::Closed(generation)
                if inspector.own.as_ref().is_some_and(|o| o.generation == generation) =>
            {
                self.toggle_inspector();
            }
            _ => {}
        }
    }

    /// Tells the inspector's own window what its document wants of it: its pointer's cursor, and the system's input
    /// method while a field of it is being typed into.
    pub(crate) fn sync_inspector_window(&mut self) {
        let Some(inspector) = &mut self.inspector else { return };
        let Some(own) = &mut inspector.own else { return };
        let Some(window) = &own.window else { return };
        let cursor = inspector.doc.cursor(User::FIRST);
        if cursor != own.shown_cursor {
            window.set_cursor(cursor.parse::<CursorIcon>().unwrap_or_default());
            own.shown_cursor.clear();
            own.shown_cursor.push_str(cursor);
        }
        let typing = inspector.doc.text_input(User::FIRST).map(|t| !t.hints.secret);
        if typing != own.asked_ime {
            window.set_ime_allowed(typing == Some(true));
            own.asked_ime = typing;
        }
    }
}
