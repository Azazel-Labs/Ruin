//! A capture's frame drawn up to one step after another, each picture from the one before it: what a tool that plays a
//! frame shows, many times a second.

use super::*;
use crate::paint::cpu::{Image, Renderer};
use crate::paint::{Paint, RRect};
use crate::style::values::Color;

/// Draws a [`FrameCapture`]'s [steps](FrameCapture::steps), each from the picture of the last, so that going to the next
/// one costs what the step does and not the whole frame.
///
/// A layer's contents show as they're drawn, as the layer will have them on the page: [`FrameCapture::replay_step`]
/// leaves them out until the layer is put there.
pub(crate) struct StepPlayer {
    cpu: Renderer,
    glyphs: crate::paint::capture::RecordedGlyphs,
    /// The frame's list, with a box of no size in place of each command that hasn't drawn yet.
    list: DisplayList,
    /// How many of its commands have been reached, or `None` before the first picture.
    reached: Option<usize>,
}

/// A command that draws nothing. The list keeps as many commands as the frame's, so that the renderer can compare them.
fn nothing() -> Cmd {
    Cmd::Fill {
        shape: RRect::new(crate::document::Rect::new(0.0, 0.0, 0.0, 0.0), [0.0; 4]),
        paint: Paint::Solid(Color::TRANSPARENT),
        joins: [false; 4],
    }
}

impl StepPlayer {
    pub(crate) fn new(capture: &FrameCapture) -> StepPlayer {
        let mut list = capture.page.list.list.clone();
        for cmd in list.cmds.iter_mut().filter(|c| replay::draws(c)) {
            *cmd = nothing();
        }
        StepPlayer {
            cpu: Renderer::new(),
            glyphs: capture.page.list.glyphs.clone(),
            list,
            reached: None,
        }
    }

    /// How many of the list's commands have drawn once `step` has.
    pub(crate) fn through(capture: &FrameCapture, step: Option<&FrameStep>) -> usize {
        let cmds = &capture.page.list.list.cmds;
        match step.map(|s| s.cmd as usize) {
            // The page's own color, which is there from the start.
            None => 0,
            Some(c) if c >= cmds.len() => 0,
            Some(c) => replay::bracket(cmds, c).map_or(c + 1, |r| r.end),
        }
    }

    /// The frame as it stood after `step` of `capture`, the one this was made of; before any step when it's `None`.
    pub(crate) fn after(&mut self, capture: &FrameCapture, step: Option<&FrameStep>) -> &Image {
        let cmds = &capture.page.list.list.cmds;
        let to = StepPlayer::through(capture, step);
        let from = self.reached.replace(to);
        let at = from.unwrap_or(0);
        let mut changed = Vec::new();
        for i in at.min(to)..at.max(to) {
            if replay::draws(&cmds[i]) {
                self.list.cmds[i] = if i < to { cmds[i].clone() } else { nothing() };
                changed.push(i..i + 1);
            }
        }
        self.cpu
            .render(&self.list, &mut self.glyphs, from.map(|_| changed.as_slice()))
    }

    /// The parts of the picture that the last [`StepPlayer::after`] drew again, each `(x, y, width, height)`.
    #[cfg(feature = "reflector")]
    pub(crate) fn redrawn(&self) -> impl ExactSizeIterator<Item = (u32, u32, u32, u32)> + '_ {
        self.cpu.redrawn()
    }
}
