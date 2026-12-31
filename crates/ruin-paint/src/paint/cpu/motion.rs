//! What transitions make of a transform while they run, which says how the text inside is drawn.

use super::*;

/// What the transitions a transform is in make of it at any time, which says how text inside is drawn: the same way for as
/// long as they run, as a renderer that only moves what it drew can't draw it another way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    /// How much it scales what's inside at most: its scale when nothing moves it.
    pub most: f32,
    /// Whether they scale or turn it.
    pub reshapes: bool,
}

impl Motion {
    /// `list`'s command `i`, if it's a transform that a transition moves: what that makes of it, in its parent's units.
    pub fn of(list: &DisplayList, i: usize) -> Option<Motion> {
        motion_of(list, i).map(|t| Motion {
            most: list.tracks[t].scales()[1],
            reshapes: list.tracks[t].reshapes(),
        })
    }
}

/// The transition that moves transform `cmd` of `list`, if one does.
pub fn motion_of(list: &DisplayList, cmd: usize) -> Option<usize> {
    if list.animated.is_empty() || !matches!(list.cmds.get(cmd), Some(Cmd::PushTransform(_))) {
        return None;
    }
    let k = list.animated.binary_search_by_key(&(cmd as u32), |a| a.0).ok()?;
    let t = list.animated[k].1 as usize;
    list.tracks
        .get(t)
        .is_some_and(|t| matches!(t.to, AnimatedValue::Transform(_)))
        .then_some(t)
}

impl Xf {
    /// It, opened inside `outer`, as a transition that makes `motion` of it moves it.
    pub fn moving(self, outer: &Xf, motion: Motion) -> Xf {
        let motion = Motion {
            most: outer.motion.most * motion.most,
            reshapes: outer.motion.reshapes || motion.reshapes,
        };
        Xf {
            motion,
            keeps_pixels: false,
            ..self
        }
    }

    /// How text inside is seen, for [`TextFields::draw`]: `None` in perspective, where its scale changes across it. Vertical
    /// text's letters, turned by a quarter onto whole pixels, are still, as a mask's texels are pixels there too.
    #[inline]
    pub fn shows_text(&self) -> Option<Shown> {
        match self.persp {
            Some(_) => None,
            None if self.keeps_pixels => Some(Shown::Still),
            None if !self.motion.reshapes && vector::is_translation(&self.fwd) => Some(Shown::Still),
            None => Some(Shown::Zoomed(self.motion.most)),
        }
    }
}
