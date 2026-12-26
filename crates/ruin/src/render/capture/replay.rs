//! Drawing a captured frame again only part of the way: as it stood when draw N was drawn, with the CPU
//! renderer, from the capture alone.

use super::*;

/// Whether `cmd` draws something (rather than opening or closing what others draw in).
pub(crate) fn draws(cmd: &Cmd) -> bool {
    matches!(
        cmd,
        Cmd::Fill { .. }
            | Cmd::Border { .. }
            | Cmd::Shadow { .. }
            | Cmd::InsetShadow { .. }
            | Cmd::AnimatedShadow(_)
            | Cmd::SeamUnderlay(_)
            | Cmd::Glyphs { .. }
            | Cmd::Path { .. }
            | Cmd::Image { .. }
            | Cmd::Host { .. }
            | Cmd::Effect { .. }
            | Cmd::Backdrop { .. }
    )
}

/// How a command nests: +1 for one that opens, -1 for one that closes, 0 for the rest.
fn nests(cmd: &Cmd) -> i32 {
    match cmd {
        Cmd::PushClip(_)
        | Cmd::PushClipPath(_)
        | Cmd::PushLayer { .. }
        | Cmd::PushOpacity { .. }
        | Cmd::PushFilter(_)
        | Cmd::PushMask { .. }
        | Cmd::PushTransform(_)
        | Cmd::PushProjection(_) => 1,
        Cmd::PopClip
        | Cmd::PopLayer
        | Cmd::PopOpacity
        | Cmd::PopFilter
        | Cmd::PopMask
        | Cmd::PopTransform
        | Cmd::PopProjection => -1,
        _ => 0,
    }
}

/// The commands from the one that opens what `cmd` opens or closes to the one that closes it.
pub(crate) fn bracket(cmds: &[Cmd], cmd: usize) -> Option<Range<usize>> {
    let n = nests(cmds.get(cmd)?);
    let mut depth = 0;
    if n > 0 {
        for (i, c) in cmds.iter().enumerate().skip(cmd) {
            depth += nests(c);
            if depth == 0 {
                return Some(cmd..i + 1);
            }
        }
    } else if n < 0 {
        for i in (0..=cmd).rev() {
            depth += nests(&cmds[i]);
            if depth == 0 {
                return Some(i..cmd + 1);
            }
        }
    }
    None
}

impl FrameCapture {
    /// The list with only the drawing commands `keep` says, the rest of its commands as they are.
    pub(crate) fn list_keeping(&self, keep: impl Fn(usize) -> bool) -> DisplayList {
        let list = &self.page.list.list;
        let mut out = list.clone();
        out.cmds = list
            .cmds
            .iter()
            .enumerate()
            .filter(|&(i, c)| !draws(c) || keep(i))
            .map(|(_, c)| c.clone())
            .collect();
        out
    }

    /// The frame's list without commands `cmds`' draws (what they open and close stays): what the frame would
    /// draw had they not been there, to time against the whole on a GPU.
    pub fn list_without(&self, cmds: &[u32]) -> DisplayList {
        self.list_keeping(|c| !cmds.contains(&(c as u32)))
    }

    /// Whether [`FrameCapture::list_without`] takes command `cmd`'s draws out: it draws something, rather than
    /// open or close a group (a filter, a layer, a mask) whose composite it's drawn for.
    pub fn can_take_out(&self, cmd: u32) -> bool {
        self.page.list.list.cmds.get(cmd as usize).is_some_and(draws)
    }

    /// Which commands have drawn once draw `n` (in [`DrawTable::draws`]' order) is drawn: those with a draw at
    /// or before it, and those that draw nothing the table counts (an effect, a canvas) before its command;
    /// but nothing in a layer whose composite comes after it, which isn't on the page yet.
    pub fn drawn_through(&self, n: usize) -> Vec<bool> {
        let cmds = &self.page.list.list.cmds;
        let mut first = vec![usize::MAX; cmds.len()];
        for (i, d) in self.table.draws.iter().enumerate() {
            if let Some(f) = first.get_mut(d.cmd as usize) {
                *f = (*f).min(i);
            }
        }
        let at = self.table.draws.get(n).map_or(usize::MAX, |d| d.cmd as usize);
        let mut keep: Vec<bool> = (0..cmds.len())
            .map(|c| if first[c] == usize::MAX { c <= at } else { first[c] <= n })
            .collect();
        for d in self.table.draws.iter().skip(n + 1) {
            if d.source == NONE {
                continue;
            }
            if let Some(r) = bracket(cmds, d.cmd as usize) {
                keep[r].fill(false);
            }
        }
        keep
    }

    /// The frame as it stood once draw `n` was drawn (see [`FrameCapture::drawn_through`]), drawn with the CPU
    /// renderer. Past the last draw, it's the whole frame.
    pub fn replay(&self, n: usize) -> crate::paint::cpu::Image {
        let keep = self.drawn_through(n);
        let list = self.list_keeping(|c| keep[c]);
        crate::paint::cpu::render(&list, &mut self.page.list.glyphs.clone())
    }

    /// [`FrameCapture::replay`], with draw `n`'s quad outlined in magenta, two pixels wide, inside it.
    pub fn replay_marked(&self, n: usize) -> crate::paint::cpu::Image {
        let mut image = self.replay(n);
        if let Some(d) = self.table.draws.get(n) {
            outline(&mut image, d.quad, [255, 0, 255, 255]);
        }
        image
    }
}

/// Draws the edge of `quad` (page pixels, x0 y0 x1 y1) into `image`, two pixels wide, inside it.
pub fn outline(image: &mut crate::paint::cpu::Image, quad: [f32; 4], color: [u8; 4]) {
    let (w, h) = (image.width as i64, image.height as i64);
    let [x0, y0, x1, y1] = quad.map(|v| v as i64);
    let mut put = |x: i64, y: i64| {
        if (0..w).contains(&x) && (0..h).contains(&y) {
            let at = ((y * w + x) * 4) as usize;
            image.pixels[at..at + 4].copy_from_slice(&color);
        }
    };
    for t in 0..2 {
        for x in x0..x1 {
            put(x, y0 + t);
            put(x, y1 - 1 - t);
        }
        for y in y0..y1 {
            put(x0 + t, y);
            put(x1 - 1 - t, y);
        }
    }
}
