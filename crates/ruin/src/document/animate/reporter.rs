//! Reusable animation-event cursors. Application and inspector readers keep independent baselines.
use super::{Phase, event_target, timeline::Timeline};
use crate::document::{AnimationEvent, AnimationEventKind};
use crate::dom::{NodeId, Tree};
use crate::style::selector::PseudoElement;
use std::sync::Arc;

#[derive(Clone, Debug, Default)]
pub(crate) struct Reporter {
    on: bool,
    reported: Vec<Reported>,
}

/// How far an animation's events have been reported.
#[derive(Clone, Debug)]
struct Reported {
    node: NodeId,
    target: (NodeId, PseudoElement),
    name: Arc<str>,
    /// Which one of that name it is (see [`Timeline::nth`]).
    nth: u32,
    phase: Phase,
    /// Seconds of it played as of the last sync, for a cancel.
    elapsed: f64,
    /// Whether this sync found its track.
    found: bool,
}

/// Whether an app hears of `t`: not of Ruin's own, nor of one in the picture of an element that has left, whose node
/// it doesn't know.
fn told(tree: &Tree, t: &Timeline) -> bool {
    !t.user_agent() && !tree.is_leaving(t.node)
}

impl Reporter {
    pub(super) fn active(&self) -> bool {
        self.on && self.reported.iter().any(|r| r.phase != Phase::Ended)
    }

    pub(super) fn needs_clock(&self, timelines: &[Timeline]) -> bool {
        self.on
            && timelines
                .iter()
                .any(|t| t.held.is_none() && self.find(t).is_ok_and(|i| self.reported[i].phase != Phase::Ended))
    }

    pub(super) fn retain(
        &mut self,
        timelines: &[Timeline],
        time: f64,
        tree: &Tree,
        mut emit: impl FnMut(AnimationEvent),
    ) {
        let live = |n: &NodeId| tree.get(*n).is_some();
        for r in &self.reported {
            if !live(&r.node) && live(&r.target.0) && r.phase != Phase::Ended {
                let elapsed = timelines
                    .iter()
                    .find(|t| t.node == r.node && t.is(&r.name, r.nth))
                    .map_or(r.elapsed, |t| t.phase(time).1);
                emit(AnimationEvent {
                    node: r.target.0,
                    pseudo: r.target.1,
                    name: r.name.clone(),
                    kind: AnimationEventKind::Cancel,
                    elapsed: elapsed as f32,
                });
            }
        }
        self.reported.retain(|r| live(&r.node));
    }

    #[cfg(feature = "event-trace")]
    pub(super) fn sample(&mut self, timelines: &[Timeline], time: f64) {
        let mut lo = 0;
        for report in &mut self.reported {
            while timelines.get(lo).is_some_and(|t| t.node < report.node) {
                lo += 1;
            }
            if let Some(t) = timelines[lo..]
                .iter()
                .take_while(|t| t.node == report.node)
                .find(|t| t.is(&report.name, report.nth))
            {
                report.elapsed = t.phase(time).1;
            }
        }
    }

    pub(super) fn sample_node(&mut self, node: NodeId, timelines: &[Timeline], time: f64) {
        let first = self.reported.partition_point(|r| r.node < node);
        for report in self.reported[first..].iter_mut().take_while(|r| r.node == node) {
            if let Some(t) = timelines.iter().find(|t| t.is(&report.name, report.nth)) {
                report.elapsed = t.phase(time).1;
            }
        }
    }

    /// Starts reporting where animations get to, for the event log. Those playing in `media` as it
    /// starts are taken as they are, reporting nothing of where they got to before.
    pub(super) fn start(&mut self, timelines: &[Timeline], time: f64, tree: &Tree) {
        if !self.on {
            for t in timelines.iter().filter(|t| told(tree, t)) {
                if let Err(at) = self.find(t) {
                    let (phase, elapsed) = t.phase(time);
                    self.reported.insert(
                        at,
                        Reported {
                            node: t.node,
                            target: event_target(tree, t.node),
                            name: t.name.clone(),
                            nth: t.nth,
                            phase,
                            elapsed,
                            found: true,
                        },
                    );
                }
            }
        }
        self.on = true;
    }

    pub(super) fn stop(&mut self) {
        self.reported.clear();
        self.on = false;
    }

    /// Where animation `t` is in the reported list, or where it would go.
    fn find(&self, t: &Timeline) -> Result<usize, usize> {
        self.reported
            .binary_search_by(|r| (r.node, &r.name, r.nth).cmp(&(t.node, &t.name, t.nth)))
    }

    /// `find` for a report at `lo` or after, where those of its element start if it has any.
    fn find_from(&self, lo: usize, t: &Timeline) -> Result<usize, usize> {
        let mut i = lo;
        while let Some(r) = self.reported.get(i).filter(|r| r.node == t.node) {
            match (&r.name, r.nth).cmp(&(&t.name, t.nth)) {
                std::cmp::Ordering::Less => i += 1,
                std::cmp::Ordering::Equal => return Ok(i),
                std::cmp::Ordering::Greater => break,
            }
        }
        Err(i)
    }

    /// Events follow named timelines, independent of whether any property currently paints.
    pub(super) fn sync(
        &mut self,
        timelines: &[Timeline],
        time: f64,
        tree: &Tree,
        mut emit: impl FnMut(AnimationEvent),
    ) {
        if !self.on {
            return;
        }
        let mut push = |r: &Reported, kind, elapsed: f64| {
            emit(AnimationEvent {
                node: r.target.0,
                pseudo: r.target.1,
                name: r.name.clone(),
                kind,
                elapsed: elapsed as f32,
            })
        };
        for r in &mut self.reported {
            r.found = false;
        }
        let mut lo = 0;
        for t in timelines.iter().filter(|t| told(tree, t)) {
            let (now, elapsed) = t.phase(time);
            while self.reported.get(lo).is_some_and(|r| r.node < t.node) {
                lo += 1;
            }
            let found = self.find_from(lo, t);
            let at = match found {
                Ok(i) => i,
                Err(at) => {
                    // New this sync: started already if its delay was none, or negative.
                    let r = Reported {
                        node: t.node,
                        target: event_target(tree, t.node),
                        name: t.name.clone(),
                        nth: t.nth,
                        phase: now,
                        elapsed,
                        found: true,
                    };
                    if now != Phase::Waiting {
                        let start = f64::from(-t.timing.delay).clamp(0.0, elapsed);
                        push(&r, AnimationEventKind::Start, t.active(start));
                    }
                    if now == Phase::Ended {
                        push(&r, AnimationEventKind::End, t.active(elapsed));
                    }
                    self.reported.insert(at, r);
                    continue;
                }
            };
            let r = &mut self.reported[at];
            r.found = true;
            r.elapsed = elapsed;
            let was = std::mem::replace(&mut r.phase, now);
            let r = &self.reported[at];
            match (was, now) {
                // A trigger plays one that ended again, or back from its end.
                (Phase::Ended, Phase::Playing(_)) if t.triggered.is_some() => {
                    push(r, AnimationEventKind::Start, t.active(0.0));
                }
                // Restarted, or nothing passed.
                _ if now <= was => {}
                (Phase::Waiting, _) => {
                    push(r, AnimationEventKind::Start, t.active(0.0));
                    if now == Phase::Ended {
                        push(r, AnimationEventKind::End, t.active(elapsed));
                    }
                }
                (Phase::Playing(_), Phase::Playing(n)) => {
                    push(
                        r,
                        AnimationEventKind::Iteration,
                        t.active(n as f64 * f64::from(t.timing.duration)),
                    );
                }
                (Phase::Playing(_), _) => push(r, AnimationEventKind::End, t.active(elapsed)),
                (Phase::Ended, _) => {}
            }
        }
        // Gone before their end.
        self.reported.retain(|r| {
            if !r.found && r.phase != Phase::Ended {
                push(r, AnimationEventKind::Cancel, r.elapsed);
            }
            r.found
        });
    }
}
