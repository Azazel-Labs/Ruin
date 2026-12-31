//! What a recording's frames drew, by value ([`Kept`]): nothing of it needs the page, so a file's frames open on
//! another machine as they did where they were recorded.

use std::mem::take;
use std::panic::{RefUnwindSafe, UnwindSafe};
use std::sync::Arc;

use crate::document::{Assembly, CapturedElement, FrameRecord, NO_ELEMENT, NodeId, PageCapture, Viewport};
use crate::hash::SlimMap;
use crate::paint::capture::set::{ListSet, ListSetBuilder};
use crate::paint::capture::{CaptureError, Reader, Writer};
use crate::paint::{Cmd, DisplayList};
use crate::text::{GlyphFont, Glyphs};

/// What frames of one page drew: the lists they share, and what each adds.
#[derive(Clone, Debug, Default)]
pub(super) struct Kept {
    lists: ListSet,
    elements: Vec<CapturedElement>,
    /// Parallel to a list's commands, the element each draws for, or [`NO_ELEMENT`]. Lists whose commands are the same
    /// elements' share one.
    owners: Vec<Vec<u32>>,
    /// Why elements were restyled, each said once.
    words: Vec<Arc<str>>,
    frames: Vec<Frame>,
}

/// A frame's drawing: one of what's kept, by its number there.
pub(super) type KeptFrame = (Arc<Kept>, u32);

#[derive(Clone, Debug)]
struct Frame {
    viewport: Viewport,
    time: f64,
    /// In [`Kept::lists`] and [`Kept::owners`].
    list: u32,
    owners: u32,
    /// Which elements were restyled for it, and why, in [`Kept::words`].
    causes: Vec<(u32, u32)>,
}

// As a recorder's own drawings are: nothing here changes behind a `&`, and what a file has runs nothing of the host's.
impl UnwindSafe for Kept {}
impl RefUnwindSafe for Kept {}

impl Kept {
    /// How many frames it has.
    pub(super) fn len(&self) -> usize {
        self.frames.len()
    }

    /// Frame `i` at `scale`, as [`Document::capture_page`](crate::document::Document::capture_page) would have captured
    /// it then.
    pub(super) fn capture(&self, i: u32, scale: f32, history: Vec<FrameRecord>) -> Option<PageCapture> {
        let frame = self.frames.get(i as usize)?;
        let owners = self.owners.get(frame.owners as usize)?;
        let owners: Vec<Option<u32>> = owners.iter().map(|&e| (e != NO_ELEMENT).then_some(e)).collect();
        let causes = frame.causes.iter();
        let assembly = Assembly {
            viewport: frame.viewport,
            scale,
            time: frame.time,
            list: self.lists.capture(frame.list as usize, scale, frame.time)?,
            owners: &owners,
            causes: causes
                .filter_map(|&(e, w)| Some((e, self.words.get(w as usize)?.to_string())))
                .collect(),
            history,
            name: &|e: u32| self.elements.get(e as usize).cloned(),
        };
        Some(assembly.capture())
    }

    /// Its elements and the viewport of its last frame, to say how they're styled.
    pub(super) fn elements_mut(&mut self) -> (&mut [CapturedElement], Option<Viewport>) {
        let viewport = self.frames.last().map(|f| f.viewport);
        (&mut self.elements, viewport)
    }

    pub(super) fn write(&self, w: &mut Writer) {
        self.lists.write(w);
        w.len(self.elements.len());
        for e in &self.elements {
            e.write(w);
        }
        w.len(self.owners.len());
        for owners in &self.owners {
            w.len(owners.len());
            for &e in owners {
                w.u32(e);
            }
        }
        w.len(self.words.len());
        for s in &self.words {
            w.str(s);
        }
        w.len(self.frames.len());
        for f in &self.frames {
            w.f32(f.viewport.width);
            w.f32(f.viewport.height);
            w.bool(f.viewport.auto_height);
            w.f64(f.time);
            w.u32(f.list);
            w.u32(f.owners);
            w.len(f.causes.len());
            for &(e, word) in &f.causes {
                w.u32(e);
                w.u32(word);
            }
        }
    }

    pub(super) fn read(r: &mut Reader<'_>) -> Result<Kept, CaptureError> {
        /// A number in a table of `n`.
        fn within(r: &mut Reader<'_>, n: usize, what: &str) -> Result<u32, CaptureError> {
            let k = r.u32()?;
            if k as usize >= n {
                return Err(r.error(format!("{what} {k} of {n}")));
            }
            Ok(k)
        }
        let mut kept = Kept {
            lists: ListSet::read(r)?,
            ..Kept::default()
        };
        for _ in 0..r.len(21)? {
            kept.elements.push(CapturedElement::read(r)?);
        }
        for _ in 0..r.len(4)? {
            let mut owners = Vec::new();
            for _ in 0..r.len(4)? {
                let e = r.u32()?;
                if e != NO_ELEMENT && e as usize >= kept.elements.len() {
                    return Err(r.error(format!("element {e} of {}", kept.elements.len())));
                }
                owners.push(e);
            }
            kept.owners.push(owners);
        }
        for _ in 0..r.len(4)? {
            kept.words.push(r.str()?.into());
        }
        for _ in 0..r.len(29)? {
            let mut frame = Frame {
                viewport: Viewport {
                    width: r.f32()?,
                    height: r.f32()?,
                    auto_height: r.bool()?,
                },
                time: r.f64()?,
                list: within(r, kept.lists.len(), "list")?,
                owners: within(r, kept.owners.len(), "list of elements")?,
                causes: Vec::new(),
            };
            if kept.lists.cmds_of(frame.list as usize) != kept.owners[frame.owners as usize].len() {
                return Err(r.error("a list's commands and their elements differ in number"));
            }
            for _ in 0..r.len(8)? {
                let element = within(r, kept.elements.len(), "element")?;
                frame.causes.push((element, within(r, kept.words.len(), "cause")?));
            }
            kept.frames.push(frame);
        }
        Ok(kept)
    }
}

/// A frame of a page to keep.
pub(super) struct Drawn<'a> {
    pub viewport: Viewport,
    pub list: &'a DisplayList,
    pub time: f64,
    /// Parallel to the list's commands.
    pub owners: &'a [Option<NodeId>],
    pub causes: &'a [(NodeId, Arc<str>)],
}

/// Keeps a page's frames, one at a time.
pub(super) struct Keeper {
    kept: Kept,
    lists: ListSetBuilder,
    glyphs: Glyphs,
    elements_at: SlimMap<NodeId, u32>,
    owners_at: SlimMap<Vec<u32>, u32>,
    words_at: SlimMap<Arc<str>, u32>,
    /// The last frame's list, by where it is, when no time changes what it draws.
    still: Option<(usize, u32, u32)>,
}

/// Whether `list` draws the same at any time: no transition runs in it, and it has no effect.
fn is_still(list: &DisplayList) -> bool {
    list.animated.is_empty() && !list.cmds.iter().any(|c| matches!(c, Cmd::Effect { .. }))
}

impl Keeper {
    /// `fonts` are all of the page's, in order.
    pub(super) fn new(fonts: &[GlyphFont]) -> Keeper {
        let mut glyphs = Glyphs::new();
        glyphs.add_fonts(fonts);
        Keeper {
            kept: Kept::default(),
            lists: ListSetBuilder::default(),
            glyphs,
            elements_at: SlimMap::default(),
            owners_at: SlimMap::default(),
            words_at: SlimMap::default(),
            still: None,
        }
    }

    /// Keeps `frame` and gives its number. `name` says what an element is, as text.
    pub(super) fn add(&mut self, frame: Drawn<'_>, name: &dyn Fn(NodeId) -> Option<CapturedElement>) -> u32 {
        let place = std::ptr::from_ref(frame.list) as usize;
        let (list, owners) = match self.still {
            Some((at, list, owners)) if at == place => (list, owners),
            _ => {
                let list = self.lists.add(frame.list, frame.time, &mut self.glyphs);
                let owners = frame.owners.iter();
                let owners = owners
                    .map(|o| o.and_then(|n| self.element(n, name)).unwrap_or(NO_ELEMENT))
                    .collect();
                let kept = &mut self.kept.owners;
                let owners = *self.owners_at.entry(owners).or_insert_with_key(|owners| {
                    kept.push(owners.clone());
                    (kept.len() - 1) as u32
                });
                self.still = is_still(frame.list).then_some((place, list, owners));
                (list, owners)
            }
        };
        let mut causes = Vec::with_capacity(frame.causes.len());
        for (node, said) in frame.causes {
            let words = &mut self.kept.words;
            let word = *self.words_at.entry(said.clone()).or_insert_with(|| {
                words.push(said.clone());
                (words.len() - 1) as u32
            });
            causes.extend(self.element(*node, name).map(|e| (e, word)));
        }
        self.kept.frames.push(Frame {
            viewport: frame.viewport,
            time: frame.time,
            list,
            owners,
            causes,
        });
        (self.kept.frames.len() - 1) as u32
    }

    fn element(&mut self, node: NodeId, name: &dyn Fn(NodeId) -> Option<CapturedElement>) -> Option<u32> {
        if let Some(&e) = self.elements_at.get(&node) {
            return Some(e);
        }
        self.kept.elements.push(name(node)?);
        let e = (self.kept.elements.len() - 1) as u32;
        self.elements_at.insert(node, e);
        Some(e)
    }

    pub(super) fn finish(mut self) -> Kept {
        Kept {
            lists: self.lists.finish(),
            ..take(&mut self.kept)
        }
    }
}
