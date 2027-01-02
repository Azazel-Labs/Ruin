//! The pipeline of [`Options::threads`](crate::window::Options::threads): the window's thread only takes the system's
//! events and passes them on, the page's thread runs the document and records each frame's change, and the render
//! thread uploads it and presents.

use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, TryRecvError};
use std::thread::JoinHandle;
use std::time::Instant;

use crate::document::{Damage, FrameDelta, Mirror};
use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, DeviceId, StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoopProxy};
use winit::window::{Window, WindowId};

use crate::window::app::Textures;
use crate::window::gfx::{Gfx, NewSurface, Surfaces, View};
use crate::window::input::Input;
use crate::window::software::change_of;
use crate::window::{DELTAS, Page, RepaintHandle, system};

/// The page's thread was done: it closed the window, or a thread of the pipeline stopped.
#[derive(Clone, Debug)]
pub(crate) enum HostEvent {
    Closed,
    Failed(String),
    Repaint,
    /// Input another thread than the window's heard of: a gamepad's.
    #[allow(dead_code, reason = "a build that reads no gamepads makes none")]
    Input(Input),
    /// A press on a title bar the page draws, for the window.
    TitleBar(crate::window::title_bar::Asked),
    /// The system has news of the window that [`Heard`](crate::window::system::Heard) has yet to pass on.
    News,
    /// Where the page's controls are now, for UIKit, which only the window's thread may ask.
    #[cfg(target_os = "ios")]
    Controls(Vec<crate::window::hover::Control>),
    /// A finger pressed a touch control: the phone's motor ticks, which is UIKit's too.
    #[cfg(target_os = "ios")]
    Tick,
    /// Which opening of a window of its own the inspector wants, if any: see
    /// [`Page::inspector_window_wish`](crate::window::Page::inspector_window_wish).
    #[cfg(feature = "inspector")]
    InspectorWindow(Option<u64>),
    /// The render thread needs another surface for the window, as its GPU was lost.
    #[cfg(feature = "window")]
    Surface(Surfaces),
    /// What makes the window's surfaces from here on: it draws with another GPU, or the CPU.
    #[cfg(feature = "window")]
    Drawing(Surfaces),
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
    /// The GPU the window draws with from here on, if any, and whether the inspector's own window has to be opened
    /// again for it.
    #[cfg(feature = "window")]
    Gpu(Option<crate::window::GpuContext>, bool),
    /// The phone's look changed: where the first frame of the new one goes to be shown.
    #[cfg(all(target_os = "ios", feature = "window"))]
    Look(Sender<crate::window::uikit::Ready>),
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
    /// A viewer on another device is to be told what the renderer did with the frame.
    #[cfg(feature = "remote")]
    pub(crate) watched: bool,
    #[cfg(feature = "inspector")]
    pub(crate) inspector: crate::window::inspector::InspectorFrame,
    /// What the page wants of a host with no window to ask it of.
    #[cfg(feature = "linux-console-kms")]
    pub(crate) asks: crate::window::kms::Asks,
    /// Where the frame goes to be shown, instead of at once: [`ToPage::Look`].
    #[cfg(all(target_os = "ios", feature = "window"))]
    pub(crate) look: Option<Sender<crate::window::uikit::Ready>>,
}

impl Frame {
    /// Whether the perf overlay or the inspector is open, to be told what the renderer did with the frame.
    fn is_watched(&self) -> bool {
        #[cfg(feature = "inspector")]
        if self.inspector.visible {
            return true;
        }
        #[cfg(feature = "remote")]
        if self.watched {
            return true;
        }
        self.perf.visible
    }
}

/// What the render thread hears: a frame from the page's thread, or news of the window's surface.
pub(crate) enum ToRender {
    Frame(Box<Frame>),
    /// The system hides the window: nothing is drawn until it's shown again. With a sender it's taking the surface
    /// back too: the render thread lets go of it, then answers.
    Suspend(Option<Sender<()>>),
    /// The window is shown again, on a new surface if the system took the last.
    Resume(Option<NewSurface>),
    /// The surface asked for with [`HostEvent::Surface`].
    #[cfg(feature = "window")]
    Surface(Result<NewSurface, String>),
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
    pub(crate) page: Option<Box<Page>>,
    pub(crate) window: Option<Arc<Window>>,
    pub(crate) inbox: Option<Sender<ToPage>>,
    /// The render thread's, and what makes the window's surface again, for when the system takes it back.
    pub(crate) render: Option<(Sender<ToRender>, Surfaces)>,
    /// The system took the window's surface back and hasn't given another.
    pub(crate) suspended: bool,
    pub(crate) heard: system::Heard,
    pub(crate) threads: Vec<JoinHandle<()>>,
    pub(crate) error: Option<String>,
    /// An app runs, which hears how the mouse itself moves.
    pub(crate) motion: bool,
    /// The mouse's first button is down.
    pub(crate) pressed: bool,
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
    pub(crate) fn new(
        proxy: EventLoopProxy<HostEvent>,
        repaint: Option<RepaintHandle>,
        page: Option<Box<Page>>,
    ) -> Piped {
        Piped {
            heard: system::Heard::from(&proxy),
            proxy,
            repaint,
            motion: page.as_ref().is_some_and(|p| p.app.on),
            pressed: false,
            page,
            window: None,
            inbox: None,
            render: None,
            suspended: false,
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
                system::exit(event_loop, self.error.as_deref());
            }
            event_loop.set_control_flow(repaint.deadline().map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
        }
    }

    /// Starts the pipeline for a window that just opened.
    fn start(&mut self, page: Box<Page>, gfx: Gfx) -> Result<(), String> {
        let (inbox, page_inbox) = mpsc::channel();
        let (frames, render_frames) = mpsc::channel();
        let window = gfx.window.clone();
        let opened = gfx.opened();
        let screen = gfx.scheme().into_iter().chain(gfx.clipped()).collect::<Vec<_>>();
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
        } = *page;
        options.clipboard = Some(clipboard);
        self.window = Some(gfx.window.clone());
        self.render = Some((frames.clone(), gfx.surfaces()));
        let back = inbox.clone();
        let close = CloseOnDrop(self.proxy.clone());
        let failures = self.proxy.clone();
        let render = std::thread::Builder::new()
            .name("ruin render".into())
            .spawn(move || {
                let _close = close;
                profiling::register_thread!("ruin render");
                if let Err(error) = render_thread(gfx, &render_frames, &back, &failures) {
                    _ = failures.send_event(HostEvent::Failed(error));
                }
            })
            .map_err(|e| e.to_string())?;
        self.threads.push(render);
        let close = CloseOnDrop(self.proxy.clone());
        let wishes = self.proxy.clone();
        let title_bar = self.proxy.clone();
        #[cfg(feature = "access")]
        let access = self.proxy.clone();
        #[cfg(target_os = "ios")]
        let hover = {
            let mut hover = crate::window::hover::Told::default();
            hover.send_to(&self.proxy);
            hover
        };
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
                page.title_bar.send_to(&title_bar);
                #[cfg(feature = "access")]
                page.access.send_to(access);
                #[cfg(target_os = "ios")]
                {
                    page.hover = hover;
                }
                page.input(opened);
                for input in screen {
                    page.input(input);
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
                page_thread(
                    page,
                    &page_inbox,
                    &|frame| frames.send(ToRender::Frame(frame)).is_ok(),
                    &wish,
                );
            })
            .map_err(|e| e.to_string())?;
        self.threads.push(page);
        self.inbox = Some(inbox);
        Ok(())
    }

    /// Draws on the surface the system gave the window back, if it had taken the last.
    fn surface_back(&mut self) -> Result<(), String> {
        if let (true, Some((render, surfaces)), Some(window)) = (self.suspended, &self.render, &self.window) {
            // A render thread that ended said why itself.
            let surface = system::TAKES_SURFACE.then(|| surfaces.make(window)).transpose()?;
            _ = render.send(ToRender::Resume(surface));
            self.suspended = false;
        }
        Ok(())
    }

    /// Stops the pipeline and waits for its threads.
    pub(crate) fn stop(&mut self) {
        if let Some(inbox) = self.inbox.take() {
            _ = inbox.send(ToPage::Close);
        }
        // The render thread ends when nothing can send to it.
        self.render = None;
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
        #[cfg(target_os = "android")]
        if let Some(inbox) = &self.inbox {
            for input in crate::window::dial::input() {
                if inbox.send(ToPage::Input(input)).is_err() {
                    event_loop.exit();
                }
            }
        }
        if matches!(cause, StartCause::ResumeTimeReached { .. }) {
            self.settle_repaint(event_loop);
        }
    }
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let Some(page) = self.page.take() else {
            if let Err(e) = self.surface_back() {
                self.error = Some(e);
                system::exit(event_loop, self.error.as_deref());
            }
            return;
        };
        let started = Gfx::open(event_loop, &page.path, &page.options).and_then(|gfx| {
            #[cfg(feature = "access")]
            {
                self.access = crate::window::access::Adapter::open(event_loop, &gfx.window, &self.proxy);
            }
            self.start(page, gfx)
        });
        if let Err(e) = started {
            self.error = Some(e);
            system::exit(event_loop, self.error.as_deref());
        }
        self.settle_repaint(event_loop);
    }

    fn suspended(&mut self, _: &ActiveEventLoop) {
        if let Some((render, _)) = &self.render {
            self.suspended = true;
            if !system::TAKES_SURFACE {
                // Not waited for: the render thread may be asking the window something, which this thread answers.
                _ = render.send(ToRender::Suspend(None));
                return;
            }
            let (done, wait) = mpsc::channel();
            // The surface is gone when this returns, so it waits until the render thread let go of it. One that
            // ended already drops `done`, which ends the wait.
            if render.send(ToRender::Suspend(Some(done))).is_ok() {
                _ = wait.recv();
            }
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let (Some(window), Some(inbox)) = (&self.window, &self.inbox) else {
            return;
        };
        #[cfg(all(target_os = "ios", feature = "window"))]
        let mut look = false;
        for input in self.heard.news(window) {
            #[cfg(all(target_os = "ios", feature = "window"))]
            {
                look |= matches!(input, Input::Scheme(_));
            }
            if inbox.send(ToPage::Input(input)).is_err() {
                system::exit(event_loop, self.error.as_deref());
            }
        }
        #[cfg(all(target_os = "ios", feature = "window"))]
        if look && !self.suspended {
            crate::window::uikit::show_together(|drawn| inbox.send(ToPage::Look(drawn)).is_ok());
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: HostEvent) {
        match event {
            HostEvent::Closed => system::exit(event_loop, self.error.as_deref()),
            HostEvent::Failed(error) => {
                self.error = Some(error);
                system::exit(event_loop, self.error.as_deref());
            }
            HostEvent::Repaint => {
                if let Some(repaint) = &self.repaint {
                    repaint.acknowledge();
                }
                self.settle_repaint(event_loop);
            }
            HostEvent::Input(input) => {
                if let Some(inbox) = &self.inbox {
                    _ = inbox.send(ToPage::Input(input));
                }
            }
            HostEvent::TitleBar(asked) => {
                if let Some(window) = &self.window {
                    crate::window::title_bar::act(window, asked, self.pressed);
                }
            }
            // It's read when the events are done, in `about_to_wait`.
            HostEvent::News => {}
            #[cfg(feature = "window")]
            HostEvent::Surface(wanted) => {
                if let (Some((render, surfaces)), Some(window)) = (&mut self.render, &self.window) {
                    if self.suspended && system::TAKES_SURFACE {
                        // Made once the system gives the window one to make it on.
                        *surfaces = wanted;
                    } else {
                        _ = render.send(ToRender::Surface(wanted.make(window)));
                    }
                }
            }
            #[cfg(feature = "window")]
            HostEvent::Drawing(now) => {
                #[cfg(feature = "inspector")]
                {
                    self.surfaces = Some(now.clone().into());
                }
                if let Some((_, surfaces)) = &mut self.render {
                    *surfaces = now;
                }
            }
            #[cfg(target_os = "ios")]
            HostEvent::Controls(controls) => self.heard.controls(&controls),
            #[cfg(target_os = "ios")]
            HostEvent::Tick => crate::window::uikit::tick(),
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
                system::exit(event_loop, self.error.as_deref());
            }
            return;
        }
        let _ = id;
        #[cfg(target_os = "android")]
        crate::window::knob::heard(&event);
        #[cfg(feature = "access")]
        if let Some(access) = &mut self.access {
            access.event(window, &event);
        }
        if let Some(down) = crate::window::title_bar::primary(&event) {
            self.pressed = down;
        }
        // A close request goes to the page's thread too: it ends the pipeline, unless the app's asked first.
        if let Some(input) = Input::of(&event, window)
            && inbox.send(ToPage::Input(input)).is_err()
        {
            system::exit(event_loop, self.error.as_deref());
        }
    }

    fn device_event(&mut self, event_loop: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        if !self.motion {
            return;
        }
        if let (Some(input), Some(inbox)) = (Input::of_device(&event), &self.inbox)
            && inbox.send(ToPage::Input(input)).is_err()
        {
            system::exit(event_loop, self.error.as_deref());
        }
    }
}

/// The page's thread: takes in the window's input, watches the page's files, and records a frame delta for the
/// render thread every frame, as fast as the render thread hands deltas back (the display's refresh, through its
/// vsync). In event-driven mode, idle pages block on input instead; returning a reusable frame does not request
/// another. File watching and deferred file drops alone use a polling deadline. The render thread sleeps on
/// its frame channel when there is nothing to present, and while the system has the window's surface it keeps the
/// frames it's sent, so the page's thread stops too. `frames` sends a frame, and says whether it was taken. `wish` hears each change of which window of its own the
/// inspector wants.
pub(crate) fn page_thread(
    mut page: Page,
    inbox: &Receiver<ToPage>,
    frames: &dyn Fn(Box<Frame>) -> bool,
    wish: &dyn Fn(Option<u64>),
) {
    // The same two boxes travel both ways: small channel messages, without per-frame allocation.
    let mut spares: Vec<_> = (0..DELTAS).map(|_| Box::<Frame>::default()).collect();
    let mut next_poll = Instant::now();
    // The scale the render thread last drew at.
    let mut sent: Option<f32> = None;
    let mut app = None;
    #[cfg(all(target_os = "ios", feature = "window"))]
    let mut look = None;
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
        } else {
            let poll = (page.needs_poll()).then(|| next_poll.saturating_duration_since(Instant::now()));
            // A frame that's on its way back is waited for instead.
            let picture = page.picture_due().filter(|_| !spares.is_empty());
            match poll.into_iter().chain(picture).min() {
                Some(wait) => inbox.recv_timeout(wait),
                None => inbox.recv().map_err(|_| RecvTimeoutError::Disconnected),
            }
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
                #[cfg(feature = "window")]
                ToPage::Gpu(gpu, reopen) => page.gpu_changed(gpu, reopen),
                #[cfg(all(target_os = "ios", feature = "window"))]
                ToPage::Look(drawn) => look = Some(drawn),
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
            next_poll = Instant::now() + page.poll_every();
        }
        if !page.needs_frame() {
            #[cfg(all(target_os = "ios", feature = "window"))]
            {
                look = None;
            }
            continue;
        }
        let Some(mut frame) = spares.pop() else { continue };
        page.redraw = false;
        let mut damage = page.update(&mut app);
        frame.view = page.view();
        #[cfg(all(target_os = "ios", feature = "window"))]
        {
            frame.look = look.take();
        }
        frame.fresh = std::mem::take(&mut page.reloaded);
        frame.textures.take_from(&mut page.app.textures);
        #[cfg(feature = "linux-console-kms")]
        {
            frame.asks = crate::window::kms::Asks {
                no_arrow: page.shown_cursor == "none",
                keyboard: page.app.keyboard.take(),
            };
        }
        if sent != Some(page.scale) {
            page.doc.give_back_damage(std::mem::replace(&mut damage, Damage::Full));
        }
        page.doc.record_delta(&damage, page.scale, &mut frame.delta);
        #[cfg(feature = "remote")]
        {
            page.record_remote(damage != Damage::None);
            frame.watched = page.remote_watches();
        }
        #[cfg(feature = "cast")]
        page.record_cast();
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
        if !frames(frame) {
            return;
        }
        sent = Some(page.scale);
    }
}

/// The render thread: applies each frame delta to its mirror of the display list, uploads what changed, and
/// presents. When deltas queued up behind a slow present, it takes them all in and draws once. It hands deltas
/// back only after presenting, so the page's thread records frames as fast as the display shows them and no
/// faster; with no surface to present to, it hands none back until there's one again. `host` is the window's thread,
/// which makes the surfaces.
fn render_thread(
    mut gfx: Gfx,
    inbox: &Receiver<ToRender>,
    back: &Sender<ToPage>,
    host: &EventLoopProxy<HostEvent>,
) -> Result<(), String> {
    let mut mirror = Mirror::new();
    let mut done = Vec::with_capacity(DELTAS);
    let mut view = None;
    let mut suspended = false;
    while let Ok(first) = inbox.recv() {
        let mut message = Some(first);
        while let Some(m) = message {
            match m {
                ToRender::Frame(mut frame) => {
                    if !take_in(&mut gfx, &mut mirror, &mut frame, back)? {
                        return Ok(());
                    }
                    #[cfg(all(target_os = "ios", feature = "window"))]
                    if let Some(look) = frame.look.take() {
                        gfx.show_with(look);
                    }
                    view = Some(frame.view);
                    done.push(frame);
                }
                ToRender::Suspend(taken) => {
                    suspended = true;
                    if let Some(let_go) = taken {
                        gfx.suspend();
                        _ = let_go.send(());
                    }
                }
                ToRender::Resume(surface) => {
                    suspended = false;
                    if let Some(surface) = surface {
                        let list = view.is_some().then_some(&mirror.list);
                        gfx.give(Ok(surface), list, &mut mirror.glyphs)?;
                    }
                }
                #[cfg(feature = "window")]
                ToRender::Surface(surface) => {
                    let list = view.is_some().then_some(&mirror.list);
                    gfx.give(surface, list, &mut mirror.glyphs)?;
                }
            }
            message = inbox.try_recv().ok();
        }
        let shown = view.filter(|_| !suspended);
        // A surface out of date is configured again and drawn once more.
        if let Some(view) = shown
            && !gfx.present(&mirror.list, &mut mirror.glyphs, view)?
        {
            gfx.present(&mirror.list, &mut mirror.glyphs, view)?;
        }
        #[cfg(feature = "window")]
        if !tell_changes(&mut gfx, back, host) {
            return Ok(());
        }
        #[cfg(not(feature = "window"))]
        let _ = host;
        if shown.is_none() || gfx.waits() {
            continue;
        }
        for delta in done.drain(..) {
            if back.send(ToPage::Spare(delta)).is_err() {
                return Ok(());
            }
        }
    }
    Ok(())
}

/// Asks the window's thread for the surface a lost GPU left it without, and tells it and the page's thread what the
/// window draws with now. Returns false when the page's thread ended.
#[cfg(feature = "window")]
fn tell_changes(gfx: &mut Gfx, back: &Sender<ToPage>, host: &EventLoopProxy<HostEvent>) -> bool {
    if let Some(wanted) = gfx.wanted() {
        _ = host.send_event(HostEvent::Surface(wanted));
    }
    let Some(now) = gfx.changed() else { return true };
    // The window's thread first: the page's may ask it for a window drawn with this.
    _ = host.send_event(HostEvent::Drawing(now.surfaces));
    back.send(ToPage::Gpu(now.gpu, now.reopen)).is_ok()
}

/// Applies a frame's change to the mirror and uploads it. Returns false when the page's thread ended.
fn take_in(gfx: &mut Gfx, mirror: &mut Mirror, frame: &mut Frame, back: &Sender<ToPage>) -> Result<bool, String> {
    if frame.fresh {
        *mirror = Mirror::new();
        gfx.forget_glyphs();
    }
    mirror.apply(&frame.delta);
    let change = change_of(&mirror.list, &frame.delta);
    gfx.prepare(change, &mut mirror.glyphs, &mut frame.textures)?;
    // The perf overlay hears what the renderer did with the frame, after it recorded the frame.
    // The inspector does too.
    if frame.is_watched()
        && let (Some(page_frame), Some(note)) = (frame.page_frame, gfx.render_note())
        && back.send(ToPage::Rendered(page_frame, note)).is_err()
    {
        return Ok(false);
    }
    gfx.prepare_perf(&frame.perf)?;
    #[cfg(feature = "inspector")]
    gfx.prepare_inspector(&mut frame.inspector)?;
    Ok(true)
}
