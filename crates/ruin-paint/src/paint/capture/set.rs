//! Many lists of one page kept by value, to draw any of them again later: what a recording's frames drew.
//!
//! One frame draws most of what the one before it did, so a command that several lists have is kept once, as its bytes,
//! and so is each image, path and glyph. [`ListSet::capture`] gives one list as a [`ListCapture`], the same as
//! [`ListCapture::record`] would have made of it.

use super::list::{Named, Tables, color, path, read_cmd, read_color, read_path, write_cmd};
use super::*;
use crate::paint::vector::Path;

/// The lists. Made with a [`ListSetBuilder`], or [read](ListSet::read).
#[derive(Clone, Debug, Default)]
pub struct ListSet {
    images: Vec<Arc<image::Image>>,
    paths: Vec<Arc<Path>>,
    glyphs: RecordedGlyphs,
    /// Every command, one after another.
    cmds: Vec<u8>,
    /// Where each command ends in `cmds`.
    ends: Vec<usize>,
    lists: Vec<One>,
}

/// One of the lists.
#[derive(Clone, Debug)]
struct One {
    size: (f32, f32),
    canvas: Color,
    in_world: bool,
    time: f64,
    /// Its commands, in order, by number.
    cmds: Vec<u32>,
    notes: Vec<String>,
}

impl ListSet {
    /// How many lists it has.
    pub fn len(&self) -> usize {
        self.lists.len()
    }

    pub fn is_empty(&self) -> bool {
        self.lists.is_empty()
    }

    /// How many commands list `i` has.
    pub fn cmds_of(&self, i: usize) -> usize {
        self.lists.get(i).map_or(0, |l| l.cmds.len())
    }

    fn cmd(&self, k: u32) -> &[u8] {
        let k = k as usize;
        let from = if k == 0 { 0 } else { self.ends[k - 1] };
        &self.cmds[from..self.ends[k]]
    }

    /// List `i` at `scale` device pixels for each of its own, at `time`.
    pub fn capture(&self, i: usize, scale: f32, time: f64) -> Option<ListCapture> {
        let one = self.lists.get(i)?;
        let named = Named {
            images: &self.images,
            paths: Some(&self.paths),
        };
        let mut list = DisplayList {
            size: one.size,
            canvas: one.canvas,
            in_world: one.in_world,
            time,
            ..DisplayList::default()
        };
        let mut effects = Vec::new();
        list.cmds.reserve(one.cmds.len());
        for (at, &k) in one.cmds.iter().enumerate() {
            let mut r = Reader::new(self.cmd(k));
            // Every command was read once when the set was, so this never fails.
            let cmd = read_cmd(&mut r, at as u32, &mut list.glyphs, named, &mut effects).ok()?;
            list.cmds.push(cmd);
        }
        if scale != 1.0 {
            list = list.scaled(scale);
        }
        let glyphs = self.glyphs.only(&list);
        Some(ListCapture {
            list,
            glyphs,
            effects,
            notes: one.notes.clone(),
        })
    }

    /// Writes it (see [`wire`]): its images, paths, glyphs and commands, then its lists.
    pub fn write(&self, w: &mut Writer) {
        write_images(w, &self.images);
        w.len(self.paths.len());
        for p in &self.paths {
            w.bool(p.is_live());
            path(w, p);
        }
        self.glyphs.write(w);
        w.len(self.ends.len());
        for k in 0..self.ends.len() {
            w.blob(self.cmd(k as u32));
        }
        w.len(self.lists.len());
        for l in &self.lists {
            w.f32s(&[l.size.0, l.size.1]);
            color(w, l.canvas);
            w.bool(l.in_world);
            w.f64(l.time);
            w.len(l.cmds.len());
            for &k in &l.cmds {
                w.u32(k);
            }
            w.len(l.notes.len());
            for n in &l.notes {
                w.str(n);
            }
        }
    }

    /// Reads what [`ListSet::write`] wrote, every command of it, so that [`ListSet::capture`] can't fail later.
    pub fn read(r: &mut Reader<'_>) -> Result<ListSet, CaptureError> {
        let mut set = ListSet {
            images: read_images(r)?,
            ..ListSet::default()
        };
        for _ in 0..r.len(5)? {
            let live = r.bool()?;
            let path = read_path(r)?;
            set.paths.push(Arc::new(if live { path.live() } else { path }));
        }
        set.glyphs = RecordedGlyphs::read(r)?;
        for _ in 0..r.len(5)? {
            let start = r.at();
            let bytes = r.blob()?;
            let mut one = Reader::new(bytes);
            let named = Named {
                images: &set.images,
                paths: Some(&set.paths),
            };
            read_cmd(&mut one, 0, &mut Vec::new(), named, &mut Vec::new()).map_err(|e| CaptureError {
                at: start + 4 + e.at,
                message: e.message,
            })?;
            if !one.done() {
                return Err(r.error("a command has bytes after its end"));
            }
            set.cmds.extend_from_slice(bytes);
            set.ends.push(set.cmds.len());
        }
        for _ in 0..r.len(41)? {
            let [width, height] = r.f32s()?;
            let mut one = One {
                size: (width, height),
                canvas: read_color(r)?,
                in_world: r.bool()?,
                time: r.f64()?,
                cmds: Vec::new(),
                notes: Vec::new(),
            };
            for _ in 0..r.len(4)? {
                let k = r.u32()?;
                if k as usize >= set.ends.len() {
                    return Err(r.error(format!("command {k} isn't in the recording")));
                }
                one.cmds.push(k);
            }
            for _ in 0..r.len(4)? {
                one.notes.push(r.str()?);
            }
            set.lists.push(one);
        }
        Ok(set)
    }
}

/// Makes a [`ListSet`], a list at a time, all of one page: another numbers its own fonts the same.
pub struct ListSetBuilder {
    set: ListSet,
    tables: Tables,
    cmds_at: FastMap<Box<[u8]>, u32>,
}

impl Default for ListSetBuilder {
    fn default() -> ListSetBuilder {
        ListSetBuilder {
            set: ListSet::default(),
            tables: Tables::with_paths(),
            cmds_at: FastMap::default(),
        }
    }
}

impl ListSetBuilder {
    /// Adds `list` as it is at `time`, as [`ListCapture::record`] records it, its glyphs from `engine`, and gives its
    /// number.
    pub fn add(&mut self, list: &DisplayList, time: f64, engine: &mut dyn GlyphSource) -> u32 {
        let baked = Baked::of(list, time);
        self.set.glyphs.add(&baked.list, engine);
        let mut effects = baked.effects.iter().peekable();
        let mut cmds = Vec::with_capacity(baked.list.cmds.len());
        let mut w = Writer::new();
        for (i, cmd) in baked.list.cmds.iter().enumerate() {
            let drawn = effects.next_if(|e| e.cmd == i as u32);
            let drawn = drawn.map_or(&[][..], |e| &e.instances[..]);
            w.bytes.clear();
            write_cmd(&mut w, cmd, &baked.list, &mut self.tables, drawn);
            let k = match self.cmds_at.get(&w.bytes[..]) {
                Some(&k) => k,
                None => {
                    let k = self.set.ends.len() as u32;
                    self.set.cmds.extend_from_slice(&w.bytes);
                    self.set.ends.push(self.set.cmds.len());
                    self.cmds_at.insert(w.bytes.as_slice().into(), k);
                    k
                }
            };
            cmds.push(k);
        }
        self.set.lists.push(One {
            size: baked.list.size,
            canvas: baked.list.canvas,
            in_world: baked.list.in_world,
            time: baked.list.time,
            cmds,
            notes: baked.notes,
        });
        (self.set.lists.len() - 1) as u32
    }

    pub fn finish(self) -> ListSet {
        ListSet {
            images: self.tables.images,
            paths: self.tables.paths.unwrap_or_default(),
            ..self.set
        }
    }
}
