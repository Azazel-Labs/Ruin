//! The computer's side: [`Viewer`], which asks a device about its pages.

use crate::document::{NodeId, PageCapture};
use crate::outline::{Details, Line};
use crate::paint::capture::Reader;
use crate::render::capture::{CAPTURE_VERSION, FrameCapture};
use crate::render::{FrameReport, render_name};

use super::Change;
use super::message::{Ask, PROTOCOL, Tell};
use super::packet::{Channel, MOST_PIECE};
use super::{DeviceInfo, Happened, Link, PageInfo, Refusal, Watch};

/// The longest message a viewer takes: a page with big pictures is long.
const MOST: usize = 512 << 20;
/// How many bytes it reads and sends in one [`Viewer::poll`].
const READ: usize = 16 << 20;
const SEND: usize = 64 * 1024;
/// The widest and highest frame a viewer takes in, in device pixels, and the most pixels in one: a device that says
/// otherwise is broken or means harm, and the frame's picture is made here.
const MOST_SIDE: f32 = 32_768.0;
const MOST_PIXELS: f32 = 134_217_728.0;
/// The largest number a frame's shapes have, in its own pixels.
const FURTHEST: f32 = 1e7;

/// Which element [`Viewer::pick`] finds at a point.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PickBy {
    /// The one that takes the pointer there.
    Pointer,
    /// The one painted there, whether or not it takes the pointer.
    Paint,
}

ruin_css::when!(PickBy: Paint else Pointer);

/// The computer's end of a [`Link`]: it asks the app at the other end about its pages, and hears what it answers.
///
/// Nothing waits here either: ask, and [`Viewer::poll`] gives the answers as they come. `ruin capture --from` is a
/// small one, and `ruin::reflector::RemoteInspector` (feature `reflector`) a whole one.
pub struct Viewer {
    link: Box<dyn Link>,
    code: Option<String>,
    channel: Channel,
    next: u32,
    device: Option<DeviceInfo>,
    closed: bool,
}

/// What a [`Viewer`] heard.
#[derive(Debug)]
#[non_exhaustive]
pub enum ViewerEvent {
    /// The device answered: [`Viewer::device`] says what it is.
    Connected,
    /// The device won't talk to this viewer, and why. Nothing more comes.
    Refused(Refusal),
    /// The device's pages changed ([`Viewer::pages`]).
    Pages,
    /// The frame that [`Viewer::capture`] asked for, with that ask's number.
    Captured {
        ask: u32,
        page: u32,
        capture: Box<FrameCapture>,
    },
    /// Reports of a watched page's frames ([`Watch::frames`]), oldest first, and how many before them were passed over,
    /// the link being too slow for them all.
    Frames {
        page: u32,
        missed: u32,
        reports: Vec<FrameReport>,
    },
    /// A watched page's elements, in document order, its problems, and which element has the keyboard
    /// ([`Watch::elements`]).
    Elements {
        page: u32,
        lines: Vec<Line>,
        problems: Vec<String>,
        focused: Option<NodeId>,
    },
    /// What there is to say of the watched element ([`Watch::element`]): its selector is empty when the page has it no more.
    Element {
        page: u32,
        node: NodeId,
        details: Box<Details>,
    },
    /// Which declarations the watched element's styles come from, in words ([`Watch::cascade`]), and for the one property
    /// asked for the elements its value comes through, each with how.
    Cascade {
        page: u32,
        node: NodeId,
        text: String,
        links: Vec<(NodeId, String)>,
    },
    /// What moves the watched element, in words ([`Watch::motion`]).
    Motion { page: u32, node: NodeId, text: String },
    /// What happened in a watched page since it was last told of, oldest first ([`Watch::events`]), and how much before
    /// that the link was too slow for.
    Events {
        page: u32,
        missed: u32,
        events: Vec<Happened>,
    },
    /// What [`Viewer::change`] or [`Viewer::undo`] asked for with that number is done.
    Changed { ask: u32, page: u32 },
    /// The element at the point that [`Viewer::pick`] asked for, with that ask's number.
    Picked { ask: u32, page: u32, node: Option<NodeId> },
    /// What was asked with that number can't be had, and why.
    Failed { ask: u32, why: String },
    /// The link ended, and why. Nothing more comes.
    Closed(String),
}

impl std::fmt::Debug for Viewer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Viewer")
            .field("device", &self.device)
            .field("closed", &self.closed)
            .finish_non_exhaustive()
    }
}

impl Viewer {
    /// Says hello over `link`, with the `code` the device shows, if it shows one.
    pub fn new(link: impl Link + 'static, code: Option<&str>) -> Viewer {
        let mut viewer = Viewer {
            link: Box::new(link),
            code: code.map(str::to_owned),
            channel: Channel::new(MOST),
            next: 0,
            device: None,
            closed: false,
        };
        viewer.hello();
        viewer
    }

    fn hello(&mut self) {
        self.ask(&Ask::Hello {
            protocol: PROTOCOL,
            code: self.code.clone(),
        });
    }

    fn ask(&mut self, ask: &Ask) -> u32 {
        self.next += 1;
        self.channel.push(ask.write(self.next));
        self.next
    }

    /// What's at the other end, once it answered.
    pub fn device(&self) -> Option<&DeviceInfo> {
        self.device.as_ref()
    }

    /// The pages the app shows now.
    pub fn pages(&self) -> &[PageInfo] {
        self.device.as_ref().map_or(&[], |d| &d.pages)
    }

    /// Whether the link ended, or the device refused.
    pub fn is_closed(&self) -> bool {
        self.closed
    }

    /// Asks for page `page`'s next frame ([`PageInfo::id`]). Returns the ask's number, which its answer has.
    pub fn capture(&mut self, page: u32) -> u32 {
        self.ask(&Ask::Capture { page })
    }

    /// Asks the device to go on sending what `watch` says of a page, in place of what it was asked to before;
    /// `Watch::default()` ends it. Asked again the same, it counts a frame's costs again at once.
    pub fn watch(&mut self, watch: &Watch) -> u32 {
        self.ask(&Ask::Watch(watch.clone()))
    }

    /// Asks which element of page `page` is at (`x`, `y`), in CSS pixels, as the page is now: the one that takes the
    /// pointer there, or the one painted there.
    pub fn pick(&mut self, page: u32, x: f32, y: f32, by: PickBy) -> u32 {
        self.ask(&Ask::Pick {
            page,
            at: (x, y),
            painted: by == PickBy::Paint,
        })
    }

    /// Tries `change` on element `node` of page `page`: [`ViewerEvent::Changed`] says it's done, in the page's next frame.
    pub fn change(&mut self, page: u32, node: NodeId, change: &Change) -> u32 {
        self.ask(&Ask::Change {
            page,
            node: Some(node),
            change: change.clone(),
        })
    }

    /// Puts back all that was changed in page `page` ([`Viewer::change`]), but for what the app changed since.
    pub fn undo(&mut self, page: u32) -> u32 {
        self.ask(&Ask::Undo { page })
    }

    /// How much of the longest answer on its way is here, and how long it is, in bytes.
    pub fn progress(&self) -> Option<(usize, usize)> {
        self.channel.progress()
    }

    /// How often a piece of an answer had to be asked for again, on a link that loses or damages bytes.
    pub fn lost(&self) -> u32 {
        self.channel.lost()
    }

    /// Sends what was asked and gives what came: once a frame, or a few times a second.
    pub fn poll(&mut self) -> Vec<ViewerEvent> {
        let mut events = Vec::new();
        if self.closed {
            return events;
        }
        if self.channel.gave_up() {
            if self.device.is_none() {
                // A serial port says nothing of whether there's an app at its other end yet.
                self.channel.forget();
                self.hello();
            } else {
                self.close(&mut events, "the device stopped answering".to_owned());
                return events;
            }
        }
        let sent = self.channel.flush(&mut *self.link, MOST_PIECE, SEND);
        let read = self.channel.fill(&mut *self.link, READ);
        let strict = self.link.is_reliable();
        while !self.closed {
            match self.channel.next(strict) {
                Ok(Some(bytes)) => match Tell::read(&bytes) {
                    Ok((ask, Some(tell))) => self.hear(ask, tell, &bytes, &mut events),
                    // Of a newer version.
                    Ok((_, None)) => {}
                    Err(e) => self.close(&mut events, format!("the device sent what makes no sense: {e}")),
                },
                Ok(None) => break,
                Err(e) => self.close(&mut events, format!("this isn't a Ruin app's debug link: {e}")),
            }
        }
        if let Err(e) = sent.and(read)
            && !self.closed
        {
            use std::io::ErrorKind::{BrokenPipe, ConnectionAborted, ConnectionReset, UnexpectedEof};
            // Which of them a hang-up is depends on the system, and on whether it came before a read or a write.
            let hung_up = matches!(
                e.kind(),
                UnexpectedEof | ConnectionReset | ConnectionAborted | BrokenPipe
            );
            let why = if self.device.is_none() && hung_up {
                "the device hung up before it answered: another viewer may be inspecting it".to_owned()
            } else {
                format!("the link ended: {e}")
            };
            self.close(&mut events, why);
        }
        events
    }

    fn close(&mut self, events: &mut Vec<ViewerEvent>, why: String) {
        self.closed = true;
        self.link.hang_up();
        events.push(ViewerEvent::Closed(why));
    }

    fn hear(&mut self, ask: u32, tell: Tell, bytes: &[u8], events: &mut Vec<ViewerEvent>) {
        match tell {
            Tell::Hello(device) => {
                self.device = Some(device);
                events.push(ViewerEvent::Connected);
            }
            Tell::Refused(why) => {
                self.closed = true;
                self.link.hang_up();
                events.push(ViewerEvent::Refused(why));
            }
            Tell::Pages(pages) => {
                if let Some(device) = &mut self.device {
                    device.pages = pages;
                    events.push(ViewerEvent::Pages);
                }
            }
            Tell::Captured { page, version, from } => events.push(match read_capture(version, &bytes[from..]) {
                Ok(capture) => ViewerEvent::Captured {
                    ask,
                    page,
                    capture: Box::new(capture),
                },
                Err(why) => ViewerEvent::Failed { ask, why },
            }),
            Tell::Frames { page, missed, reports } => events.push(ViewerEvent::Frames { page, missed, reports }),
            Tell::Elements {
                page,
                lines,
                problems,
                focused,
            } => events.push(ViewerEvent::Elements {
                page,
                lines,
                problems,
                focused,
            }),
            Tell::Element { page, node, details } => {
                events.extend(node.map(|node| ViewerEvent::Element { page, node, details }));
            }
            Tell::Cascade {
                page,
                node,
                text,
                links,
            } => events.push(ViewerEvent::Cascade {
                page,
                node,
                text,
                links,
            }),
            Tell::Motion { page, node, text } => events.push(ViewerEvent::Motion { page, node, text }),
            Tell::Events {
                page,
                missed,
                events: all,
            } => events.push(ViewerEvent::Events {
                page,
                missed,
                events: all,
            }),
            Tell::Changed { page } => events.push(ViewerEvent::Changed { ask, page }),
            Tell::Picked { page, node } => events.push(ViewerEvent::Picked { ask, page, node }),
            Tell::Failed(why) => events.push(ViewerEvent::Failed { ask, why }),
        }
    }
}

/// The frame in `bytes`: the page's side as the device sent it, and the renderer's made here, so that the device does
/// no more than it has to.
pub(super) fn read_capture(version: u32, bytes: &[u8]) -> Result<FrameCapture, String> {
    if version != CAPTURE_VERSION {
        return Err(format!(
            "the device's Ruin captures frames in version {version} of their form; this one reads version {CAPTURE_VERSION}"
        ));
    }
    let mut r = Reader::within(bytes, FURTHEST);
    let page = PageCapture::read(&mut r, &render_name).map_err(|e| format!("the frame can't be read: {e}"))?;
    if !r.done() {
        return Err("the frame can't be read: bytes past its end".to_owned());
    }
    // The list's, in device pixels.
    let (w, h) = page.list.list.size;
    // Not a number is no size either.
    if !(w >= 0.0 && h >= 0.0 && w <= MOST_SIDE && h <= MOST_SIDE && w * h <= MOST_PIXELS) {
        return Err(format!("a frame of {w}x{h} pixels is more than is taken"));
    }
    // What's in it was checked to be there, not to make sense together.
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| FrameCapture::of_page(page)))
        .map_err(|_| "the frame can't be drawn: its commands make no sense".to_owned())
}
