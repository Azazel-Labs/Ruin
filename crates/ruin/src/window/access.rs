//! Screen readers (feature `access`): the page's accessibility tree, given to the platform's accessibility API
//! through AccessKit. The adapter lives with the window, on the window's thread; the page's side builds the tree
//! after each update that may have changed it, while an assistive tool is listening, and runs the actions it asks
//! for before the next.

use accesskit::{ActionHandler, ActionRequest, ActivationHandler, Affine, DeactivationHandler, TreeUpdate, Vec2};
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoopProxy};
use winit::window::Window;

use crate::document::{AccessTree, Damage, Document, User};
use crate::window::pipeline::HostEvent;

/// What the platform's accessibility API told the window: a tool started listening, wants an action, or stopped.
#[derive(Clone, Debug)]
pub(crate) enum AccessEvent {
    Wanted,
    Action(ActionRequest),
    Off,
}

/// The window's side: AccessKit's adapter for it. Made before the window is first shown, as AccessKit asks.
pub(crate) struct Adapter(accesskit_winit::Adapter);

/// Sends what the platform asks to the window's event loop. AccessKit may call these on any thread.
struct Tell(EventLoopProxy<HostEvent>);

impl ActivationHandler for Tell {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        // The page may be on another thread: it sends the whole tree with its next frame.
        _ = self.0.send_event(HostEvent::Access(AccessEvent::Wanted));
        None
    }
}

impl ActionHandler for Tell {
    fn do_action(&mut self, request: ActionRequest) {
        _ = self.0.send_event(HostEvent::Access(AccessEvent::Action(request)));
    }
}

impl DeactivationHandler for Tell {
    fn deactivate_accessibility(&mut self) {
        _ = self.0.send_event(HostEvent::Access(AccessEvent::Off));
    }
}

impl Adapter {
    /// Makes the adapter for `window`, which must not have been shown yet, then shows it. AccessKit's for Android
    /// works in a GameActivity only, and stops the app in another, so there's none in a NativeActivity.
    pub(crate) fn open(
        event_loop: &ActiveEventLoop,
        window: &Window,
        proxy: &EventLoopProxy<HostEvent>,
    ) -> Option<Adapter> {
        if cfg!(all(target_os = "android", not(feature = "android-game-activity"))) {
            eprintln!("screen readers can't read this app: AccessKit needs Ruin's feature `android-game-activity`");
            return None;
        }
        let adapter = accesskit_winit::Adapter::with_direct_handlers(
            event_loop,
            window,
            Tell(proxy.clone()),
            Tell(proxy.clone()),
            Tell(proxy.clone()),
        );
        window.set_visible(true);
        Some(Adapter(adapter))
    }

    /// Lets the adapter see a window event (focus, size, position), before the page does.
    pub(crate) fn event(&mut self, window: &Window, event: &WindowEvent) {
        self.0.process_event(window, event);
    }

    /// Hands the platform a tree update from the page.
    pub(crate) fn update(&mut self, update: TreeUpdate) {
        self.0.update_if_active(|| update);
    }
}

/// The page's side: whether a tool is listening, the tree it was last sent, and the actions it asked for.
#[derive(Default)]
pub(crate) struct PageAccess {
    on: bool,
    sent: Option<(AccessTree, Affine)>,
    actions: Vec<ActionRequest>,
    /// An action ran since the tree was last sent.
    acted: bool,
    /// Where updates go when the page runs on a thread of its own: the window's event loop.
    send: Option<EventLoopProxy<HostEvent>>,
}

impl PageAccess {
    /// Sends each update to the window's thread instead of handing it back.
    pub(crate) fn send_to(&mut self, proxy: EventLoopProxy<HostEvent>) {
        self.send = Some(proxy);
    }

    pub(crate) fn hear(&mut self, event: AccessEvent) {
        match event {
            // A tool that starts listening, again or for the first time, is sent the whole tree.
            AccessEvent::Wanted => {
                self.on = true;
                self.sent = None;
            }
            AccessEvent::Action(request) => self.actions.push(request),
            AccessEvent::Off => {
                self.on = false;
                self.sent = None;
                self.actions.clear();
            }
        }
    }

    /// Runs the actions asked for since the last frame, before the page's update.
    pub(crate) fn act(&mut self, doc: &mut Document) {
        for request in self.actions.drain(..) {
            doc.accesskit_action(User::FIRST, &request);
            self.acted = true;
        }
    }

    /// The update to send after the page's update, if a tool is listening and the tree may have changed: the
    /// frame was damaged, an action ran, the focus moved, or the page moved in the window. `scale` is device
    /// pixels to a CSS pixel and `scroll` how far the window scrolled the page, in CSS pixels.
    pub(crate) fn update(&mut self, doc: &Document, damage: &Damage, scale: f32, scroll: f32) -> Option<TreeUpdate> {
        if !self.on {
            return None;
        }
        let transform = Affine::scale(scale as f64) * Affine::translate(Vec2::new(0.0, -scroll as f64));
        if let Some((tree, at)) = &self.sent {
            let still = matches!(damage, Damage::None)
                && !self.acted
                && *at == transform
                && tree.focus() == doc.focused(User::FIRST);
            if still {
                return None;
            }
        }
        profiling::scope!("ruin access tree");
        self.acted = false;
        let tree = doc.access_tree(User::FIRST);
        let update = match &self.sent {
            Some((before, _)) => tree.accesskit_changes(before, transform),
            None => tree.to_accesskit(transform),
        };
        self.sent = Some((tree, transform));
        match &self.send {
            Some(proxy) => {
                _ = proxy.send_event(HostEvent::AccessUpdate(Box::new(update)));
                None
            }
            None => Some(update),
        }
    }
}
