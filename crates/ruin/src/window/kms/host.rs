//! The loop around the page: this thread has the seat, the screen and the input devices, draws the frames the page's
//! thread records and shows them, and passes the input on. It only wakes for one of them, or for a time one's due.

use std::os::fd::{AsFd, OwnedFd};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::JoinHandle;
use std::time::Instant;

use rustix::event::{EventfdFlags, PollFd, PollFlags, Timespec, eventfd, poll};

use super::arrow::Arrow;
use super::copy::{Picture, Rect};
use super::devices::{Devices, Heard};
use super::screen::Screen;
use super::seat::Seat;
use super::{Asks, scale_for};
use crate::document::{Mirror, ScreenDensity};
use crate::window::gfx::View;
use crate::window::input::Input;
use crate::window::pipeline::{Frame, ToPage, page_thread};
use crate::window::software::{Layers, change_of};
use crate::window::{Page, RepaintHandle};

/// What this thread hears from the page's.
enum ToHost {
    Frame(Box<Frame>),
    /// The inspector wants a window of its own, which there's none of here.
    #[cfg(feature = "inspector")]
    Window(u64),
    /// The page's thread ended: it closed, or stopped with a panic.
    Closed,
}

/// Wakes this thread from any other.
struct Bell(OwnedFd);

impl Bell {
    fn new() -> Result<Bell, String> {
        let fd = eventfd(0, EventfdFlags::NONBLOCK | EventfdFlags::CLOEXEC);
        fd.map(Bell).map_err(|e| format!("no eventfd: {e}"))
    }

    fn ring(&self) {
        // It only fails when it's rung already, more often than a u64 counts.
        _ = rustix::io::write(&self.0, &1u64.to_ne_bytes());
    }

    fn stop(&self) {
        _ = rustix::io::read(&self.0, &mut [0u8; 8]);
    }
}

/// The page's thread's end of the line. Dropped however the thread ends, a panic too, so this one never waits on a
/// page that's gone.
struct Line {
    to: Sender<ToHost>,
    bell: Arc<Bell>,
}

impl Line {
    fn send(&self, message: ToHost) -> bool {
        let sent = self.to.send(message).is_ok();
        self.bell.ring();
        sent
    }
}

impl Drop for Line {
    fn drop(&mut self) {
        self.send(ToHost::Closed);
    }
}

/// Shows the page on the screen until it closes.
pub(crate) fn run(page: Box<Page>) -> Result<(), String> {
    let options = page.options.kms.clone();
    if options.scale.is_some_and(|s| !s.is_finite() || s <= 0.0) {
        return Err(format!("a scale of {:?} shows nothing", options.scale));
    }
    let seat = Seat::open()?;
    let screen = Screen::open(&seat, &options)?;
    let scale = options.scale.unwrap_or_else(|| scale_for(screen.size, screen.mm));
    let devices = Devices::open(&seat, screen.size, scale, &options.keyboard, page.app.on)?;
    let bell = Arc::new(Bell::new()?);
    let repaint = page.options.repaint.clone();
    let _binding = repaint
        .as_ref()
        .map(|handle| {
            let bell = bell.clone();
            handle.bind(move || bell.ring())
        })
        .transpose()?;
    let density = screen
        .mm
        .and_then(|mm| ScreenDensity::of_size(screen.size, (mm.0 as f32, mm.1 as f32), scale))
        .unwrap_or_else(|| ScreenDensity::guessed(ScreenDensity::CSS_INCH));
    let opened = Input::Resized {
        size: screen.size,
        scale,
        density,
    };
    let drawing = Drawing {
        mirror: Mirror::new(),
        layers: Layers::new(page.options.canvases.clone()),
        view: None,
        scale,
        flat: Vec::new(),
        shown: Vec::new(),
    };
    let (thread, inbox, frames) = start(page, opened, bell.clone())?;
    let mut host = Host {
        consoles: !options.no_console_switch,
        seat,
        screen,
        devices,
        drawing,
        arrow: Arrow::new(scale),
        no_arrow: false,
        inbox,
        frames,
        bell,
        repaint,
        waiting: Vec::new(),
        drawn: false,
        arrow_at: None,
        away: false,
    };
    let result = host.run();
    // Done when it's told, or when it hears nothing can tell it anything any more.
    _ = host.inbox.send(ToPage::Close);
    drop(host);
    match thread.join() {
        Ok(()) => result,
        Err(_) => result.and(Err("the page's thread stopped with a panic".to_owned())),
    }
}

/// Starts the page's thread: what to tell it, and what it tells.
#[allow(clippy::type_complexity)]
fn start(
    page: Box<Page>,
    opened: Input,
    bell: Arc<Bell>,
) -> Result<(JoinHandle<()>, Sender<ToPage>, Receiver<ToHost>), String> {
    let (inbox, page_inbox) = mpsc::channel();
    let (to, frames) = mpsc::channel();
    // Only the document and what it starts with cross threads, as with a window.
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
    let line = Line { to, bell };
    let thread = std::thread::Builder::new()
        .name("ruin page".into())
        .spawn(move || {
            profiling::register_thread!("ruin page");
            let line = line;
            let mut page = Page::new(path, options, doc);
            page.watched = watched;
            page.set_make(make);
            page.input(opened);
            let wish = |_wish: Option<u64>| {
                #[cfg(feature = "inspector")]
                if let Some(opening) = _wish {
                    line.send(ToHost::Window(opening));
                }
            };
            page_thread(page, &page_inbox, &|frame| line.send(ToHost::Frame(frame)), &wish);
        })
        .map_err(|e| e.to_string())?;
    Ok((thread, inbox, frames))
}

struct Host {
    /// The user may go to another console.
    consoles: bool,
    seat: Seat,
    screen: Screen,
    devices: Devices,
    drawing: Drawing,
    arrow: Arrow,
    /// The page wants no arrow.
    no_arrow: bool,
    inbox: Sender<ToPage>,
    frames: Receiver<ToHost>,
    bell: Arc<Bell>,
    repaint: Option<RepaintHandle>,
    /// Frames taken in and not yet on the screen. They go back to the page once they are, so it records them as fast
    /// as the screen shows them, and none while another console has it.
    #[allow(clippy::vec_box, reason = "the page's thread hands boxes over, and gets them back")]
    waiting: Vec<Box<Frame>>,
    /// The picture on the screen is the one last drawn.
    drawn: bool,
    /// Where the arrow is on the screen.
    arrow_at: Option<(f32, f32)>,
    /// Another console is shown.
    away: bool,
}

impl Host {
    fn run(&mut self) -> Result<(), String> {
        let seat = self.seat.fd()?;
        loop {
            self.seat.hear()?;
            self.change_console()?;
            if !self.hear_page()? {
                return Ok(());
            }
            let now = Instant::now();
            if let Some(repaint) = &self.repaint
                && repaint.take_due(now)
            {
                _ = self.inbox.send(ToPage::Input(Input::Redraw));
            }
            self.with_devices(|devices, heard| {
                devices.repeat(now, heard);
                Ok(())
            })?;
            self.show(now)?;
            self.wait(&seat)?;
        }
    }

    /// Takes in the page's frames. Returns false once it's closed.
    fn hear_page(&mut self) -> Result<bool, String> {
        while let Ok(message) = self.frames.try_recv() {
            match message {
                ToHost::Frame(mut frame) => {
                    let Asks { no_arrow, keyboard } = std::mem::take(&mut frame.asks);
                    self.no_arrow = no_arrow;
                    if let Some(names) = keyboard {
                        self.devices.change_keyboard(&names);
                    }
                    self.drawing.take_in(&mut frame)?;
                    self.waiting.push(frame);
                }
                #[cfg(feature = "inspector")]
                ToHost::Window(generation) => {
                    let error = "there are no windows here".to_owned();
                    let failed = crate::window::inspector::InspectorEvent::Failed { generation, error };
                    _ = self.inbox.send(ToPage::Inspector(failed));
                }
                ToHost::Closed => return Ok(false),
            }
        }
        Ok(true)
    }

    /// Lets go of the screen and the devices when another console is shown, and takes them again after.
    fn change_console(&mut self) -> Result<(), String> {
        let away = !self.seat.shown();
        if away == self.away {
            return Ok(());
        }
        self.away = away;
        if away {
            self.with_devices(|devices, heard| devices.pause(heard))?;
            self.seat.give_way();
        } else {
            self.screen.shown_again();
            self.drawn = false;
            self.with_devices(|devices, heard| devices.resume(heard))?;
        }
        Ok(())
    }

    /// Has the devices tell the page something, and goes to the console they ask for.
    fn with_devices(
        &mut self,
        tell: impl FnOnce(&mut Devices, &mut Heard<'_>) -> Result<(), String>,
    ) -> Result<(), String> {
        let inbox = &self.inbox;
        let mut heard = Heard {
            // A page that's gone says so itself.
            page: &mut |input| _ = inbox.send(ToPage::Input(input)),
            console: None,
        };
        tell(&mut self.devices, &mut heard)?;
        if let Some(console) = heard.console.filter(|_| self.consoles) {
            self.seat.show_console(console);
        }
        Ok(())
    }

    /// Draws what's new and puts it on the screen, if the screen's ready for it.
    fn show(&mut self, now: Instant) -> Result<(), String> {
        let arrow_at = self.devices.arrow().filter(|_| !self.no_arrow);
        let new = !self.waiting.is_empty() || !self.drawn || arrow_at != self.arrow_at;
        if self.away || !new || self.drawing.view.is_none() || !self.screen.ready(now) {
            return Ok(());
        }
        if !self.waiting.is_empty() {
            self.drawing.draw();
        }
        let arrow = arrow_at.map(|at| (&self.arrow, at));
        let shown = self.screen.show(self.drawing.picture(), &self.drawing.shown, arrow)?;
        // Its buffers know what changed from here on, shown or not.
        self.drawing.shown.clear();
        self.drawn = shown;
        if shown {
            self.arrow_at = arrow_at;
        }
        for frame in self.waiting.drain(..) {
            _ = self.inbox.send(ToPage::Spare(frame));
        }
        Ok(())
    }

    /// Sleeps until something happens: the seat, the keyboard or mouse, the screen or the page's thread.
    fn wait(&mut self, seat: &OwnedFd) -> Result<(), String> {
        let now = Instant::now();
        let due = [
            self.devices.deadline(),
            self.screen.deadline(now).filter(|_| !self.away),
            self.repaint.as_ref().and_then(RepaintHandle::deadline),
        ];
        let until = due.into_iter().flatten().min().map(|at| {
            let left = at.saturating_duration_since(now);
            Timespec {
                tv_sec: left.as_secs().min(3600) as _,
                tv_nsec: left.subsec_nanos() as _,
            }
        });
        let devices = self.devices.fd();
        let screen = self.screen.fd();
        let mut fds = [
            PollFd::from_borrowed_fd(seat.as_fd(), PollFlags::IN),
            PollFd::from_borrowed_fd(self.bell.0.as_fd(), PollFlags::IN),
            PollFd::from_borrowed_fd(devices, PollFlags::IN),
            PollFd::from_borrowed_fd(screen, PollFlags::IN),
        ];
        match poll(&mut fds, until.as_ref()) {
            Ok(_) | Err(rustix::io::Errno::INTR) => {}
            Err(e) => return Err(format!("waiting for input: {e}")),
        }
        let [seat, bell, devices, screen] = fds.map(|fd| fd.revents());
        if seat.contains(PollFlags::HUP) {
            return Err("the service that lends the screen and keyboard is gone".to_owned());
        }
        if bell.contains(PollFlags::IN) {
            self.bell.stop();
            if let Some(repaint) = &self.repaint {
                repaint.acknowledge();
            }
        }
        if screen.contains(PollFlags::IN) {
            self.screen.hear();
        }
        // While another console is shown there are none to read.
        if devices.contains(PollFlags::IN) && !self.away {
            self.with_devices(|devices, heard| devices.read(heard))?;
        }
        Ok(())
    }
}

/// The page's picture: the display list as the page's thread sent it, drawn by the CPU.
struct Drawing {
    mirror: Mirror,
    layers: Layers,
    view: Option<View>,
    scale: f32,
    /// The picture with the perf overlay or the inspector over it, while there's one.
    flat: Vec<u32>,
    /// What changed in the picture since the screen was last given it.
    shown: Vec<Rect>,
}

impl Drawing {
    fn take_in(&mut self, frame: &mut Frame) -> Result<(), String> {
        if frame.fresh {
            self.mirror = Mirror::new();
            self.layers.forget();
        }
        self.mirror.apply(&frame.delta);
        self.layers.prepare(change_of(&self.mirror.list, &frame.delta))?;
        // The app's textures are the GPU's, which draws nothing here.
        #[cfg(feature = "window")]
        frame.textures.set.clear();
        self.layers.prepare_perf(&frame.perf)?;
        #[cfg(feature = "inspector")]
        self.layers.prepare_inspector(&frame.inspector)?;
        self.view = Some(frame.view);
        Ok(())
    }

    fn draw(&mut self) {
        let Some(view) = self.view else { return };
        let was_covered = !self.flat.is_empty();
        let image = self
            .layers
            .draw(&self.mirror.list, &mut self.mirror.glyphs, view, self.scale);
        let whole = (0, 0, image.width, image.height);
        self.flat.clear();
        if self.layers.covered() {
            let pixels = self.layers.picture().pixels.as_chunks::<4>().0;
            self.flat
                .extend(pixels.iter().map(|p| u32::from_be_bytes([0, p[0], p[1], p[2]])));
            self.layers.cover(&mut self.flat, view.0);
        }
        if was_covered || !self.flat.is_empty() {
            self.shown = vec![whole];
        } else {
            self.shown.extend(self.layers.redrawn());
        }
    }

    fn picture(&self) -> Picture<'_> {
        if self.flat.is_empty() {
            Picture::Image(self.layers.picture())
        } else {
            Picture::Flat(&self.flat)
        }
    }
}

#[cfg(test)]
mod tests;
