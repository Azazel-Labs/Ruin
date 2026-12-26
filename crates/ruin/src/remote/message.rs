//! What a viewer asks of a device ([`Ask`]) and what a device tells a viewer ([`Tell`]), as bytes.
//!
//! A message is its kind (a byte), the number of the ask it is or answers (0 for what wasn't asked for), then what the
//! kind says, written as a frame capture is ([`crate::paint::capture::wire`]). A kind that one side doesn't know is
//! no mistake: the other may be newer, so the device answers that it can't, and the viewer passes over it. What a kind
//! says changes only with [`PROTOCOL`].

use crate::paint::capture::{CaptureError, Reader, Writer};

use super::{Abilities, Change, DeviceInfo, Happened, PageInfo, Refusal, Watch};
use crate::document::NodeId;
use crate::outline::cascade::CascadeAsk;
use crate::outline::wire::{
    read_details, read_lines, read_node, read_strs, write_details, write_lines, write_node, write_strs,
};
use crate::outline::{Details, Line};
use crate::render::{FrameReport, read_report, write_report};

/// The version of what goes over a link. Both ends have to have the same.
pub const PROTOCOL: u32 = 1;

/// The longest ask a device reads before and after a viewer said hello.
pub(crate) const MOST_HELLO: usize = 256;
pub(crate) const MOST_ASK: usize = 16 * 1024;

/// What a viewer asks.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Ask {
    Hello {
        protocol: u32,
        code: Option<String>,
    },
    /// The page's next frame.
    Capture {
        page: u32,
    },
    /// To go on sending what's new of a page, in place of what it was asked to before; of page 0, nothing.
    Watch(Watch),
    /// The element at a point of the page, in CSS pixels: the one that takes the pointer there, or the one `painted`.
    Pick {
        page: u32,
        at: (f32, f32),
        painted: bool,
    },
    /// To change an element, and to put back all that was changed in a page.
    Change {
        page: u32,
        node: Option<NodeId>,
        change: Change,
    },
    Undo {
        page: u32,
    },
}

/// What a device says.
#[derive(Debug)]
pub(crate) enum Tell {
    Hello(DeviceInfo),
    Refused(Refusal),
    /// The pages changed: which there are, or their sizes.
    Pages(Vec<PageInfo>),
    /// A frame's page side ([`crate::document::PageCapture`]), in the form of capture files of this version, which starts
    /// at this byte of the message.
    Captured {
        page: u32,
        version: u32,
        from: usize,
    },
    /// It can't do what was asked, and why.
    Failed(String),
    /// Reports of a watched page's frames, oldest first, and how many before them the link was too slow for.
    Frames {
        page: u32,
        missed: u32,
        reports: Vec<FrameReport>,
    },
    /// A watched page's elements, its problems, and the element that has its first user's keyboard.
    Elements {
        page: u32,
        lines: Vec<Line>,
        problems: Vec<String>,
        focused: Option<NodeId>,
    },
    /// What there is to say of the watched element: nothing, when it's gone.
    Element {
        page: u32,
        node: Option<NodeId>,
        details: Box<Details>,
    },
    /// The watched element's cascade, and what moves it, in words.
    Cascade {
        page: u32,
        node: NodeId,
        text: String,
        links: Vec<(NodeId, String)>,
    },
    Motion {
        page: u32,
        node: NodeId,
        text: String,
    },
    /// What happened in a watched page, oldest first, and how much before that the link was too slow for.
    Events {
        page: u32,
        missed: u32,
        events: Vec<Happened>,
    },
    /// What was to be changed, or put back, is.
    Changed {
        page: u32,
    },
    /// What's at the point asked for.
    Picked {
        page: u32,
        node: Option<NodeId>,
    },
}

/// A message's number and what it says; `None` for a kind this version doesn't know.
pub(crate) type Said<T> = (u32, Option<T>);

impl Ask {
    pub(crate) fn write(&self, number: u32) -> Vec<u8> {
        let mut w = Writer::new();
        match self {
            Ask::Hello { protocol, code } => {
                start(&mut w, 1, number);
                w.u32(*protocol);
                w.opt_str(code.as_deref());
            }
            Ask::Capture { page } => {
                start(&mut w, 2, number);
                w.u32(*page);
            }
            Ask::Watch(watch) => {
                start(&mut w, 3, number);
                w.u32(watch.page);
                w.bool(watch.frames);
                w.u32(watch.costs);
                w.bool(watch.elements);
                write_node(&mut w, watch.element);
                w.bool(watch.mark);
                w.bool(watch.cascade.is_some());
                if let Some(ask) = &watch.cascade {
                    w.bool(ask.ancestors);
                    w.bool(ask.defaults);
                    w.str(&ask.property);
                }
                w.bool(watch.motion);
                w.bool(watch.events);
            }
            Ask::Pick { page, at, painted } => {
                start(&mut w, 4, number);
                w.u32(*page);
                w.f32s(&[at.0, at.1]);
                w.bool(*painted);
            }
            Ask::Change { page, node, change } => {
                start(&mut w, 5, number);
                w.u32(*page);
                write_node(&mut w, *node);
                match change {
                    Change::Style(declarations) => {
                        w.u8(1);
                        w.str(declarations);
                    }
                    Change::Class { name, on } => {
                        w.u8(2);
                        w.str(name);
                        w.bool(*on);
                    }
                    Change::Attr { name, value } => {
                        w.u8(3);
                        w.str(name);
                        w.opt_str(value.as_deref());
                    }
                }
            }
            Ask::Undo { page } => {
                start(&mut w, 6, number);
                w.u32(*page);
            }
        }
        w.bytes
    }

    pub(crate) fn read(bytes: &[u8]) -> Result<Said<Ask>, CaptureError> {
        let mut r = Reader::new(bytes);
        let (kind, number) = (r.u8()?, r.u32()?);
        let ask = match kind {
            1 => {
                let protocol = r.u32()?;
                // Another version's hello may say other things after that.
                if protocol != PROTOCOL {
                    return Ok((number, Some(Ask::Hello { protocol, code: None })));
                }
                Ask::Hello {
                    protocol,
                    code: r.opt_str()?,
                }
            }
            2 => Ask::Capture { page: r.u32()? },
            3 => Ask::Watch(Watch {
                page: r.u32()?,
                frames: r.bool()?,
                costs: r.u32()?,
                elements: r.bool()?,
                element: read_node(&mut r)?,
                mark: r.bool()?,
                cascade: if r.bool()? {
                    Some(CascadeAsk {
                        ancestors: r.bool()?,
                        defaults: r.bool()?,
                        property: r.str()?,
                    })
                } else {
                    None
                },
                motion: r.bool()?,
                events: r.bool()?,
            }),
            4 => {
                let page = r.u32()?;
                let [x, y] = r.f32s()?;
                Ask::Pick {
                    page,
                    at: (x, y),
                    painted: r.bool()?,
                }
            }
            5 => Ask::Change {
                page: r.u32()?,
                node: read_node(&mut r)?,
                change: match r.u8()? {
                    1 => Change::Style(r.str()?),
                    2 => Change::Class {
                        name: r.str()?,
                        on: r.bool()?,
                    },
                    3 => Change::Attr {
                        name: r.str()?,
                        value: r.opt_str()?,
                    },
                    k => return Err(r.error(format!("{k} isn't a change"))),
                },
            },
            6 => Ask::Undo { page: r.u32()? },
            _ => return Ok((number, None)),
        };
        end(&r)?;
        Ok((number, Some(ask)))
    }
}

impl Tell {
    /// The bytes of what's told; [`captured`] makes those of a capture.
    pub(crate) fn write(&self, number: u32) -> Vec<u8> {
        let mut w = Writer::new();
        match self {
            Tell::Hello(info) => {
                start(&mut w, 1, number);
                w.u32(info.protocol);
                w.str(&info.ruin);
                w.str(&info.app);
                w.str(&info.system);
                w.u32(info.can.0);
                write_pages(&mut w, &info.pages);
            }
            Tell::Refused(why) => {
                start(&mut w, 2, number);
                match why {
                    Refusal::NeedsCode => w.u8(1),
                    Refusal::WrongCode => w.u8(2),
                    Refusal::Protocol { device, ruin } => {
                        w.u8(3);
                        w.u32(*device);
                        w.str(ruin);
                    }
                    Refusal::Locked => w.u8(4),
                }
            }
            Tell::Pages(pages) => {
                start(&mut w, 3, number);
                write_pages(&mut w, pages);
            }
            Tell::Captured { page, version, .. } => return captured(number, *page, *version, |_| ()),
            Tell::Failed(why) => {
                start(&mut w, 5, number);
                w.str(why);
            }
            Tell::Frames { page, missed, reports } => return frames(number, *page, *missed, reports),
            Tell::Elements {
                page,
                lines,
                problems,
                focused,
            } => return elements(number, *page, lines, problems, *focused),
            Tell::Element { page, node, details } => return element(number, *page, *node, details),
            Tell::Cascade {
                page,
                node,
                text,
                links,
            } => {
                start(&mut w, 11, number);
                w.u32(*page);
                write_node(&mut w, Some(*node));
                w.str(text);
                w.len(links.len());
                for (node, label) in links {
                    write_node(&mut w, Some(*node));
                    w.str(label);
                }
            }
            Tell::Motion { page, node, text } => {
                start(&mut w, 12, number);
                w.u32(*page);
                write_node(&mut w, Some(*node));
                w.str(text);
            }
            Tell::Events { page, missed, events } => {
                start(&mut w, 13, number);
                w.u32(*page);
                w.u32(*missed);
                w.len(events.len());
                for e in events {
                    write_node(&mut w, e.node);
                    w.str(&e.text);
                }
            }
            Tell::Changed { page } => {
                start(&mut w, 10, number);
                w.u32(*page);
            }
            Tell::Picked { page, node } => {
                start(&mut w, 9, number);
                w.u32(*page);
                write_node(&mut w, *node);
            }
        }
        w.bytes
    }

    pub(crate) fn read(bytes: &[u8]) -> Result<Said<Tell>, CaptureError> {
        let mut r = Reader::new(bytes);
        let (kind, number) = (r.u8()?, r.u32()?);
        let tell = match kind {
            1 => Tell::Hello(DeviceInfo {
                protocol: r.u32()?,
                ruin: r.str()?,
                app: r.str()?,
                system: r.str()?,
                can: Abilities(r.u32()?),
                pages: read_pages(&mut r)?,
            }),
            2 => Tell::Refused(match r.u8()? {
                1 => Refusal::NeedsCode,
                2 => Refusal::WrongCode,
                3 => Refusal::Protocol {
                    device: r.u32()?,
                    ruin: r.str()?,
                },
                4 => Refusal::Locked,
                n => return Err(r.error(format!("{n} isn't a reason to refuse"))),
            }),
            3 => Tell::Pages(read_pages(&mut r)?),
            4 => {
                let (page, version) = (r.u32()?, r.u32()?);
                return Ok((
                    number,
                    Some(Tell::Captured {
                        page,
                        version,
                        from: r.at(),
                    }),
                ));
            }
            5 => Tell::Failed(r.str()?),
            6 => {
                let (page, missed) = (r.u32()?, r.u32()?);
                let n = r.len(16)?;
                let reports = (0..n).map(|_| read_report(&mut r)).collect::<Result<_, _>>()?;
                Tell::Frames { page, missed, reports }
            }
            7 => Tell::Elements {
                page: r.u32()?,
                lines: read_lines(&mut r)?,
                problems: read_strs(&mut r)?,
                focused: read_node(&mut r)?,
            },
            8 => Tell::Element {
                page: r.u32()?,
                node: read_node(&mut r)?,
                details: Box::new(read_details(&mut r)?),
            },
            9 => Tell::Picked {
                page: r.u32()?,
                node: read_node(&mut r)?,
            },
            10 => Tell::Changed { page: r.u32()? },
            11 => {
                let (page, node, text) = (r.u32()?, some_node(&mut r)?, r.str()?);
                let n = r.len(12)?;
                let link = |_| Ok((some_node(&mut r)?, r.str()?));
                let links = (0..n).map(link).collect::<Result<_, CaptureError>>()?;
                Tell::Cascade {
                    page,
                    node,
                    text,
                    links,
                }
            }
            12 => Tell::Motion {
                page: r.u32()?,
                node: some_node(&mut r)?,
                text: r.str()?,
            },
            13 => {
                let (page, missed) = (r.u32()?, r.u32()?);
                let n = r.len(12)?;
                let one = |_| {
                    Ok(Happened {
                        node: read_node(&mut r)?,
                        text: r.str()?,
                    })
                };
                let events = (0..n).map(one).collect::<Result<_, CaptureError>>()?;
                Tell::Events { page, missed, events }
            }
            _ => return Ok((number, None)),
        };
        end(&r)?;
        Ok((number, Some(tell)))
    }
}

/// The bytes of [`Tell::Captured`], the capture itself written by `write`.
pub(crate) fn captured(number: u32, page: u32, version: u32, write: impl FnOnce(&mut Writer)) -> Vec<u8> {
    let mut w = Writer::new();
    start(&mut w, 4, number);
    w.u32(page);
    w.u32(version);
    write(&mut w);
    w.bytes
}

/// The bytes of [`Tell::Frames`].
pub(crate) fn frames(number: u32, page: u32, missed: u32, reports: &[FrameReport]) -> Vec<u8> {
    let mut w = Writer::new();
    start(&mut w, 6, number);
    w.u32(page);
    w.u32(missed);
    w.len(reports.len());
    for report in reports {
        write_report(&mut w, report);
    }
    w.bytes
}

/// The bytes of [`Tell::Elements`].
pub(crate) fn elements(
    number: u32,
    page: u32,
    lines: &[Line],
    problems: &[String],
    focused: Option<NodeId>,
) -> Vec<u8> {
    let mut w = Writer::new();
    start(&mut w, 7, number);
    w.u32(page);
    write_lines(&mut w, lines);
    write_strs(&mut w, problems);
    write_node(&mut w, focused);
    w.bytes
}

/// The bytes of [`Tell::Element`].
pub(crate) fn element(number: u32, page: u32, node: Option<NodeId>, details: &Details) -> Vec<u8> {
    let mut w = Writer::new();
    start(&mut w, 8, number);
    w.u32(page);
    write_node(&mut w, node);
    write_details(&mut w, details);
    w.bytes
}

fn some_node(r: &mut Reader<'_>) -> Result<NodeId, CaptureError> {
    read_node(r)?.ok_or_else(|| r.error("an element without an id"))
}

fn start(w: &mut Writer, kind: u8, number: u32) {
    w.u8(kind);
    w.u32(number);
}

fn end(r: &Reader<'_>) -> Result<(), CaptureError> {
    if r.done() {
        Ok(())
    } else {
        Err(r.error("bytes past the end of the message"))
    }
}

fn write_pages(w: &mut Writer, pages: &[PageInfo]) {
    w.len(pages.len());
    for p in pages {
        w.u32(p.id);
        w.str(&p.name);
        w.f32s(&[p.size.0, p.size.1, p.scale]);
    }
}

fn read_pages(r: &mut Reader<'_>) -> Result<Vec<PageInfo>, CaptureError> {
    let n = r.len(20)?;
    (0..n)
        .map(|_| {
            let (id, name) = (r.u32()?, r.str()?);
            let [w, h, scale] = r.f32s()?;
            Ok(PageInfo {
                id,
                name,
                size: (w, h),
                scale,
            })
        })
        .collect()
}
