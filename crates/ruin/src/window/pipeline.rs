//! The pipeline of [`Options::threads`](crate::window::Options::threads): the window's thread only takes the system's
//! events and passes them on, the page's thread runs the document and records each frame's change, and the render
//! thread uploads it and presents.

use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, TryRecvError};
use std::thread::JoinHandle;
use std::time::Instant;

use crate::document::{Damage, FrameDelta, ListChange, Mirror};
use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, DeviceId, StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoopProxy};
use winit::window::{Window, WindowId};

use crate::window::app::Textures;
use crate::window::gfx::{Gfx, View};
use crate::window::input::Input;
use crate::window::{DELTAS, POLL, Page, RepaintHandle};

/// The page's thread was done: it closed the window, or a thread of the pipeline stopped.
#[derive(Clone, Debug)]
pub(crate) enum HostEvent {
    Closed,
    Failed(String),
    Repaint,
    /// Which opening of a window of its own the inspector wants, if any: see
    /// [`Page::inspector_window_wish`](crate::window::Page::inspector_window_wish).
    #[cfg(feature = "inspector")]
    InspectorWindow(Option<u64>),
    /// What a screen reader told the window, for the page's thread.
    #[cfg(feature = "access")]
    Access(crate::window::access::AccessEvent),
    /// An accessibility tree update the page's thread made, for the window's adapter.
    #[cfg(feature = "access")]
    AccessUpdate(Box<accesskit::TreeUpdate>),
}

/// What the page's thread hears: the window's input, a frame delta the render thread is done with, that the
/// window closed, or news of the inspector's own window.
pub(crate) enum ToPage {
    Input(Input),
    Spare(Box<Frame>),
    Close,
    /// What the renderer did with the page's update, for the perf overlay.
    Rendered(u64, crate::document::RenderNote),
    #[cfg(feature = "inspector")]
    Inspector(crate::window::inspector::InspectorEvent),
    #[cfg(feature = "access")]
    Access(crate::window::access::AccessEvent),
}

/// A frame for the render thread: the change to its mirror, where to draw it, and whether the page was read
/// again (its glyphs are another text engine's).
#[derive(Default)]
pub(crate) struct Frame {
    pub(crate) delta: FrameDelta,
    pub(crate) view: View,
    pub(crate) fresh: bool,
    /// The app's textures given with this frame.
    pub(crate) textures: Textures,
    /// The page's update this frame is, and the perf overlay over it.
    pub(crate) page_frame: Option<u64>,
    pub(crate) perf: crate::window::overlay::OverlayFrame,
    #[cfg(feature = "inspector")]
    pub(crate) inspector: crate::window::inspector::InspectorFrame,
}

/// Tells the window's thread when a pipeline thread ends, however it ends (a panic too), so it doesn't wait on
/// a pipeline that stopped.
struct CloseOnDrop(EventLoopProxy<HostEvent>);

impl Drop for CloseOnDrop {
    fn drop(&mut self) {
        // After the window closed nothing listens; that's fine.
        _ = self.0.send_event(HostEvent::Closed);
    }
}

/// The window with the page and renderer on threads of their own.
pub(crate) struct Piped {
    pub(crate) proxy: EventLoopProxy<HostEvent>,
    pub(crate) repaint: Option<RepaintHandle>,
    /// The page, until the window opens and it goes to its thread.
    pub(crate) page: Option<Page>,
    pub(crate) window: Option<Arc<Window>>,
    pub(crate) inbox: Option<Sender<ToPage>>,
    pub(crate) threads: Vec<JoinHandle<()>>,
    pub(crate) error: Option<String>,
    /// An app runs, which hears how the mouse itself moves.
    pub(crate) motion: bool,
    /// The inspector's own window while it's open, what makes surfaces for it, and the page's name for its title.
    #[cfg(feature = "inspector")]
    pub(crate) own_window: Option<crate::window::inspector::window::Opened>,
    #[cfg(feature = "inspector")]
    pub(crate) surfaces: Option<crate::window::inspector::window::SurfaceMaker>,
    #[cfg(feature = "inspector")]
    pub(crate) name: String,
    /// The window's AccessKit adapter, which stays on the window's thread.
    #[cfg(feature = "access")]
    pub(crate) access: Option<crate::window::access::Adapter>,
}

impl Piped {
    pub(crate) fn new(proxy: EventLoopProxy<HostEvent>, repaint: Option<RepaintHandle>, page: Option<Page>) -> Piped {
        Piped {
            proxy,
            repaint,
            motion: page.as_ref().is_some_and(|p| p.app.on),
            page,
            window: None,
            inbox: None,
            threads: Vec::new(),
            error: None,
            #[cfg(feature = "inspector")]
            own_window: None,
            #[cfg(feature = "inspector")]
            surfaces: None,
            #[cfg(feature = "inspector")]
            name: String::new(),
            #[cfg(feature = "access")]
            access: None,
        }
    }

    fn settle_repaint(&self, event_loop: &ActiveEventLoop) {
        let Some(inbox) = &self.inbox else { return };
        if let Some(repaint) = &self.repaint {
            if repaint.take_due(Instant::now()) && inbox.send(ToPage::Input(Input::Redraw)).is_err() {
                event_loop.exit();
            }
            event_loop.set_control_flow(repaint.deadline().map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
        }
    }

    /// Starts the pipeline for a window that just opened.
    fn start(&mut self, page: Page, gfx: Gfx) -> Result<(), String> {
        let (inbox, page_inbox) = mpsc::channel();
        let (frames, render_frames) = mpsc::channel();
        let window = gfx.window.clone();
        let opened = gfx.opened();
        let scheme = gfx.scheme();
        #[cfg(feature = "window")]
        let gpu = gfx.gpu_context();
        #[cfg(feature = "inspector")]
        {
            self.surfaces = Some(gfx.surface_maker());
            self.name = page.window_name();
        }
        // Only the document and startup data cross threads. Owner-local front ends, including the
        // reflector's reactive widgets, are created after arriving on the document owner.
        let Page {
            path,
            mut options,
            doc,
            watched,
            make,
            clipboard,
            ..
        } = page;
        options.clipboard = Some(clipboard);
        self.window = Some(gfx.window.clone());
        let back = inbox.clone();
        let close = CloseOnDrop(self.proxy.clone());
        let failures = self.proxy.clone();
        let render = std::thread::Builder::new()
            .name("ruin render".into())
            .spawn(move || {
                let _close = close;
                profiling::register_thread!("ruin render");
                if let Err(error) = render_thread(gfx, &render_frames, &back) {
                    _ = failures.send_event(HostEvent::Failed(error));
                }
            })
            .map_err(|e| e.to_string())?;
        self.threads.push(render);
        let close = CloseOnDrop(self.proxy.clone());
        let wishes = self.proxy.clone();
        #[cfg(feature = "access")]
        let access = self.proxy.clone();
        let page = std::thread::Builder::new()
            .name("ruin page".into())
            .spawn(move || {
                let _close = close;
                profiling::register_thread!("ruin page");
                let mut page = Page::new(path, options, doc);
                page.watched = watched;
                page.set_make(make);
                #[cfg(feature = "window")]
                {
                    page.app.gpu = gpu;
                }
                page.window = Some(window);
                #[cfg(feature = "access")]
                page.access.send_to(access);
                page.input(opened);
                if let Some(scheme) = scheme {
                    page.input(scheme);
                }
                // The inspector's own window opens and closes on the window's thread.
                let wish = move |_wish: Option<u64>| {
                    #[cfg(feature = "inspector")]
                    {
                        _ = wishes.send_event(HostEvent::InspectorWindow(_wish));
                    }
                    #[cfg(not(feature = "inspector"))]
                    let _ = &wishes;
                };
                page_thread(page, &page_inbox, &frames, &wish);
            })
            .map_err(|e| e.to_string())?;
        self.threads.push(page);
        self.inbox = Some(inbox);
        Ok(())
    }

    /// Stops the pipeline and waits for its threads.
    pub(crate) fn stop(&mut self) {
        if let Some(inbox) = self.inbox.take() {
            _ = inbox.send(ToPage::Close);
        }
        for t in self.threads.drain(..) {
            let name = t.thread().name().unwrap_or("a pipeline").to_owned();
            if t.join().is_err() && self.error.is_none() {
                self.error = Some(format!("the {name} thread stopped with a panic"));
            }
        }
    }
}

impl ApplicationHandler<HostEvent> for Piped {
    fn new_events(&mut self, event_loop: &ActiveEventLoop, cause: StartCause) {
        if matches!(cause, StartCause::ResumeTimeReached { .. }) {
            self.settle_repaint(event_loop);
        }
    }
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let Some(page) = self.page.take() else { return };
        let started = Gfx::open(event_loop, &page.path, &page.options).and_then(|gfx| {
            #[cfg(feature = "access")]
            {
                self.access = Some(crate::window::access::Adapter::open(
                    event_loop,
                    &gfx.window,
                    &self.proxy,
                ));
            }
            self.start(page, gfx)
        });
        if let Err(e) = started {
            self.error = Some(e);
            event_loop.exit();
        }
        self.settle_repaint(event_loop);
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: HostEvent) {
        match event {
            HostEvent::Closed => event_loop.exit(),
            HostEvent::Failed(error) => {
                self.error = Some(error);
                event_loop.exit();
            }
            HostEvent::Repaint => {
                if let Some(repaint) = &self.repaint {
                    repaint.acknowledge();
                }
                self.settle_repaint(event_loop);
            }
            #[cfg(feature = "inspector")]
            HostEvent::InspectorWindow(wish) => {
                let told = crate::window::inspector::window::settle(
                    &mut self.own_window,
                    wish,
                    event_loop,
                    self.surfaces.as_ref(),
                    self.window.as_deref(),
                    &self.name,
                );
                if let (Some(told), Some(inbox)) = (told, &self.inbox) {
                    _ = inbox.send(ToPage::Inspector(told));
                }
            }
            #[cfg(feature = "access")]
            HostEvent::Access(event) => {
                if let Some(inbox) = &self.inbox {
                    _ = inbox.send(ToPage::Access(event));
                }
            }
            #[cfg(feature = "access")]
            HostEvent::AccessUpdate(update) => {
                if let Some(access) = &mut self.access {
                    access.update(*update);
                }
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let (Some(window), Some(inbox)) = (&self.window, &self.inbox) else {
            return;
        };
        #[cfg(feature = "inspector")]
        if let Some(told) = crate::window::inspector::window::event(&self.own_window, id, &event) {
            if let Some(told) = told
                && inbox.send(ToPage::Inspector(told)).is_err()
            {
                event_loop.exit();
            }
            return;
        }
        let _ = id;
        #[cfg(feature = "access")]
        if let Some(access) = &mut self.access {
            access.event(window, &event);
        }
        // A close request goes to the page's thread too: it ends the pipeline, unless the app's asked first.
        if let Some(input) = Input::of(&event, window)
            && inbox.send(ToPage::Input(input)).is_err()
        {
            event_loop.exit();
        }
    }

    fn device_event(&mut self, event_loop: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        if !self.motion {
            return;
        }
        if let (Some(input), Some(inbox)) = (Input::of_device(&event), &self.inbox)
            && inbox.send(ToPage::Input(input)).is_err()
        {
            event_loop.exit();
        }
    }
}

/// The page's thread: takes in the window's input, watches the page's files, and records a frame delta for the
/// render thread every frame, as fast as the render thread hands deltas back (the display's refresh, through its
/// vsync). In event-driven mode, idle pages block on input instead; returning a reusable frame does not request
/// another. File watching and deferred file drops alone use a polling deadline. The render thread sleeps on
/// its frame channel when there is nothing to present. `wish` hears each change of which window of its own the
/// inspector wants.
pub(crate) fn page_thread(
    mut page: Page,
    inbox: &Receiver<ToPage>,
    frames: &Sender<Box<Frame>>,
    wish: &dyn Fn(Option<u64>),
) {
    // The same two boxes travel both ways: small channel messages, without per-frame allocation.
    let mut spares: Vec<_> = (0..DELTAS).map(|_| Box::<Frame>::default()).collect();
    let mut next_poll = Instant::now();
    // The scale the render thread last drew at.
    let mut sent: Option<f32> = None;
    let mut app = None;
    #[cfg(feature = "inspector")]
    let mut wished = None;
    #[cfg(not(feature = "inspector"))]
    let _ = wish;
    loop {
        let first = if !spares.is_empty() && page.needs_frame() {
            inbox.try_recv().map_err(|e| match e {
                TryRecvError::Empty => RecvTimeoutError::Timeout,
                TryRecvError::Disconnected => RecvTimeoutError::Disconnected,
            })
        } else if page.needs_poll() {
            inbox.recv_timeout(next_poll.saturating_duration_since(Instant::now()))
        } else {
            inbox.recv().map_err(|_| RecvTimeoutError::Disconnected)
        };
        let mut message = match first {
            Ok(m) => Some(m),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        // Everything waiting goes in before the frame.
        while let Some(m) = message {
            match m {
                ToPage::Input(input) => page.input(input),
                ToPage::Spare(delta) => spares.push(delta),
                ToPage::Close => return,
                ToPage::Rendered(frame, note) => page.perf_rendered(frame, note),
                #[cfg(feature = "inspector")]
                ToPage::Inspector(event) => page.inspector_event(event),
                #[cfg(feature = "access")]
                ToPage::Access(event) => page.access_event(event),
            }
            message = inbox.try_recv().ok();
        }
        if page.exit {
            return;
        }
        #[cfg(feature = "inspector")]
        {
            let now = page.inspector_window_wish();
            if now != wished {
                wished = now;
                wish(now);
            }
        }
        if Instant::now() >= next_poll {
            page.poll_files();
            page.tell_file_drag(false);
            next_poll = Instant::now() + POLL;
        }
        if !page.needs_frame() {
            continue;
        }
        let Some(mut frame) = spares.pop() else { continue };
        page.redraw = false;
        let mut damage = page.update(&mut app);
        frame.view = page.view();
        frame.fresh = std::mem::take(&mut page.reloaded);
        frame.textures.take_from(&mut page.app.textures);
        if sent != Some(page.scale) {
            page.doc.give_back_damage(std::mem::replace(&mut damage, Damage::Full));
        }
        page.doc.record_delta(&damage, page.scale, &mut frame.delta);
        page.record_perf(&mut frame.perf);
        frame.page_frame = page.doc.frame_history().last().map(|r| r.frame);
        #[cfg(feature = "inspector")]
        page.record_inspector(&damage, &mut frame.inspector);
        page.doc.give_back_damage(damage);
        #[cfg(feature = "inspector")]
        {
            // Recording ran the inspector's buttons: one may have moved it into or out of a window of its own.
            let now = page.inspector_window_wish();
            if now != wished {
                wished = now;
                wish(now);
            }
        }
        if frames.send(frame).is_err() {
            return;
        }
        sent = Some(page.scale);
    }
}

/// The render thread: applies each frame delta to its mirror of the display list, uploads what changed, and
/// presents. When deltas queued up behind a slow present, it takes them all in and draws once. It hands deltas
/// back only after presenting, so the page's thread records frames as fast as the display shows them and no
/// faster.
fn render_thread(mut gfx: Gfx, frames: &Receiver<Box<Frame>>, back: &Sender<ToPage>) -> Result<(), String> {
    let mut mirror = Mirror::new();
    let mut done = Vec::with_capacity(DELTAS);
    while let Ok(mut frame) = frames.recv() {
        let view = loop {
            if frame.fresh {
                mirror = Mirror::new();
                gfx.forget_glyphs();
            }
            mirror.apply(&frame.delta);
            let (list, glyphs) = (&mirror.list, &mut mirror.glyphs);
            let delta = &frame.delta;
            let change = if delta.is_full() {
                ListChange::Full(list)
            } else if let Some(edit) = delta.splice() {
                ListChange::Splice(list, edit)
            } else {
                ListChange::Patch(list, delta.ranges())
            };
            gfx.prepare(change, glyphs, &mut frame.textures)?;
            // The perf overlay hears what the renderer did with the frame, after it recorded the frame.
            if frame.perf.visible
                && let (Some(page_frame), Some(note)) = (frame.page_frame, gfx.render_note())
                && back.send(ToPage::Rendered(page_frame, note)).is_err()
            {
                return Ok(());
            }
            gfx.prepare_perf(&frame.perf)?;
            #[cfg(feature = "inspector")]
            gfx.prepare_inspector(&mut frame.inspector)?;
            let view = frame.view;
            done.push(frame);
            match frames.try_recv() {
                Ok(next) => frame = next,
                Err(_) => break view,
            }
        };
        // A surface out of date is configured again and drawn once more.
        if !gfx.present(&mirror.list, &mut mirror.glyphs, view)? {
            gfx.present(&mirror.list, &mut mirror.glyphs, view)?;
        }
        for delta in done.drain(..) {
            if back.send(ToPage::Spare(delta)).is_err() {
                return Ok(());
            }
        }
    }
    Ok(())
}
