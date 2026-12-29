//! Paths' programs ([`edges::program`]) and the pieces they're drawn in, kept from one update to the next: a list built
//! again whole for what didn't move (a marker's layer that came or went, stops compacted) cuts again only the paths it
//! draws otherwise, whether a build or a patch made them.
//!
//! A frame that comes to many it hasn't (a map that starts to zoom) looks through the rest of what's in the open
//! transform and makes the others all at once, on several threads. Each then waits here for the build to come to it, so
//! what's drawn is the same on one thread or many.

use std::sync::Arc;

use super::*;
use crate::jobs::Pool;
use crate::paint::cpu::Cuts;
use crate::paint::edges::{self, PathProgram, Units};
use crate::paint::vector::{Path, PathStyle, Transform};

/// How many programs an update makes before it looks ahead for more: fewer (a page that changed a little) aren't worth
/// the look.
const FEW: usize = 8;

/// The transform a patch looks ahead in ([`Programs::looks_ahead`]): every one it draws in at once.
pub(crate) const PATCHED: u32 = u32::MAX;

/// The fewest programs a thread is given: about as long as starting it takes, several times over.
const A_THREAD: usize = 8;

/// The stops patches may make programs of, past as many as the last build has, before those no longer drawn are let go of.
const PATCHED_STOPS: usize = 1 << 12;

/// All a program and its pieces are made from: the path, its transform and style, the size of a pixel, and whether its
/// pieces may be plain fills, and plain lines ([`path::program_pieces`]).
#[derive(Clone, Copy)]
pub(crate) struct Cut<'a> {
    pub(crate) path: &'a Path,
    pub(crate) transform: &'a Transform,
    pub(crate) style: &'a PathStyle,
    pub(crate) unit: f32,
    pub(crate) fills: bool,
    pub(crate) lines: bool,
}

/// A path's key, its transform, its style's key, its unit, and its pieces' kinds ([`Cut`]).
type Key = (u64, [u32; 6], u64, u32, [bool; 2]);

/// A path's program, and the pieces it's drawn in (`None` whole).
#[derive(Debug)]
pub(crate) struct Program {
    pub(crate) program: PathProgram,
    pub(crate) pieces: Option<Vec<path::Piece>>,
}

/// What a [`Cut`] makes: `None` for a path that can't be covered from its edges.
type Made = Option<Arc<Program>>;

impl Cut<'_> {
    fn key(&self) -> Key {
        (
            self.path.key(),
            self.transform.map(f32::to_bits),
            self.style.key(),
            self.unit.to_bits(),
            [self.fills, self.lines],
        )
    }

    fn make(&self) -> Made {
        let program = edges::program(self.path, self.transform, self.style, self.unit)?;
        let pieces = path::program_pieces(&program, self.unit, self.fills, self.lines);
        Some(Arc::new(Program { program, pieces }))
    }
}

/// The programs of the last full build and of the patches since, and those let go of next, unless they're drawn again.
#[derive(Default)]
pub(crate) struct Programs {
    now: FastMap<Key, Made>,
    last: FastMap<Key, Made>,
    building: bool,
    /// The stops of those in `now`: the full build's, and those patches made.
    built: usize,
    patched: usize,
    /// How many this update made, one after another, since it last looked ahead.
    new: usize,
    /// The transform it looked ahead in last.
    looked: Option<u32>,
    /// Clip paths' own, which patches keep too.
    pub(crate) cuts: Cuts,
    /// How many the build kept from before.
    #[cfg(test)]
    pub(crate) kept: usize,
    /// How many were ever made, and of those, how many ahead.
    #[cfg(test)]
    pub(crate) made: usize,
    #[cfg(test)]
    pub(crate) ahead: usize,
    /// Makes each when it's come to, for the tests that compare with that.
    #[cfg(test)]
    pub(crate) off: bool,
}

impl Programs {
    /// Starts a full build: what was kept and this one doesn't draw is let go of after it.
    pub(crate) fn begin(&mut self) {
        self.turn();
        (self.building, self.new, self.looked) = (true, 0, None);
        #[cfg(test)]
        {
            self.kept = 0;
        }
    }

    /// Starts a patch or a splice, or goes on with one: what it makes is kept too.
    pub(crate) fn begin_patch(&mut self) {
        (self.building, self.new, self.looked) = (false, 0, None);
    }

    fn turn(&mut self) {
        std::mem::swap(&mut self.now, &mut self.last);
        self.now.clear();
        (self.built, self.patched) = (0, 0);
    }

    /// `cut`'s program and pieces: those kept, or made.
    pub(crate) fn get(&mut self, cut: Cut<'_>) -> Made {
        // One made again for every frame is drawn once.
        if cut.path.is_live() {
            return cut.make();
        }
        let key = cut.key();
        if let Some(p) = self.now.get(&key) {
            return p.clone();
        }
        let p = match self.last.remove(&key) {
            Some(p) => {
                #[cfg(test)]
                {
                    self.kept += 1;
                }
                p
            }
            None => {
                self.new += 1;
                #[cfg(test)]
                {
                    self.made += 1;
                }
                cut.make()
            }
        };
        self.keep(key, p.clone());
        p
    }

    fn keep(&mut self, key: Key, p: Made) {
        let stops = p.as_ref().map_or(0, |p| p.program.stops.len());
        if self.building {
            self.built += stops;
        } else {
            // A shape that changes each frame leaves one behind each time.
            if self.patched > self.built + PATCHED_STOPS {
                let built = self.built;
                self.turn();
                self.built = built;
            }
            self.patched += stops;
        }
        self.now.insert(key, p);
    }

    /// Whether an update that draws in transform `xform` should look for the programs of what's left in it
    /// ([`Build::programs_after`], [`Build::programs_of`]): once it has made a few, so one whose paths are drawn from
    /// masks, or as before, never does.
    #[inline]
    pub(crate) fn looks_ahead(&self, xform: u32) -> bool {
        #[cfg(test)]
        if self.off {
            return false;
        }
        self.new >= FEW && self.looked != Some(xform)
    }

    /// Makes those of `cuts` it doesn't have, on several threads when there are enough.
    pub(crate) fn make<'a>(&mut self, cuts: impl Iterator<Item = Cut<'a>>, jobs: &Pool) {
        self.new = 0;
        let mut seen = FastSet::default();
        let mut wanted: Vec<(Key, Cut<'_>, Made)> = cuts
            .filter(|cut| !cut.path.is_live())
            .map(|cut| (cut.key(), cut, None))
            .filter(|(key, ..)| !self.now.contains_key(key) && !self.last.contains_key(key) && seen.insert(*key))
            .collect();
        // Asked only when there are enough to share, as asking starts a pool.
        let threads = match wanted.len() / A_THREAD {
            0 | 1 => return,
            most => jobs.threads().clamp(1, most),
        };
        if threads == 1 {
            return;
        }
        profiling::scope!("ruin cut paths");
        // More runs than threads, so one of a few big shapes doesn't hold the others up.
        let next = std::sync::atomic::AtomicUsize::new(0);
        let runs: Vec<_> = wanted.chunks_mut(A_THREAD).map(std::sync::Mutex::new).collect();
        jobs.run(threads, &|_| {
            while let Some(run) = runs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                let mut run = run.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                for (_, cut, made) in run.iter_mut() {
                    *made = cut.make();
                }
            }
        });
        drop(runs);
        #[cfg(test)]
        {
            self.made += wanted.len();
            self.ahead += wanted.len();
        }
        for (key, _, made) in wanted {
            self.keep(key, made);
        }
    }
}

impl Build {
    /// What `path`'s program is made for, drawn in the open transform (whose [`Build::units`] are `units`) with pixels
    /// `unit` of its units across.
    pub(crate) fn cut_of<'a>(
        &self,
        path: &'a Path,
        transform: &'a Transform,
        style: &'a PathStyle,
        brush: &Brush,
        units: &Units,
        unit: f32,
    ) -> Cut<'a> {
        // A gradient's pieces read the program everywhere: where it covers tiles whole, a plain fill can't carry the
        // gradient, and the gradient is the same at a pixel in any piece.
        let fills = matches!(brush, Brush::Solid(_));
        // A straight line's fill is antialiased by the pixel along each axis: only through a transform that keeps its
        // sides level and upright. One the clock scales may turn too.
        let xf = self.xf();
        let [_, b, c, ..] = vector::concat(&xf.fwd, transform);
        let level = b == 0.0 && c == 0.0 && xf.persp.is_none() && !matches!(units, Units::Motion(_));
        Cut {
            path,
            transform,
            style,
            unit,
            fills,
            lines: fills && level,
        }
    }

    /// What `cmd`'s program is made for, drawn in the open transform, as [`Build::edge_path`] draws it: `None` for one
    /// that isn't a path, or that's drawn from a mask.
    fn cut_ahead<'a>(&self, cmd: &'a Cmd) -> Option<Cut<'a>> {
        let Cmd::Path {
            path,
            transform,
            style,
            brush,
        } = cmd
        else {
            return None;
        };
        let xf = self.xf();
        let bounds = edges::bounds_through(path, transform)?;
        let units = self.units();
        if matches!(units, Units::Drawn)
            && self.index < self.edges_from
            && !edges::covers(path, transform, style, &xf, bounds)
            && !edges::sparse(path, transform, style, bounds)
        {
            return None;
        }
        let (unit, _) = units.unit(&xf, transform, bounds)?;
        Some(self.cut_of(path, transform, style, brush, &units, unit))
    }

    /// Makes the programs of the paths `cmds` draw in the open transform, up to where it closes. Those in a transform
    /// inside it are left for when they're come to, as how big they are is up to it.
    pub(crate) fn programs_after(&mut self, cmds: &[Cmd], jobs: &Pool) {
        self.programs.looked = Some(self.xform);
        let mut programs = std::mem::take(&mut self.programs);
        let mut inside = 0usize;
        let cuts = cmds.iter().map_while(|cmd| {
            match cmd {
                Cmd::PushTransform(_) | Cmd::PushProjection(_) => inside += 1,
                Cmd::PopTransform | Cmd::PopProjection if inside == 0 => return None,
                Cmd::PopTransform | Cmd::PopProjection => inside -= 1,
                _ if inside == 0 => return Some(self.cut_ahead(cmd)),
                _ => {}
            }
            Some(None)
        });
        programs.make(cuts.flatten(), jobs);
        self.programs = programs;
    }

    /// Makes the programs of the paths a patch has yet to draw again, those of `visit` from command `from` on, each in
    /// the transform the list's `records` say.
    pub(crate) fn programs_of(
        &mut self,
        list: &DisplayList,
        visit: &[Range<usize>],
        from: usize,
        records: &[CmdRecord],
        jobs: &Pool,
    ) {
        self.programs.looked = Some(PATCHED);
        let open = self.xform;
        let mut programs = std::mem::take(&mut self.programs);
        let cuts: Vec<Cut<'_>> = visit
            .iter()
            .flat_map(|r| r.start.max(from)..r.end.min(list.cmds.len()))
            .filter_map(|i| {
                let cmd = list.cmds.get(i).filter(|c| matches!(c, Cmd::Path { .. }))?;
                self.xform = records.get(i)?.xform;
                self.cut_ahead(cmd)
            })
            .collect();
        self.xform = open;
        programs.make(cuts.into_iter(), jobs);
        self.programs = programs;
    }
}
