//! The pixel inspector: every command whose draws shade a pixel, bottom to top, with what each did to it.

use super::*;

/// One command whose draws shade a pixel, as [`FrameCapture::pixel_stack`] lists it.
#[derive(Clone, Debug, PartialEq)]
pub struct PixelLayer {
    /// Its first draw that shades the pixel ([`DrawTable::draws`]), how many of its draws do, and its command.
    pub draw: usize,
    pub draws: u32,
    pub cmd: u32,
    /// The first such draw's kind, and its pass.
    pub kind: &'static str,
    pub pass: u32,
    /// The page's pixel just before the command drew and just after, straight-alpha RGBA. A draw in a layer
    /// changes the page only when the layer is composited: its own change is then nothing.
    pub before: [u8; 4],
    pub after: [u8; 4],
    /// How much of the pixel it covered, from 0 to 1, for a draw of one known color (a fill, a border, a glyph)
    /// whose change shows on the page; `None` otherwise.
    pub coverage: Option<f32>,
    /// Its draws' estimated cost (see [`Draw::cost`]), all of them, not only at this pixel.
    pub cost: f64,
}

impl PixelLayer {
    /// Whether it changed the pixel at all.
    pub fn changed(&self) -> bool {
        self.before != self.after
    }
}

impl FrameCapture {
    /// Every command whose draws' quads take in pixel (`x`, `y`) of the frame, in the order they're drawn,
    /// with the pixel before and after each (drawn again on the CPU from the capture, only what reaches the
    /// pixel). A layer's or mask's composite shows as the command that opened it.
    pub fn pixel_stack(&self, x: u32, y: u32) -> Vec<PixelLayer> {
        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
        let mut layers: Vec<PixelLayer> = Vec::new();
        let mut last_of = Vec::new();
        for (i, d) in self.table.draws.iter().enumerate() {
            let q = d.quad;
            if d.fragments == 0 || px < q[0] || px >= q[2] || py < q[1] || py >= q[3] {
                continue;
            }
            if let Some(k) = layers.iter().position(|l| l.cmd == d.cmd && d.cmd != NONE) {
                layers[k].draws += 1;
                last_of[k] = i;
                continue;
            }
            layers.push(PixelLayer {
                draw: i,
                draws: 1,
                cmd: d.cmd,
                kind: d.kind_name(),
                pass: d.pass,
                before: [0; 4],
                after: [0; 4],
                coverage: None,
                cost: self.table.draws_of(d.cmd).map(|(_, d)| d.cost()).sum(),
            });
            last_of.push(i);
        }
        if layers.is_empty() || x >= self.size.0 || y >= self.size.1 {
            return layers;
        }
        // Only what can reach the pixel is drawn: the draws whose quads come near it (a filter or a backdrop
        // reads as far as it blurs).
        let reach = self.filter_reach() + 2.0;
        let near = [px - reach, py - reach, px + reach, py + reach];
        let cmds = self.page.list.list.cmds.len();
        let mut touches = vec![None; cmds];
        for d in &self.table.draws {
            if let Some(t) = touches.get_mut(d.cmd as usize) {
                let hit = overlap(d.quad, near).is_some();
                *t = Some(t.unwrap_or(false) | hit);
            }
        }
        let pixel_at = |n: Option<usize>| -> [u8; 4] {
            let keep = match n {
                Some(n) => self.drawn_through(n),
                None => vec![false; cmds],
            };
            let list = self.list_keeping(|c| keep[c] && touches[c] != Some(false));
            crate::paint::cpu::render(&list, &mut self.page.list.glyphs.clone()).pixel(x, y)
        };
        for (l, &last) in layers.iter_mut().zip(&last_of) {
            l.before = pixel_at(l.draw.checked_sub(1));
            l.after = pixel_at(Some(last));
            let d = &self.table.draws[l.draw];
            if matches!(d.kind as u32, FILL | BORDER | GLYPH) && l.changed() {
                l.coverage = coverage(d.color, l.before, l.after);
            }
        }
        layers
    }

    /// How many fragments each pixel of the frame shades, from the draws' quads, as [`RenderCore::overdraw`]
    /// counts them but on a frame where nothing changed: draws in layers the renderer keeps aren't counted, nor are
    /// hidden ones ([`Draw::left_out`]). [`Overdraw::heat_map`] shows it.
    pub fn overdraw(&self) -> Overdraw {
        let (w, h) = self.size;
        let (cols, rows) = (w as usize + 1, h as usize + 1);
        let mut diff = vec![0i32; cols * rows];
        let frame = [0.0, 0.0, w as f32, h as f32];
        for d in self.table.draws.iter().filter(|d| d.drawn()) {
            let Some(q) = overlap(d.quad, frame) else { continue };
            let [x0, y0, x1, y1] = q.map(|v| v.round() as usize);
            diff[y0 * cols + x0] += 1;
            diff[y0 * cols + x1] -= 1;
            diff[y1 * cols + x0] -= 1;
            diff[y1 * cols + x1] += 1;
        }
        for y in 0..rows {
            for x in 1..cols {
                diff[y * cols + x] += diff[y * cols + x - 1];
            }
        }
        for y in 1..rows {
            for x in 0..cols {
                diff[y * cols + x] += diff[(y - 1) * cols + x];
            }
        }
        let mut counts = Vec::with_capacity(w as usize * h as usize);
        for y in 0..h as usize {
            counts.extend(diff[y * cols..y * cols + w as usize].iter().map(|&n| n.max(0) as u32));
        }
        Overdraw { size: (w, h), counts }
    }

    /// How far any filter or backdrop in the list reads around a pixel, in its pixels.
    fn filter_reach(&self) -> f32 {
        self.page
            .list
            .list
            .cmds
            .iter()
            .map(|c| match c {
                Cmd::PushFilter(steps) | Cmd::Backdrop { steps, .. } => crate::paint::scaled_filter_reach(steps, 1.0),
                _ => 0.0,
            })
            .fold(0.0, f32::max)
    }
}

/// How much of a pixel a draw of straight-alpha `color` covered to take it from `before` to `after`, both
/// straight alpha, drawn over: from the alpha when what was under wasn't opaque, else from the channel the
/// color differs most in.
fn coverage(color: u32, before: [u8; 4], after: [u8; 4]) -> Option<f32> {
    let c = color.to_le_bytes().map(|v| f32::from(v) / 255.0);
    let (b, a) = (
        before.map(|v| f32::from(v) / 255.0),
        after.map(|v| f32::from(v) / 255.0),
    );
    if c[3] <= 0.0 {
        return None;
    }
    // Premultiplied, what was there and what is.
    let bp = [b[0] * b[3], b[1] * b[3], b[2] * b[3]];
    let ap = [a[0] * a[3], a[1] * a[3], a[2] * a[3]];
    let ka = if b[3] < 0.98 {
        (a[3] - b[3]) / (1.0 - b[3])
    } else {
        let k = (0..3).max_by(|&i, &j| (c[i] - bp[i]).abs().total_cmp(&(c[j] - bp[j]).abs()))?;
        let d = c[k] - bp[k];
        if d.abs() < 0.02 {
            return None;
        }
        (ap[k] - bp[k]) / d
    };
    Some((ka / c[3]).clamp(0.0, 1.0))
}
