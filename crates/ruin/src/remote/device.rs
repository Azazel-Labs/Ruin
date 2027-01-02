//! The device's side: [`Device`], beside the pages it shows.

use crate::document::{Document, NodeId, RenderNote};
use crate::render::capture::CAPTURE_VERSION;

use super::change::{Change, Changes};
use super::code::{new_code, same_code};
use super::message::{self, Ask, MOST_ASK, MOST_HELLO, PROTOCOL, Tell};
use super::packet::{Channel, MOST_PIECE};
use super::watch::Watching;
use super::{Abilities, DeviceInfo, Link, PageInfo, Refusal};

/// How many bytes a [`Device`] sends in one [`Device::poll`] unless told: 15 MB a second at 60 frames a second.
pub const BUDGET: usize = 256 * 1024;
/// How many wrong codes a [`Device`] hears before it answers nobody.
pub const GUESSES: u32 = 5;
/// How many bytes it reads in one: what a viewer asks is short.
const READ: usize = 64 * 1024;
/// How many asks it answers in one.
const ASKS: usize = 32;
/// The most asks of a page that wait for its next frame.
const WAITING: usize = 32;

/// The debug module in an app or a game: it answers a viewer on another computer about the pages the app shows.
///
/// It does nothing until a viewer comes, and nothing it does waits. Each frame, after the pages' updates, tell it of
/// each page ([`Device::follow`]) and then let it send and read ([`Device::poll`]):
///
/// ```
/// use ruin::remote::{Device, PageFrame, Viewer, ViewerEvent, pipe};
/// use ruin::{Damage, Document, Viewport};
///
/// # let (here, there) = pipe();
/// # let link = here;
/// // `link` is what the device has to the computer: `TcpHost::here(7878)?`, a serial port...
/// let mut device = Device::new("My game", link);
/// let mut hud = Document::from_html("hud.html", "<p>Health</p>");
/// let viewport = Viewport { width: 320.0, height: 180.0, auto_height: false };
/// # let mut viewer = Viewer::new(there, None);
/// # let mut pages = Vec::new();
/// # for _ in 0..3 {
///
/// // Each frame:
/// let damage = hud.update(viewport);
/// device.follow("hud", &mut hud, PageFrame::new(1.0).with_changed(damage != Damage::None));
/// hud.give_back_damage(damage);
/// device.poll();
/// # for event in viewer.poll() {
/// #     if let ViewerEvent::Connected = event { pages = viewer.pages().to_vec(); }
/// # }
/// # }
/// # assert_eq!((pages[0].name.as_str(), pages[0].size), ("hud", (320.0, 180.0)));
/// ```
pub struct Device {
    link: Box<dyn Link>,
    app: String,
    code: Option<String>,
    /// Wrong codes given since the code was made.
    wrong: u32,
    budget: usize,
    piece: usize,
    pages: Vec<Page>,
    next_page: u32,
    channel: Channel,
    visit: u64,
    greeted: bool,
    /// Pages came, went or changed size since the viewer heard of them.
    pages_changed: bool,
    /// What the viewer goes on looking at.
    watching: Option<Watching>,
    read_only: bool,
}

/// A page the app shows, and what was asked of it.
struct Page {
    info: PageInfo,
    asked: Vec<(u32, Wanted)>,
    /// The asks its next frame answers: its last update recorded what it touched.
    capturing: Vec<u32>,
    changes: Changes,
    /// The viewer changed it since its last update.
    touched: bool,
}

/// What a page's own frame answers.
enum Wanted {
    Capture,
    Pick { at: (f32, f32), painted: bool },
    Change(Option<NodeId>, Change),
    Undo,
}

/// A page's frame, as the app drew it or is about to.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct PageFrame {
    /// Whether the update changed anything: its damage wasn't [`crate::document::Damage::None`].
    pub changed: bool,
    /// Device pixels per CSS pixel.
    pub scale: f32,
}

impl PageFrame {
    /// A frame at `scale` device pixels per CSS pixel, that an update changed.
    pub fn new(scale: f32) -> PageFrame {
        PageFrame { changed: true, scale }
    }

    /// Whether the update changed anything: `damage != Damage::None`.
    pub fn with_changed(self, changed: bool) -> PageFrame {
        PageFrame { changed, ..self }
    }
}

impl std::fmt::Debug for Device {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Device")
            .field("app", &self.app)
            .field("pages", &self.pages.len())
            .field("connected", &self.greeted)
            .finish_non_exhaustive()
    }
}

impl Device {
    /// The debug module of the app called `app`, which hears viewers over `link`.
    pub fn new(app: &str, link: impl Link + 'static) -> Device {
        Device {
            visit: link.visit(),
            code: link.is_open_to_others().then(new_code),
            wrong: 0,
            link: Box::new(link),
            app: app.to_owned(),
            budget: BUDGET,
            piece: MOST_PIECE,
            pages: Vec::new(),
            next_page: 1,
            channel: Channel::new(MOST_HELLO),
            greeted: false,
            pages_changed: false,
            watching: None,
            read_only: false,
        }
    }

    /// The code a viewer has to give, on a link that others can reach ([`Link::is_open_to_others`]): the app shows it
    /// on the device's own screen, and whoever inspects it types it on the computer. `None` where there's no need of
    /// one.
    pub fn code(&self) -> Option<&str> {
        self.code.as_deref()
    }

    /// Whether wrong codes were given [`GUESSES`] times, after which no viewer is answered, whatever code it gives,
    /// until [`Device::renew_code`].
    pub fn is_locked(&self) -> bool {
        self.wrong >= GUESSES
    }

    /// Makes another code in place of the last, where there is one, and answers viewers that give it.
    pub fn renew_code(&mut self) {
        self.code = self.code.is_some().then(new_code);
        self.wrong = 0;
    }

    /// Sends at most `bytes` in each [`Device::poll`] ([`BUDGET`] until told), in pieces of at most a quarter of that:
    /// a big answer, such as a frame's capture, goes out over many frames, and the game keeps running. For a serial
    /// port, what it sends in a frame.
    pub fn set_budget(&mut self, bytes: usize) -> crate::Change {
        self.piece = (bytes / 4).clamp(64, MOST_PIECE);
        crate::Change::set(&mut self.budget, bytes.max(1))
    }

    /// Lets a viewer look at the pages, but not change them ([`super::Viewer::change`]), from the next one that comes.
    pub fn set_read_only(&mut self, on: bool) -> crate::Change {
        crate::Change::set(&mut self.read_only, on)
    }

    /// Whether a viewer is here.
    pub fn is_connected(&self) -> bool {
        self.greeted
    }

    /// Whether the viewer waits for a page's next frame: an app that draws only when something changes updates its
    /// pages again.
    pub fn wants_frame(&self) -> bool {
        let asked = |p: &Page| !p.asked.is_empty() || !p.capturing.is_empty() || p.touched;
        // An outline goes when the viewer does.
        let left = |p: &Page| self.watching.is_none() && p.changes.is_marked();
        self.pages.iter().any(|p| asked(p) || left(p)) || self.watching.as_ref().is_some_and(Watching::wants_frame)
    }

    #[cfg(test)]
    pub(super) fn waiting(&self) -> usize {
        self.channel.waiting()
    }

    /// Whether there's more to send than went out in the last [`Device::poll`]: an app that sleeps polls again soon.
    pub fn is_sending(&self) -> bool {
        self.greeted && self.channel.waiting() > 0
    }

    /// After an update of `page`, which the viewer sees as `name`: answers what the viewer asked of it. Does next to
    /// nothing while no viewer asks.
    pub fn follow(&mut self, name: &str, page: &mut Document, frame: PageFrame) {
        let size = page
            .current()
            .map_or((0.0, 0.0), |f| (f.viewport.width, f.viewport.height));
        let i = match self.pages.iter().position(|p| p.info.name == name) {
            Some(i) => i,
            None => {
                self.pages.push(Page {
                    info: PageInfo {
                        id: self.next_page,
                        name: name.to_owned(),
                        size,
                        scale: frame.scale,
                    },
                    asked: Vec::new(),
                    capturing: Vec::new(),
                    changes: Changes::default(),
                    touched: false,
                });
                self.next_page += 1;
                self.pages_changed = true;
                self.pages.len() - 1
            }
        };
        let p = &mut self.pages[i];
        if (p.info.size, p.info.scale) != (size, frame.scale) {
            (p.info.size, p.info.scale) = (size, frame.scale);
            self.pages_changed = true;
        }
        let watching = self.watching.as_mut().filter(|w| w.what.page == p.info.id);
        let mark = watching.as_ref().filter(|w| w.what.mark).and_then(|w| w.what.element);
        p.touched = p.changes.mark(page, mark);
        if !self.greeted {
            return;
        }
        if !p.capturing.is_empty() {
            let capture = page.capture_page(frame.scale);
            for number in p.capturing.drain(..) {
                self.channel.push(match &capture {
                    Some(capture) => message::captured(number, p.info.id, CAPTURE_VERSION, |w| capture.write(w)),
                    None => Tell::Failed("the page has no frame yet".to_owned()).write(number),
                });
            }
        }
        for (number, wanted) in p.asked.drain(..) {
            match wanted {
                Wanted::Capture => p.capturing.push(number),
                Wanted::Pick { at: (x, y), painted } => {
                    let node = if painted {
                        page.painted_at(x, y)
                    } else {
                        page.hit_test(x, y)
                    };
                    self.channel.push(Tell::Picked { page: p.info.id, node }.write(number));
                }
                Wanted::Change(node, change) => {
                    let done = match node {
                        Some(node) => p.changes.make(page, node, &change),
                        None => Err("there's no such element".to_owned()),
                    };
                    p.touched |= done.is_ok();
                    self.channel.push(match done {
                        Ok(()) => Tell::Changed { page: p.info.id }.write(number),
                        Err(why) => Tell::Failed(why).write(number),
                    });
                }
                Wanted::Undo => {
                    p.changes.undo(page);
                    p.touched = true;
                    self.channel.push(Tell::Changed { page: p.info.id }.write(number));
                }
            }
        }
        if !p.capturing.is_empty() {
            // The next update says what it touched.
            page.record_update_detail();
        }
        if let Some(w) = watching {
            profiling::scope!("ruin remote watch");
            w.follow(page, frame.changed, &mut self.channel);
        }
    }

    /// Tells it what a renderer on another thread did with update `frame` of the page called `name`, as
    /// [`Document::note_render_of`] returned it: a viewer that records the page's frames has it with the frame's. Notes
    /// made before the page's next [`Device::follow`] are found there without this, but an idle page may have none.
    pub fn note_render(&mut self, name: &str, page: &Document, frame: u64, note: RenderNote) {
        if let Some(w) = &mut self.watching
            && self
                .pages
                .iter()
                .any(|p| p.info.name == name && p.info.id == w.what.page)
        {
            w.note_render(page, frame, note);
        }
    }

    /// The page called `name` is gone.
    pub fn forget(&mut self, name: &str) {
        let Some(i) = self.pages.iter().position(|p| p.info.name == name) else {
            return;
        };
        let page = self.pages.remove(i);
        self.pages_changed = true;
        self.watching.take_if(|w| w.what.page == page.info.id);
        for number in page.asked.iter().map(|a| a.0).chain(page.capturing) {
            self.channel
                .push(Tell::Failed("the page is gone".to_owned()).write(number));
        }
    }

    /// Reads what the viewer asked and sends what fits: once a frame, after [`Device::follow`] for each page.
    pub fn poll(&mut self) {
        let read = self.channel.fill(&mut *self.link, READ);
        if self.link.visit() != self.visit {
            // Another viewer: nothing of the last one's is for it, but what it sent first may be here with it.
            self.visit = self.link.visit();
            self.forget_viewer();
        }
        let strict = self.link.is_reliable();
        for _ in 0..ASKS {
            match self.channel.next(strict) {
                Ok(Some(bytes)) => {
                    if !self.hear(&bytes) {
                        // What it's told goes out before it's let go.
                        _ = self.channel.flush(&mut *self.link, self.piece, self.budget);
                        self.let_go();
                        return;
                    }
                }
                Ok(None) => break,
                Err(_) => return self.let_go(),
            }
        }
        if read.is_err() {
            return self.let_go();
        }
        if self.greeted && std::mem::take(&mut self.pages_changed) {
            self.channel.push(Tell::Pages(self.page_list()).write(0));
        }
        if let Some(w) = self.watching.as_mut().filter(|_| self.greeted) {
            w.send(&mut self.channel);
        }
        if self.channel.flush(&mut *self.link, self.piece, self.budget).is_err() || self.channel.gave_up() {
            self.let_go();
        }
    }

    /// Takes in one message. False when the viewer is to be let go.
    fn hear(&mut self, bytes: &[u8]) -> bool {
        // On a link that damages bytes a damaged message was dropped before; this is one that never made sense.
        let Ok((number, ask)) = Ask::read(bytes) else {
            return !self.link.is_reliable();
        };
        let ask = match ask {
            Some(Ask::Hello { protocol, code }) => return self.greet(number, protocol, code.as_deref()),
            // Nothing is said to who hasn't said hello.
            _ if !self.greeted => return !self.link.is_reliable(),
            Some(ask) => ask,
            None => {
                self.fail(number, "this version of Ruin can't do that");
                return true;
            }
        };
        let (page, wanted) = match ask {
            Ask::Capture { page } => (page, Wanted::Capture),
            Ask::Pick { page, at, painted } => (page, Wanted::Pick { at, painted }),
            Ask::Change { .. } | Ask::Undo { .. } if self.read_only => {
                self.fail(number, "the app lets its pages be looked at, not changed");
                return true;
            }
            Ask::Change { page, node, change } => (page, Wanted::Change(node, change)),
            Ask::Undo { page } => (page, Wanted::Undo),
            Ask::Watch(what) => {
                if self.pages.iter().any(|p| p.info.id == what.page) {
                    self.watching = Some(Watching::new(number, what, self.watching.take()));
                } else {
                    self.watching = None;
                    // Page 0 is none: the viewer looks at nothing more.
                    if what.page != 0 {
                        self.fail(number, "there's no such page");
                    }
                }
                return true;
            }
            Ask::Hello { .. } => return true,
        };
        match self.pages.iter_mut().find(|p| p.info.id == page) {
            Some(p) if p.asked.len() < WAITING => p.asked.push((number, wanted)),
            Some(_) => self.fail(number, "too much was asked of the page at once"),
            None => self.fail(number, "there's no such page"),
        }
        true
    }

    fn fail(&mut self, number: u32, why: &str) {
        self.channel.push(Tell::Failed(why.to_owned()).write(number));
    }

    /// Answers a hello. False when it's refused.
    fn greet(&mut self, number: u32, protocol: u32, code: Option<&str>) -> bool {
        // On a link with no connections, another hello is another viewer, or the same one again.
        self.forget_asks();
        self.channel.forget();
        self.greeted = false;
        let refusal = if protocol != PROTOCOL {
            Some(Refusal::Protocol {
                device: PROTOCOL,
                ruin: env!("CARGO_PKG_VERSION").to_owned(),
            })
        } else {
            match (&self.code, code) {
                (None, _) => None,
                (Some(_), _) if self.is_locked() => Some(Refusal::Locked),
                (Some(_), None) => Some(Refusal::NeedsCode),
                (Some(wanted), Some(code)) => (!same_code(wanted, code)).then_some(Refusal::WrongCode),
            }
        };
        if let Some(why) = refusal {
            if why == Refusal::WrongCode {
                self.wrong += 1;
            }
            self.channel.push(Tell::Refused(why).write(number));
            return false;
        }
        self.greeted = true;
        self.link.greeted();
        self.channel.set_most(MOST_ASK);
        self.pages_changed = false;
        let info = DeviceInfo {
            protocol: PROTOCOL,
            ruin: env!("CARGO_PKG_VERSION").to_owned(),
            app: self.app.clone(),
            system: format!("{} ({})", std::env::consts::OS, std::env::consts::ARCH),
            can: Abilities(
                Abilities::CAPTURE.0 | Abilities::WATCH.0 | if self.read_only { 0 } else { Abilities::CHANGE.0 },
            ),
            pages: self.page_list(),
        };
        self.channel.push(Tell::Hello(info).write(number));
        true
    }

    fn page_list(&self) -> Vec<PageInfo> {
        self.pages.iter().map(|p| p.info.clone()).collect()
    }

    fn let_go(&mut self) {
        self.link.hang_up();
        self.visit = self.link.visit();
        self.forget_viewer();
        self.channel = Channel::new(MOST_HELLO);
    }

    fn forget_viewer(&mut self) {
        self.forget_asks();
        self.greeted = false;
        self.channel.forget();
        self.channel.set_most(MOST_HELLO);
    }

    fn forget_asks(&mut self) {
        for p in &mut self.pages {
            p.asked.clear();
            p.capturing.clear();
        }
        self.watching = None;
    }
}
