//! What a viewer asks of a device ([`Ask`]) and what a device tells a viewer ([`Tell`]), as bytes.
//!
//! A message is its kind (a byte), the number of the ask it is or answers (0 for what wasn't asked for), then what the
//! kind says, written as a frame capture is ([`crate::paint::capture::wire`]). A kind that one side doesn't know is
//! no mistake: the other may be newer, so the device answers that it can't, and the viewer passes over it. What a kind
//! says changes only with [`PROTOCOL`].

use crate::paint::capture::{CaptureError, Reader, Writer};

use super::{Abilities, DeviceInfo, PageInfo, Refusal};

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
