//! Persistent shadow slots: list entries remain drawable while absent from either end of an animation.

use super::*;
use crate::style::transition::shadow::{self, Item};

/// One animated shadow slot, retained even when transparent. Renderers evaluate its individual shadow track.
#[derive(Clone, Debug, PartialEq)]
pub struct AnimatedShadow {
    pub node: NodeId,
    pub index: usize,
    pub inset: bool,
    /// Border box for an outer shadow, padding box for an inner one.
    pub base: RRect,
    pub clip_out: RRect,
    /// Conservative bounds over the whole track, in command coordinates.
    pub bounds: [f32; 4],
    /// The underlying value, used when the command is drawn without a track.
    pub value: Item,
}

impl AnimatedShadow {
    pub fn draw(&self, value: Item) -> Cmd {
        let s = value.value;
        let color = if value.present && s.inset == self.inset {
            s.color
        } else {
            Color::TRANSPARENT
        };
        let sigma = s.blur.max(0.0) / 2.0;
        if self.inset {
            Cmd::InsetShadow {
                shape: self.base,
                hole: self.base.outset(-s.spread).translate(s.x, s.y),
                color,
                sigma,
            }
        } else {
            Cmd::Shadow {
                shape: self.base.outset(s.spread).translate(s.x, s.y),
                clip_out: self.clip_out,
                color,
                sigma,
            }
        }
    }

    pub(crate) fn translated(&self, x: f32, y: f32) -> Self {
        let [x0, y0, x1, y1] = self.bounds;
        Self {
            base: self.base.translate(x, y),
            clip_out: self.clip_out.translate(x, y),
            bounds: [x0 + x, y0 + y, x1 + x, y1 + y],
            ..self.clone()
        }
    }

    pub(crate) fn scaled(&self, scale: f32) -> Self {
        let rr = |r: RRect| {
            RRect::new(
                Rect::new(r.rect.x * scale, r.rect.y * scale, r.rect.w * scale, r.rect.h * scale),
                r.radii.map(|v| corner::scale(v, scale)),
            )
        };
        Self {
            base: rr(self.base),
            clip_out: rr(self.clip_out),
            bounds: self.bounds.map(|v| v * scale),
            value: self.value.scaled(scale),
            ..self.clone()
        }
    }
}

/// How far outside its box the moving shadows of `track` may draw.
pub(crate) fn reach(track: &Track) -> f32 {
    shadow::reach(track)
}

pub(crate) fn animated_shadows(cmds: &mut Vec<Cmd>, track: &Track, base: RRect, clip_out: RRect, inset: bool) {
    let count = shadow::lists(track).map(<[_]>::len).max().unwrap_or(0);
    let reach = if inset { 0.0 } else { shadow::reach(track) };
    let r = base.rect;
    for index in (0..count).rev() {
        if !shadow::lists(track).any(|s| s.get(index).is_some_and(|s| s.inset == inset)) {
            continue;
        }
        let crate::style::transition::AnimatedValue::Shadows(own) = &track.to else {
            unreachable!()
        };
        cmds.push(Cmd::AnimatedShadow(Arc::new(AnimatedShadow {
            node: track.node,
            index,
            inset,
            base,
            clip_out,
            bounds: [r.x - reach, r.y - reach, r.right() + reach, r.bottom() + reach],
            value: Item::of(own, index, own),
        })));
    }
}
