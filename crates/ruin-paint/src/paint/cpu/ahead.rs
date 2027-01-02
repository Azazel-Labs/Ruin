//! Making ready on several threads what a drawing's new paths are drawn from: their masks, or the programs of those
//! covered from their edges. The drawing finds them kept, and makes any that's missing itself.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

use super::edge_path::{Program, ProgramKey};
use super::path::Way;
use super::*;

/// The fewest new paths worth other threads' time.
const LEAST: usize = 4;

/// Room for each thread to make masks in.
#[derive(Default)]
pub(super) struct Ahead {
    rooms: Vec<Mutex<MaskScratch>>,
}

/// A path to make ready, as its command has it, and what it's drawn from.
struct Todo<'a> {
    path: (&'a Path, &'a Transform, &'a PathStyle),
    way: Way,
    made: Mutex<Option<Made>>,
}

enum Made {
    Mask(vector::MaskKey, PathMask),
    Program(ProgramKey, Option<Program>),
}

impl Ahead {
    /// Makes the paths of `list` ready that `r`, its page's transform `page`, has nothing kept for: those in the ranges
    /// `changed`, or all. Before that, what's kept and wasn't used lately goes when it's a lot.
    pub(super) fn make(
        &mut self,
        jobs: &dyn crate::jobs::Jobs,
        (r, page): (&mut Raster, Xf),
        list: &DisplayList,
        changed: Option<&[Range<usize>]>,
    ) {
        r.trim_paths();
        // A browser's page draws on one thread, so this isn't in it.
        if cfg!(target_family = "wasm") {
            return;
        }
        let all = 0..list.cmds.len();
        let changed = changed.unwrap_or(std::slice::from_ref(&all));
        // Most drawings change none, which only what changed is gone through to find.
        let mut paths = changed.iter().flat_map(|c| &list.cmds[c.clone()]);
        if jobs.threads() < 2
            || paths
                .by_ref()
                .filter(|c| matches!(c, Cmd::Path { .. }))
                .nth(LEAST - 1)
                .is_none()
        {
            return;
        }
        let mut ranges = changed.iter().peekable();
        // In order, as the commands are gone through. One that the clock changes is another path by the time it's drawn.
        let mut new = |i: usize| {
            while ranges.next_if(|c| c.end <= i).is_some() {}
            ranges.peek().is_some_and(|c| c.contains(&i))
                && list.animated.binary_search_by_key(&i, |a| a.0 as usize).is_err()
        };
        let mut todo = Vec::new();
        // As the drawing opens them. What's in a projection is left to it.
        let mut xfs = vec![page];
        let mut projected = 0usize;
        for (i, cmd) in list.cmds.iter().enumerate() {
            let xf = xfs.last().expect("the page's own");
            match cmd {
                Cmd::PushTransform(t) => xfs.push(xf.then(t)),
                Cmd::PopTransform if xfs.len() > 1 => drop(xfs.pop()),
                Cmd::PushProjection(_) => projected += 1,
                Cmd::PopProjection => projected = projected.saturating_sub(1),
                Cmd::Path {
                    path, transform, style, ..
                } if new(i) && projected == 0 && xf.scale > 0.0 => {
                    let way = Way::of(path, transform, style, xf);
                    if !r.has(&way) {
                        todo.push(Todo {
                            path: (path, transform, style),
                            way,
                            made: Mutex::new(None),
                        });
                    }
                }
                _ => {}
            }
        }
        if todo.len() < LEAST {
            return;
        }
        profiling::scope!("ruin make paths ready");
        let count = (jobs.threads() + 1).min(todo.len());
        if self.rooms.len() < count {
            self.rooms.resize_with(count, Default::default);
        }
        // Each task takes the next path until none is left, as some take far longer than others.
        let (next, rooms) = (AtomicUsize::new(0), &self.rooms);
        jobs.run(count, &|i| {
            let mut room = rooms[i].lock().unwrap_or_else(PoisonError::into_inner);
            while let Some(todo) = todo.get(next.fetch_add(1, Ordering::Relaxed)) {
                let (path, t, style) = todo.path;
                let made = match &todo.way {
                    Way::Mask(key, whole) => Made::Mask(*key, PathMask::new(path, t, style, *whole, &mut room)),
                    Way::Edges(key) => Made::Program(*key, Program::new(path, t, style, key)),
                };
                *todo.made.lock().unwrap_or_else(PoisonError::into_inner) = Some(made);
            }
        });
        for todo in todo {
            match todo.made.into_inner().unwrap_or_else(PoisonError::into_inner) {
                Some(Made::Mask(key, mask)) => Arc::make_mut(&mut r.paths).insert(key, mask),
                Some(Made::Program(key, program)) => Arc::make_mut(&mut r.programs).insert(key, program),
                None => {}
            }
        }
    }
}
