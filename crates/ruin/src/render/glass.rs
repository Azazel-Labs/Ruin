//! `backdrop-filter` on an element that draws in layers of its own: a blend mode's, a mask's, a filter's
//! ([`Cmd::Backdrop`](crate::paint::Cmd::Backdrop)'s `own`). What it reads is under them all, in a pass that's drawn
//! after theirs, so what it's drawn in can't be: once the innermost closes, what it drew becomes a layer of a late pass,
//! over the glass, and that and the element's other layers are drawn when the pass under them gets there, after the
//! backdrop's own passes ([`PassItem::Backdrop`]).

use std::sync::Arc;

use super::*;
use crate::paint::FilterStep;

/// The glass of an element whose own layers are open.
pub(crate) struct Glass {
    /// How many passes are open in the innermost of its layers that's open.
    inner: usize,
    /// The one open under all of them, which the glass reads.
    under: usize,
    /// Its backdrop, once the first of its layers closed.
    backdrop: Option<usize>,
    steps: Arc<[FilterStep]>,
    animation: Option<FilterAnimationOpen>,
    scale: f32,
    clip: u32,
    /// The pixels it shows in, and those it reads.
    view: [i32; 4],
    read: [i32; 4],
}

impl Build {
    /// Notes the glass of an element that opened `own` layers of its own, drawn as they close. It's read where `view` is,
    /// in pixels, as far as `reach` more.
    pub(crate) fn own_glass(
        &mut self,
        own: usize,
        steps: &Arc<[FilterStep]>,
        animation: Option<FilterAnimationOpen>,
        reach: i32,
    ) {
        // A patch that moves it builds it again.
        if self.loose() {
            self.keep_same_scale();
        } else {
            self.bounds_through_transforms();
        }
        let inner = self.open.len();
        let under = inner - 1 - own;
        let Some(view) = self.clip_pass_bounds() else { return };
        let within = match self.sheet.filter(|_| under == 0) {
            Some(s) => s.bounds,
            None => self.passes[self.open[under].0].bounds,
        };
        let read = intersect_px(grow(view, reach), within);
        if empty_px(read) {
            return;
        }
        self.glass.push(Glass {
            inner,
            under,
            backdrop: None,
            steps: steps.clone(),
            animation,
            scale: self.xf().scale,
            clip: self.clip,
            view,
            read,
        });
    }

    /// Before the innermost pass closes: if it's a layer of an element with glass, makes it a late one, over the glass
    /// when it's the innermost. Returns whether it is.
    pub(crate) fn close_over_glass(&mut self) -> bool {
        let Some(mut glass) = self.glass.pop_if(|g| g.inner == self.open.len()) else {
            return false;
        };
        let backdrop = match glass.backdrop {
            Some(k) => k,
            None => self.start_glass(&mut glass),
        };
        glass.backdrop = Some(backdrop);
        self.move_late();
        self.end_glass(backdrop);
        glass.inner -= 1;
        // What its other layers draw is what's in it.
        if glass.inner > glass.under + 1 {
            self.glass.push(glass);
        }
        self.glass_until = self.hot.len() as u32;
        true
    }

    /// Every pass since backdrop `k`'s copy is its own.
    fn end_glass(&mut self, k: usize) {
        self.backdrops[k].end = self.passes.len();
        for pass in &mut self.passes[self.backdrops[k].copy..] {
            pass.late = true;
        }
    }

    /// Closes a filter, whose passes are its element's glass's too if it has any.
    pub(crate) fn close_filter(&mut self) {
        let backdrop = self
            .glass
            .last()
            .map_or(self.backdrops.len(), |g| g.backdrop.unwrap_or(self.backdrops.len()));
        let own = self.close_over_glass();
        self.pop_filter();
        if own {
            self.end_glass(backdrop);
        }
    }

    /// Draws `glass` and what the innermost pass holds over it, in a pass that takes its place. Returns its backdrop.
    fn start_glass(&mut self, glass: &mut Glass) -> usize {
        let (content, opacity, drawn, cmd) = self.open.pop().expect("the element's own layer");
        let was = &self.passes[content];
        let (bounds, kind, placed) = (was.bounds, was.kind, was.composited);
        let pass = self.open_pass(Some(bounds), kind);
        self.passes[pass].composited = placed;
        self.open.pop();
        self.open.push((pass, opacity, [0.0; 4], cmd));
        let copy = self.passes.len();
        let items = self.item_pool.pop().unwrap_or_default();
        self.passes.push(Pass {
            bounds: glass.read,
            items,
            composited: true,
            target: 0,
            offset: [0; 2],
            late: true,
            kind: PassKind::BackdropCopy,
        });
        let backdrop = self.backdrops.len();
        let (parent, ..) = self.open[glass.under];
        self.passes[parent].items.push(PassItem::Backdrop(backdrop));
        self.backdrops.push(BackdropPasses {
            copy,
            end: copy + 1,
            through: self.sheet.filter(|_| glass.under == 0).map_or(0, |s| s.composite),
        });
        let clip = std::mem::replace(&mut self.clip, glass.clip);
        let place = (glass.read, glass.view, glass.scale);
        self.backdrop_passes(copy, &glass.steps, glass.animation.take(), place);
        // What's over it was clipped and faded as it was drawn.
        self.clip = 0;
        let over = match placed {
            true => Some(bounds),
            false => self.drawn_pixels(drawn),
        };
        self.passes[content].composited = false;
        if let Some(b) = over.filter(|_| !self.passes[content].items.is_empty()) {
            self.passes[content].bounds = b;
            self.passes[content].composited = true;
            self.layer_texels += texels(b);
            self.whole_layer(content, b, 1.0);
        }
        self.clip = clip;
        backdrop
    }

    /// Moves what the innermost pass holds to a new one: it's drawn after every pass so far.
    fn move_late(&mut self) {
        let empty = self.item_pool.pop().unwrap_or_default();
        let to = self.passes.len();
        let innermost = &mut self.open.last_mut().expect("the element's own layer").0;
        let was = &mut self.passes[*innermost];
        let pass = Pass {
            bounds: was.bounds,
            items: std::mem::replace(&mut was.items, empty),
            composited: std::mem::replace(&mut was.composited, false),
            target: 0,
            offset: [0; 2],
            late: true,
            kind: was.kind,
        };
        *innermost = to;
        self.passes.push(pass);
    }
}
