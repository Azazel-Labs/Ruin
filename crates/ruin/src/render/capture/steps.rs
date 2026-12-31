//! A captured frame as steps: what each command of its display list draws, in the order they paint, for a tool that
//! shows a frame being drawn and what each part of it cost.

use super::*;
use ruin_css::sort::Sort as _;

/// One step of a frame: everything one command of its display list draws (a box's background, a run of text, a layer
/// put on the page), as [`FrameCapture::steps`] lists it.
#[derive(Clone, Debug, PartialEq)]
pub struct FrameStep {
    /// The command, an index into the capture's list; [`NONE`] for the page's own color under everything, which is no
    /// command's. A layer's, filter's or mask's step is a command that opens or closes it.
    pub cmd: u32,
    /// The element it draws for, an index into [`PageCapture::elements`]; `None` for what no element drew.
    pub element: Option<u32>,
    /// Its draws, indices into [`DrawTable::draws`]. Empty for an effect or a host's canvas, which the table doesn't
    /// list: their cost isn't known.
    pub draws: Vec<u32>,
    /// The page pixels it may change (x0, y0, x1, y1): its draws' quads together, leaving out those into textures of
    /// its own (a blur's passes) and what the renderer leaves out because something opaque covers it later, which a
    /// replay still paints. `None` when none of it is on the page, or it has no draws.
    pub bounds: Option<[f32; 4]>,
    /// The fragments its draws shade and their estimated cost (see [`Draw::cost`]), leaving out draws that the renderer
    /// does ([`Draw::left_out`]).
    pub fragments: u64,
    pub cost: f64,
    /// The step that puts it on the page, an index into the same list, when it draws into a layer, a filter or a mask:
    /// until that one, nothing of it shows. `None` when it draws on the page itself.
    pub shown_by: Option<u32>,
}

impl FrameCapture {
    /// The frame's steps, in the order they paint: a layer's contents, then the layer. (The renderer draws layers'
    /// contents before anything else: [`DrawTable::draws`] is in its order.) [`FrameCapture::replay_step`] draws the
    /// frame as it stood after one.
    ///
    /// ```
    /// use ruin::document::{Document, Viewport};
    /// use ruin::render::capture::FrameCapture;
    ///
    /// let page = r#"<body style="background: teal"><p style="color: white">Hi</p></body>"#;
    /// let mut doc = Document::from_html("page.html", page);
    /// let viewport = Viewport { width: 64.0, height: 48.0, auto_height: false };
    /// let capture = FrameCapture::next_frame(&mut doc, viewport, 1.0);
    /// let steps = capture.steps();
    /// for step in &steps {
    ///     let element = step.element.map_or("", |e| &capture.page.elements[e as usize].label);
    ///     println!("{element} at {:?} costs {}", step.bounds, step.cost);
    /// }
    /// let whole = capture.replay_step(steps.last().unwrap());
    /// assert_eq!(whole.pixels, capture.render().pixels);
    /// ```
    pub fn steps(&self) -> Vec<FrameStep> {
        let cmds = &self.page.list.list.cmds;
        let mut canvas = Vec::new();
        let mut draws: Vec<Vec<u32>> = vec![Vec::new(); cmds.len()];
        for (i, d) in self.table.draws.iter().enumerate() {
            draws.get_mut(d.cmd as usize).unwrap_or(&mut canvas).push(i as u32);
        }
        // Where each command paints: a group at the command that closes it.
        let groups = self.groups();
        let mut order: Vec<(usize, usize)> = (0..cmds.len())
            .filter(|&c| !draws[c].is_empty() || matches!(cmds[c], Cmd::Effect { .. } | Cmd::Host { .. }))
            .map(|c| (groups.iter().find(|g| g.0 == c).map_or(c, |g| g.1.end - 1), c))
            .collect();
        order.order();
        let mut steps = Vec::with_capacity(order.len() + 1);
        if !canvas.is_empty() {
            steps.push(self.step(NONE, canvas));
        }
        let first = steps.len();
        let mut step_of = vec![NONE; cmds.len()];
        for (i, &(_, c)) in order.iter().enumerate() {
            step_of[c] = (first + i) as u32;
        }
        steps.extend(order.iter().map(|&(_, c)| {
            // The innermost group around it: the one that opened last.
            let around = groups.iter().filter(|g| g.0 != c && g.1.contains(&c));
            let group = around.max_by_key(|g| g.1.start);
            FrameStep {
                shown_by: group.map(|g| step_of[g.0]),
                ..self.step(c as u32, std::mem::take(&mut draws[c]))
            }
        }));
        steps
    }

    /// Command `cmd`'s step, with `draws` its draws, taken to draw on the page.
    fn step(&self, cmd: u32, draws: Vec<u32>) -> FrameStep {
        let of = || draws.iter().map(|&i| &self.table.draws[i as usize]);
        let mut bounds: Option<[f32; 4]> = None;
        for d in of().filter(|d| d.fragments > 0 && !of().any(|o| o.source == d.pass)) {
            let q = d.quad;
            bounds = Some(bounds.map_or(q, |b| [b[0].min(q[0]), b[1].min(q[1]), b[2].max(q[2]), b[3].max(q[3])]));
        }
        FrameStep {
            cmd,
            element: self
                .page
                .cmd_elements
                .get(cmd as usize)
                .copied()
                .filter(|&e| e != NO_ELEMENT),
            bounds,
            fragments: of().filter(|d| d.drawn()).map(|d| d.fragments).sum(),
            cost: of().map(Draw::cost).sum(),
            shown_by: None,
            draws,
        }
    }

    /// The frame as it stood after `step`, one of [`FrameCapture::steps`], drawn with the CPU renderer: what painted up
    /// to it, but nothing in a layer that isn't on the page yet. After the last step it's the whole frame.
    pub fn replay_step(&self, step: &FrameStep) -> crate::paint::cpu::Image {
        let groups = self.groups();
        let cmd = step.cmd as usize;
        let end = match groups.iter().find(|g| g.0 == cmd) {
            Some((_, g)) => g.end,
            None if step.cmd == NONE => 0,
            None => cmd + 1,
        };
        let mut keep: Vec<bool> = (0..self.page.list.list.cmds.len()).map(|c| c < end).collect();
        for (_, g) in groups.into_iter().filter(|(_, g)| g.start < end && g.end > end) {
            keep[g].fill(false);
        }
        let list = self.list_keeping(|c| keep[c]);
        crate::paint::cpu::render(&list, &mut self.page.list.glyphs.clone())
    }

    /// Each group the frame draws into a texture and then puts on the page (a layer, a filter, a mask): the command that
    /// does, and those from the one that opens the group to the one that closes it. A group that the renderer draws
    /// straight onto the page isn't one.
    fn groups(&self) -> Vec<(usize, Range<usize>)> {
        let composites = self.table.draws.iter().filter(|d| d.source != NONE);
        let mut cmds: Vec<usize> = composites.map(|d| d.cmd as usize).collect();
        cmds.sort_unstable();
        cmds.dedup();
        let list = &self.page.list.list.cmds;
        cmds.into_iter()
            .filter_map(|c| Some((c, replay::bracket(list, c)?)))
            .collect()
    }
}
