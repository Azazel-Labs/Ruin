//! The screen, through the kernel's display interface (DRM/KMS): the card and connector it's on, its resolution, and
//! two buffers in memory, one shown while the other's drawn on.

use ruin_css::sort::Sort as _;
use std::io::{self, ErrorKind};
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use drm::buffer::{Buffer, DrmFourcc};
use drm::control::dumbbuffer::DumbBuffer;
use drm::control::{Device as Control, Mode, ModeTypeFlags, PageFlipFlags, connector, crtc, framebuffer};
use drm::{Device as _, DriverCapability};

use super::arrow::Arrow;
use super::copy::{Picture, Rect, copy, lay};
use super::seat::Seat;
use super::{Kms, ScreenMode};

/// How long the screen's given to show a buffer before it's asked again: more than any screen takes.
const LATE: Duration = Duration::from_secs(1);
/// How long until a screen that refused is asked again, and how often it may refuse while it's plugged in.
const AGAIN: Duration = Duration::from_millis(100);
const REFUSALS: u32 = 30;
/// More pieces than this changed: the whole picture is copied.
const PIECES: usize = 64;

struct Card(OwnedFd);

impl AsFd for Card {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.0.as_fd()
    }
}

impl drm::Device for Card {}
impl Control for Card {}

/// A buffer the screen can show.
struct Back {
    buffer: DumbBuffer,
    framebuffer: framebuffer::Handle,
    /// What changed in the picture since it was last drawn on.
    stale: Vec<Rect>,
    /// Where the arrow's drawn on it.
    arrow: Option<Rect>,
}

pub(super) struct Screen {
    card: Card,
    /// In device pixels.
    pub(super) size: (u32, u32),
    /// How big it is, in millimeters, if it says.
    pub(super) mm: Option<(u32, u32)>,
    connector: connector::Handle,
    crtc: crtc::Handle,
    mode: Mode,
    backs: Vec<Back>,
    next: usize,
    /// The mode is set and one of our buffers is on the screen.
    set: bool,
    /// Since when a buffer's waiting to be shown.
    waiting: Option<Instant>,
    /// When the screen is asked again, if not before, and how often it refused in a row.
    again: Option<Instant>,
    refusals: u32,
    seat: Seat,
    device: Option<libseat::Device>,
}

impl Screen {
    /// Opens the screen the options ask for, or the first plugged in.
    pub(super) fn open(seat: &Seat, options: &Kms) -> Result<Screen, String> {
        let cards = match &options.card {
            Some(card) => vec![card.clone()],
            None => cards()?,
        };
        let mut why = Vec::new();
        for path in cards {
            match Screen::on(&path, seat, options) {
                Ok(screen) => return Ok(screen),
                Err(e) => why.push(format!("{}: {e}", path.display())),
            }
        }
        if why.is_empty() {
            why.push("there's no graphics card in /dev/dri".to_owned());
        }
        Err(format!("no screen to show the page on: {}", why.join("; ")))
    }

    fn on(path: &Path, seat: &Seat, options: &Kms) -> Result<Screen, String> {
        let (fd, device) = seat.open_device(path).map_err(|e| format!("can't open it: {e}"))?;
        let card = Card(fd);
        let (info, mode, crtc) = match find(&card, options) {
            Ok(found) => found,
            Err(e) => {
                seat.close(device);
                return Err(e);
            }
        };
        let size = (u32::from(mode.size().0), u32::from(mode.size().1));
        // From here on dropping it gives everything back.
        let mut screen = Screen {
            card,
            size,
            mm: info.size(),
            connector: info.handle(),
            crtc,
            mode,
            backs: Vec::with_capacity(2),
            next: 0,
            set: false,
            waiting: None,
            again: None,
            refusals: 0,
            seat: seat.clone(),
            device: Some(device),
        };
        for _ in 0..2 {
            screen
                .add_back()
                .map_err(|e| format!("it has no memory for a {}x{} picture: {e}", size.0, size.1))?;
        }
        Ok(screen)
    }

    fn add_back(&mut self) -> io::Result<()> {
        let buffer = self.card.create_dumb_buffer(self.size, DrmFourcc::Xrgb8888, 32)?;
        let framebuffer = match self.card.add_framebuffer(&buffer, 24, 32) {
            Ok(f) => f,
            Err(e) => {
                _ = self.card.destroy_dumb_buffer(buffer);
                return Err(e);
            }
        };
        self.backs.push(Back {
            buffer,
            framebuffer,
            stale: vec![self.whole()],
            arrow: None,
        });
        Ok(())
    }

    pub(super) fn whole(&self) -> Rect {
        (0, 0, self.size.0, self.size.1)
    }

    pub(super) fn fd(&self) -> BorrowedFd<'_> {
        self.card.as_fd()
    }

    /// Whether there's a buffer to draw on, and the screen will take it.
    pub(super) fn ready(&mut self, now: Instant) -> bool {
        if self.waiting.is_some_and(|since| now >= since + LATE) {
            // It never said it was shown: the mode's set afresh.
            self.waiting = None;
            self.set = false;
        }
        self.waiting.is_none() && self.again.is_none_or(|at| now >= at)
    }

    /// When a screen that isn't ready is, if it says nothing before.
    pub(super) fn deadline(&self, now: Instant) -> Option<Instant> {
        let at = self.waiting.map(|since| since + LATE).or(self.again);
        at.filter(|at| *at > now)
    }

    /// Hears from the card, which has something to say: the last buffer is shown.
    pub(super) fn hear(&mut self) {
        if let Ok(events) = self.card.receive_events()
            && events
                .into_iter()
                .any(|e| matches!(e, drm::control::Event::PageFlip(_)))
        {
            self.waiting = None;
        }
    }

    /// Our console is shown again, with the screen as another left it.
    pub(super) fn shown_again(&mut self) {
        self.set = false;
        self.waiting = None;
        self.again = None;
        self.refusals = 0;
        let whole = self.whole();
        for back in &mut self.backs {
            back.stale = vec![whole];
        }
    }

    /// Puts `picture` on the screen, which changed in `changed` since it was last given, with the arrow's tip where
    /// `arrow` says. Returns false when the screen wouldn't have it, to be asked again.
    pub(super) fn show(
        &mut self,
        picture: Picture<'_>,
        changed: &[Rect],
        arrow: Option<(&Arrow, (f32, f32))>,
    ) -> Result<bool, String> {
        profiling::scope!("ruin present");
        let whole = self.whole();
        for back in &mut self.backs {
            back.stale.extend_from_slice(changed);
            if back.stale.len() > PIECES {
                back.stale = vec![whole];
            }
        }
        let size = self.size;
        let back = &mut self.backs[self.next];
        // What the arrow was over comes back.
        back.stale.extend(back.arrow.take());
        let pitch = back.buffer.pitch() as usize;
        let mut memory = self
            .card
            .map_dumb_buffer(&mut back.buffer)
            .map_err(|e| format!("the screen's memory: {e}"))?;
        for rect in back.stale.drain(..) {
            copy(picture, size, rect, &mut memory, pitch);
        }
        if let Some((arrow, at)) = arrow {
            back.arrow = lay(arrow, at, picture, size, &mut memory, pitch);
        }
        drop(memory);
        let framebuffer = back.framebuffer;
        let shown = self.give(framebuffer)?;
        if shown {
            self.next = (self.next + 1) % self.backs.len();
        }
        Ok(shown)
    }

    /// Gives the screen a buffer, to be shown when its next picture's due.
    fn give(&mut self, buffer: framebuffer::Handle) -> Result<bool, String> {
        self.again = None;
        let flip = match self.set {
            true => self.card.page_flip(self.crtc, buffer, PageFlipFlags::EVENT, None),
            false => Err(ErrorKind::Unsupported.into()),
        };
        let why = match flip {
            Ok(()) => {
                self.waiting = Some(Instant::now());
                self.refusals = 0;
                return Ok(true);
            }
            Err(e) if refused_for_now(&e) => e,
            // The mode's to be set, on a screen that isn't showing ours, or won't change to the buffer without it.
            Err(_) => match self
                .card
                .set_crtc(self.crtc, Some(buffer), (0, 0), &[self.connector], Some(self.mode))
            {
                Ok(()) => {
                    // It doesn't say when it's shown: that's about as long as a picture lasts.
                    self.again = Some(Instant::now() + Duration::from_millis(16));
                    self.set = true;
                    self.refusals = 0;
                    return Ok(true);
                }
                Err(e) => {
                    self.set = false;
                    e
                }
            },
        };
        self.again = Some(Instant::now() + AGAIN);
        // Another console has the screen before the seat says so, and a screen may be unplugged for a while.
        if why.kind() != ErrorKind::PermissionDenied && self.plugged_in() {
            self.refusals += 1;
            if self.refusals > REFUSALS {
                return Err(format!("the screen won't show the page: {why}"));
            }
        }
        Ok(false)
    }

    fn plugged_in(&self) -> bool {
        self.card
            .get_connector(self.connector, false)
            .is_ok_and(|c| c.state() == connector::State::Connected)
    }
}

#[cfg(test)]
impl Screen {
    /// Whether a buffer has yet to be shown.
    pub(super) fn waiting(&self) -> bool {
        self.waiting.is_some()
    }

    /// What the kernel says is on the screen: 0xRRGGBB pixels, if it's one of our buffers.
    pub(super) fn on_screen(&mut self) -> Option<Vec<u32>> {
        let shown = self.card.get_crtc(self.crtc).ok()?.framebuffer()?;
        let back = self.backs.iter_mut().find(|b| b.framebuffer == shown)?;
        let pitch = back.buffer.pitch() as usize;
        let memory = self.card.map_dumb_buffer(&mut back.buffer).ok()?;
        let across = self.size.0 as usize * 4;
        let rows = memory.chunks(pitch).take(self.size.1 as usize);
        Some(
            rows.flat_map(|row| row[..across].as_chunks::<4>().0)
                .map(|p| u32::from_le_bytes(*p) & 0xff_ffff)
                .collect(),
        )
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        for back in self.backs.drain(..) {
            _ = self.card.destroy_framebuffer(back.framebuffer);
            _ = self.card.destroy_dumb_buffer(back.buffer);
        }
        if let Some(device) = self.device.take() {
            self.seat.close(device);
        }
    }
}

/// Another console's shown, or the screen's still at the last buffer: setting the mode wouldn't help.
fn refused_for_now(e: &io::Error) -> bool {
    matches!(e.kind(), ErrorKind::PermissionDenied | ErrorKind::ResourceBusy)
}

/// The graphics cards, in the kernel's order.
fn cards() -> Result<Vec<PathBuf>, String> {
    let number = |p: &Path| p.file_name()?.to_str()?.strip_prefix("card")?.parse::<u32>().ok();
    let mut cards: Vec<_> = std::fs::read_dir("/dev/dri")
        .map_err(|e| format!("no screen to show the page on: the kernel has no graphics card (/dev/dri: {e})"))?
        .flatten()
        .filter_map(|entry| Some((number(&entry.path())?, entry.path())))
        .collect();
    cards.order();
    Ok(cards.into_iter().map(|(_, path)| path).collect())
}

/// The screen on `card` the options ask for, its resolution, and what in the card draws it.
fn find(card: &Card, options: &Kms) -> Result<(connector::Info, Mode, crtc::Handle), String> {
    if !matches!(card.get_driver_capability(DriverCapability::DumbBuffer), Ok(1)) {
        return Err("it shows no pictures the CPU draws".to_owned());
    }
    let resources = card
        .resource_handles()
        .map_err(|e| format!("it has no screens ({e})"))?;
    let mut names = Vec::new();
    let mut found = None;
    for &handle in resources.connectors() {
        let Ok(info) = card.get_connector(handle, true) else {
            continue;
        };
        let name = format!("{}-{}", info.interface().as_str(), info.interface_id());
        let on = info.state() == connector::State::Connected && !info.modes().is_empty();
        let wanted = options.output.as_ref().is_none_or(|w| *w == name);
        names.push(if on { format!("{name} (plugged in)") } else { name });
        if on && wanted && found.is_none() {
            found = Some(info);
        }
    }
    let info = found.ok_or_else(|| match &options.output {
        Some(wanted) => format!("{wanted} isn't plugged in, of {}", names.join(", ")),
        None => format!("nothing is plugged into {}", names.join(", ")),
    })?;
    let mode = pick_mode(info.modes(), options.mode)?;
    // What draws the screen already, or else the first that can.
    let drawing = info.current_encoder().and_then(|e| card.get_encoder(e).ok()?.crtc());
    let able = || {
        let encoders = info.encoders().iter().filter_map(|&e| card.get_encoder(e).ok());
        encoders.flat_map(|e| resources.filter_crtcs(e.possible_crtcs())).next()
    };
    let crtc = drawing
        .or_else(able)
        .ok_or("it has nothing free to draw the screen with")?;
    Ok((info, mode, crtc))
}

fn pick_mode(modes: &[Mode], wanted: Option<ScreenMode>) -> Result<Mode, String> {
    let Some(w) = wanted else {
        let preferred = modes.iter().find(|m| m.mode_type().contains(ModeTypeFlags::PREFERRED));
        return Ok(*preferred.unwrap_or(&modes[0]));
    };
    let size = |m: &Mode| (u32::from(m.size().0), u32::from(m.size().1));
    let found = modes
        .iter()
        .find(|m| size(m) == (w.width, w.height) && w.hz.is_none_or(|hz| hz == m.vrefresh()));
    found.copied().ok_or_else(|| {
        let has: Vec<_> = modes
            .iter()
            .map(|m| format!("{}x{} at {} Hz", size(m).0, size(m).1, m.vrefresh()))
            .collect();
        let hz = w.hz.map_or(String::new(), |hz| format!(" at {hz} Hz"));
        format!(
            "the screen has no {}x{}{hz}, only {}",
            w.width,
            w.height,
            has.join(", ")
        )
    })
}
