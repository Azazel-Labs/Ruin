//! Frame captures: one frame of a page kept by value, to explain later why it cost what it did.
//!
//! A [`FrameCapture`] holds the page's side ([`PageCapture`]: the baked display list with its glyph outlines and
//! images, the elements its commands draw for, what the CPU did for the frame and why) and the renderer's: every
//! instance drawn, in order, with its pass, clips, quad and the fragments it shades ([`DrawTable`]). Nothing in
//! it points into the page: [`FrameCapture::render`] draws the frame again with the CPU renderer from the
//! capture alone, and [`FrameCapture::save`] and [`FrameCapture::load`] keep it in a file (`.ruincap`), in a
//! versioned binary form of its own. Element ids are kept as bits, to find an element again if it's still there.

mod cost;
mod draws;
mod findings;
mod pixel;
#[cfg(any(feature = "reflector", test))]
mod player;
mod replay;
mod report;
mod steps;

pub use cost::*;
pub use draws::*;
pub use findings::*;
pub use pixel::*;
#[cfg(any(feature = "reflector", test))]
pub(crate) use player::*;
pub use replay::outline;
pub use steps::*;

use crate::document::{Document, NO_ELEMENT, PageCapture, Viewport};
pub use crate::paint::capture::{CaptureError, ListCapture, Reader, Writer};

use super::*;

/// What a capture file starts with, and the version of its form this reads and writes.
pub const CAPTURE_MAGIC: [u8; 8] = *b"RUIN-CAP";
pub const CAPTURE_VERSION: u32 = 2;

/// One frame of a page, by value: see the [module docs](self).
#[derive(Clone, Debug)]
pub struct FrameCapture {
    pub page: PageCapture,
    /// The frame's size in device pixels.
    pub size: (u32, u32),
    pub table: DrawTable,
}

impl FrameCapture {
    /// Runs `doc`'s next update for `viewport` and captures the frame it makes, its list drawn at `scale`.
    ///
    /// ```
    /// use ruin::document::{Document, Viewport};
    /// use ruin::render::capture::FrameCapture;
    ///
    /// let mut doc = Document::from_html("page.html", r#"<body style="background: teal"><p>Hi</p></body>"#);
    /// let viewport = Viewport { width: 64.0, height: 32.0, auto_height: false };
    /// let capture = FrameCapture::next_frame(&mut doc, viewport, 1.0);
    /// assert_eq!(capture.size, (64, 32));
    /// let again = FrameCapture::load(&capture.save()).unwrap();
    /// assert_eq!(again.render().pixels, capture.render().pixels);
    /// ```
    pub fn next_frame(doc: &mut Document, viewport: Viewport, scale: f32) -> FrameCapture {
        doc.record_update_detail();
        doc.update(viewport);
        FrameCapture::of_page(doc.capture_page(scale).expect("an update makes a frame"))
    }

    /// The live frame of `doc`, as its last update left it (what that update touched is in it if
    /// [`Document::record_update_detail`] was called before), or `None` before the first update.
    pub fn current(doc: &mut Document, scale: f32) -> Option<FrameCapture> {
        doc.capture_page(scale).map(FrameCapture::of_page)
    }

    /// Adds the renderer's side to a page's capture: its list prepared by a render core of its own, and which of
    /// its layers that core keeps on a next frame where nothing changes.
    pub fn of_page(page: PageCapture) -> FrameCapture {
        let mut core = RenderCore::new(8192);
        let list = &page.list.list;
        core.prepare(list, &mut page.list.glyphs.clone());
        // As a backend does: the atlas writes are copied once, and a next frame reads what they left.
        core.clear_writes();
        core.passes_changed();
        core.set_time(list.time + 1.0 / 60.0);
        core.clear_writes();
        let kept: Vec<bool> = core.passes_changed().iter().map(|&changed| !changed).collect();
        core.set_time(list.time);
        let table = DrawTable::of(&core, list, &kept);
        let ((_, _), size) = core.pass_frame(0);
        FrameCapture { page, size, table }
    }

    /// Draws the frame with the CPU renderer, from the capture alone.
    pub fn render(&self) -> crate::paint::cpu::Image {
        self.page.list.render()
    }

    /// The command draw `d` was drawn for's element, if any.
    pub fn element_of_draw(&self, d: &Draw) -> Option<&crate::document::CapturedElement> {
        self.page.element_of(d.cmd as usize)
    }

    /// The capture as a file's bytes: [`CAPTURE_MAGIC`], [`CAPTURE_VERSION`], then its parts.
    pub fn save(&self) -> Vec<u8> {
        let mut w = Writer::new();
        w.bytes.extend_from_slice(&CAPTURE_MAGIC);
        w.u32(CAPTURE_VERSION);
        w.u32(self.size.0);
        w.u32(self.size.1);
        self.page.write(&mut w);
        self.table.write(&mut w);
        w.bytes
    }

    /// Reads what [`FrameCapture::save`] wrote: an error, never a panic, for bytes that aren't a capture this
    /// version reads.
    pub fn load(bytes: &[u8]) -> Result<FrameCapture, CaptureError> {
        let mut r = Reader::new(bytes);
        if r.take(CAPTURE_MAGIC.len())? != CAPTURE_MAGIC {
            return Err(CaptureError {
                at: 0,
                message: "not a Ruin frame capture".into(),
            });
        }
        let version = r.u32()?;
        if version != CAPTURE_VERSION {
            return Err(r.error(format!(
                "a version {version} capture; this Ruin reads version {CAPTURE_VERSION}"
            )));
        }
        let size = (r.u32()?, r.u32()?);
        let page = PageCapture::read(&mut r, &render_name)?;
        let table = DrawTable::read(&mut r)?;
        if !r.done() {
            return Err(r.error("bytes past the end of the capture"));
        }
        Ok(FrameCapture { page, size, table })
    }

    /// Saves it to `path`.
    pub fn write_file(&self, path: impl AsRef<std::path::Path>) -> std::io::Result<()> {
        std::fs::write(path, self.save())
    }

    /// Loads one from `path`.
    pub fn read_file(path: impl AsRef<std::path::Path>) -> std::io::Result<FrameCapture> {
        let bytes = std::fs::read(path)?;
        FrameCapture::load(&bytes).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
    }
}

/// What a `.ruincap` file holds: one frame captured whole ([`FrameCapture`]), or a recording of the reports of
/// many ([`Recording`]).
#[derive(Clone, Debug)]
pub enum CaptureFile {
    Frame(Box<FrameCapture>),
    Recording(Recording),
}

impl CaptureFile {
    /// Reads either kind, told apart by how the file starts.
    pub fn load(bytes: &[u8]) -> Result<CaptureFile, CaptureError> {
        if bytes.starts_with(&RECORDING_MAGIC) {
            Recording::load(bytes).map(CaptureFile::Recording)
        } else {
            FrameCapture::load(bytes).map(|c| CaptureFile::Frame(Box::new(c)))
        }
    }

    /// Loads one from `path`.
    pub fn read_file(path: impl AsRef<std::path::Path>) -> std::io::Result<CaptureFile> {
        let bytes = std::fs::read(path)?;
        CaptureFile::load(&bytes).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
    }
}
