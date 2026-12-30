//! Whether text is drawn from masks or from distance fields as its transforms show it, and what a patch may make of them
//! while what was built stays as a build would draw it.

use super::*;

/// What may become of a transform while the text inside stays drawn as a build would: from masks or from fields.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TextLimits {
    /// Whether it must stay one that only moves, one that only turns or mirrors whole pixels, or neither.
    pub(crate) by_shape: bool,
    /// How much the transition that moves it may scale it at most, from and to ([`Motion::most`]).
    pub(crate) motion: [f32; 2],
}

impl TextLimits {
    pub(crate) const NONE: TextLimits = TextLimits {
        by_shape: false,
        motion: [0.0, f32::INFINITY],
    };
}

impl XfInfo {
    /// What the transition that moves it makes of it.
    pub(crate) fn text_motion(&self) -> Motion {
        Motion {
            most: self.motion[1],
            reshapes: self.reshapes,
        }
    }

    /// Whether the text inside is as a build would draw it with `xf`, what a patch makes of it.
    pub(crate) fn holds_text(&self, xf: &Xf) -> bool {
        !self.text.by_shape || (self.xf.motion.reshapes && xf.motion.reshapes) || shape(&self.xf) == shape(xf)
    }

    /// Whether the text inside is as a build would draw it when this one, which only moves from `outer` and is drawn from its
    /// record ([`XfInfo::relative`]), becomes `local`.
    pub(crate) fn holds_text_moved(&self, outer: &Xf, local: &vector::Transform) -> bool {
        !self.text.by_shape
            || shape(outer) != [false, true]
            || vector::keeps_pixels(&self.local) == vector::keeps_pixels(local)
    }

    /// Whether it is with another transition moving it, that scales or turns it if it `reshapes` and scales it by `most`.
    pub(crate) fn holds_text_motion(&self, Motion { most, reshapes }: Motion) -> bool {
        let [lo, hi] = self.text.motion;
        (!self.text.by_shape || self.reshapes == reshapes) && most >= lo && most <= hi
    }
}

/// What of `xf` says how text inside is drawn: whether it only moves, and whether it keeps to whole pixels otherwise.
fn shape(xf: &Xf) -> [bool; 2] {
    let moves = xf.moves_only();
    [moves, !moves && xf.keeps_pixels]
}

impl Build {
    /// [`Xf::shows_text`] of the open transform, without composing one that only moves from its parent's.
    #[inline]
    pub(crate) fn shows_text(&self) -> Option<Shown> {
        let i = &self.xf_info[self.xform as usize];
        match i.relative {
            true => {
                let outer = &self.xf_info[i.parent as usize].xf;
                match vector::is_translation(&i.local) && shape(outer) != [false, true] {
                    true => outer.shows_text(),
                    false => self.xf().shows_text(),
                }
            }
            false => i.xf.shows_text(),
        }
    }

    /// Limits what a patch may make of the open transforms to what leaves a run of text, `size` pixels to the em and drawn from
    /// fields if it's `from_fields`, as a build would draw it ([`TextFields::draw`]).
    pub(crate) fn keep_text(&mut self, fields: &TextFields, size: f32, from_fields: bool) {
        let xf = self.xf();
        let Some(shown) = xf.shows_text() else { return };
        let still = fields.draw(size, Shown::Still, 0.0);
        let most = match shown {
            Shown::Still => 1.0,
            Shown::Zoomed(most) => most,
        };
        let zoomed = fields.draw(size, Shown::Zoomed(most), 0.0);
        // Where being scaled or turned at all changes it, one that isn't may not be, and one that is may not stop.
        let by_shape = still != zoomed;
        let flip = fields.zoomed_from / (size * most);
        let [lo, hi] = match (zoomed == from_fields, from_fields) {
            (false, _) => [0.0, f32::INFINITY],
            (true, true) => [flip * (1.0 - 1e-6), f32::INFINITY],
            (true, false) => [0.0, flip * (1.0 - 1e-6)],
        };
        let mut x = self.xform as usize;
        while x != 0 {
            let info = &mut self.xf_info[x];
            info.text.by_shape |= by_shape;
            if info.moving {
                let [from, to] = &mut info.text.motion;
                *from = from.max(info.motion[1] * lo);
                *to = to.min(info.motion[1] * hi);
            } else {
                info.scales = [info.scales[0].max(lo), info.scales[1].min(hi)];
            }
            x = info.parent as usize;
        }
    }
}
