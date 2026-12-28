//! Read-only snapshots of the live motion state, separate from base-cascade replay.
use super::*;
use crate::style::{
    animation::{KeyframeSource, Timing},
    transition::{AnimatedValue, Track},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MotionPhase {
    Before,
    Active { iteration: u64 },
    After,
}

/// A named animation's clock, including animations with no retained property tracks.
#[derive(Clone, Debug)]
pub struct MotionAnimation {
    pub name: Arc<str>,
    pub start: f64,
    /// Negative during the delay; held at its paused value, when paused.
    pub elapsed: f64,
    pub timing: Timing,
    pub phase: MotionPhase,
    /// The rule selected at the last style update, not a new pending stylesheet replacement.
    pub source: Option<KeyframeSource>,
}

/// A retained transition or property animation, in the document's unscaled coordinate space.
#[derive(Clone, Debug)]
pub struct MotionTrack {
    pub track: Track,
    pub sampled: AnimatedValue,
    /// Directed progress for keyframes, eased progress for a transition. None means the
    /// animation has no effect in this fill phase and the underlying value is sampled.
    pub progress: Option<f32>,
    pub source: Option<KeyframeSource>,
}

/// A custom-effect parameter transition using the same clock as ordinary paint tracks.
#[derive(Clone, Debug)]
pub struct MotionEffect {
    pub ramp: ParamRamp,
    pub sampled: crate::fx::effect::Value,
}

/// The last applied animation/transition state sampled at the document's current clock.
/// This does not replay pending styles, advance the clock, consume events or retain history.
#[derive(Clone, Debug)]
pub struct MotionReport {
    pub node: NodeId,
    pub owner: NodeId,
    pub pseudo: PseudoElement,
    pub time: f64,
    pub animations: Vec<MotionAnimation>,
    pub tracks: Vec<MotionTrack>,
    pub effects: Vec<MotionEffect>,
}

impl Document {
    /// Inspect live animation clocks, resolved keyframes, sampled property values and effect ramps.
    /// Returns None before the first update or for a removed/non-element node. Generated boxes
    /// identify their authored owner and pseudo target. Sources belong to this document.
    /// Transition declarations require a separate opt-in [`Document::capture_motion`] observer.
    /// Inherited paint-track consumers are not replayed here.
    pub fn inspect_motion(&self, node: NodeId) -> Option<MotionReport> {
        self.current.as_ref()?;
        self.tree.element(node)?;
        let time = self.media.time;
        let (owner, pseudo) = animate::inspect::target(&self.tree, node);
        let animations = self.animating.inspect(node, time);
        let tracks = self
            .media
            .tracks
            .iter()
            .filter(|t| t.node == node)
            .map(|t| {
                let progress = t.animation.as_ref().map_or_else(
                    || Some(t.progress(time)),
                    |a| a.progress(a.held.map_or(time - t.start, f64::from), t.duration),
                );
                let source = t.animation.as_ref().and_then(|a| {
                    animations
                        .iter()
                        .rev()
                        .find(|t| t.name == a.name)
                        .and_then(|t| t.source.clone())
                });
                MotionTrack {
                    track: t.clone(),
                    sampled: t.at(time),
                    progress,
                    source,
                }
            })
            .collect();
        let effects = self
            .media
            .ramps
            .iter()
            .filter(|r| r.node == node)
            .map(|r| MotionEffect {
                ramp: r.clone(),
                sampled: r.ramp.at(r.to, time),
            })
            .collect();
        Some(MotionReport {
            node,
            owner,
            pseudo,
            time,
            animations,
            tracks,
            effects,
        })
    }
}

#[cfg(test)]
mod tests;
