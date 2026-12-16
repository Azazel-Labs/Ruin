//! A frame's draws as the render core orders them, by value: what each instance is, where it shades, what it
//! costs and which clips it's tested against. Taken from a core prepared from a capture's list.

use super::*;

/// No command, clip owner or pass: in [`Draw::cmd`], [`ClipInfo::cmd`] and [`Draw::source`].
pub const NONE: u32 = u32::MAX;

/// One instance a frame draws, in the order a backend draws it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Draw {
    /// The core's instance, and the draw call it's in (counted over the frame, in order).
    pub instance: u32,
    pub call: u32,
    /// The pass it draws in ([`DrawTable::passes`]), and the display-list command it's drawn for, or [`NONE`].
    pub pass: u32,
    pub cmd: u32,
    /// Its kind, an index into [`KIND_NAMES`].
    pub kind: u8,
    /// Its quad in page pixels before its clips trim it, and as the vertex stage places it (inside its clips'
    /// bounds and its pass): all zero when it's empty.
    pub raw: [f32; 4],
    pub quad: [f32; 4],
    /// The fragments it shades: its quad's pixels.
    pub fragments: u64,
    /// The clip record it's drawn in ([`DrawTable::clips`]), how many clip records each fragment tests, and how
    /// many of those trim its quad (the rest pass every fragment it shades: tested for nothing).
    pub clip: u32,
    pub clip_depth: u32,
    pub trimming: u32,
    /// Per fragment: gradient stops it may read, and blur taps it reads.
    pub stops: u32,
    pub taps: u32,
    /// Its color, RGBA8 packed red first (a glyph's, a fill's; a gradient's or an image's tint), and the alpha
    /// its fades multiply it by.
    pub color: u32,
    pub alpha: f32,
    /// Whether it's a solid rectangle that covers its quad whole and opaquely: what's under it doesn't show.
    pub opaque: bool,
    /// For a layer's or mask's composite, the pass it draws from; else [`NONE`].
    pub source: u32,
}

impl Draw {
    /// Its kind's name.
    pub fn kind_name(&self) -> &'static str {
        KIND_NAMES.get(self.kind as usize).copied().unwrap_or("?")
    }
}

/// What a clip record is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ClipKind {
    /// A rectangle, and one with rounded corners (`overflow`, a canvas's corners).
    #[default]
    Rect,
    Rounded,
    /// A clip path drawn as a mask in the atlas, and one the shader covers exactly.
    Mask,
    Exact,
    /// An opacity's fade, which multiplies alpha rather than clipping.
    Fade,
    /// A pass's own bounds (a filter's, a projection's).
    Bounds,
}

impl ClipKind {
    pub fn name(self) -> &'static str {
        match self {
            ClipKind::Rect => "rect",
            ClipKind::Rounded => "rounded",
            ClipKind::Mask => "mask",
            ClipKind::Exact => "exact",
            ClipKind::Fade => "fade",
            ClipKind::Bounds => "bounds",
        }
    }

    fn from_index(i: u8) -> Option<ClipKind> {
        [
            ClipKind::Rect,
            ClipKind::Rounded,
            ClipKind::Mask,
            ClipKind::Exact,
            ClipKind::Fade,
            ClipKind::Bounds,
        ]
        .get(i as usize)
        .copied()
    }

    fn index(self) -> u8 {
        self as u8
    }
}

/// A clip record, by value.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClipInfo {
    pub kind: ClipKind,
    /// x, y, width, height in its transform's coordinates (a fade's opacity in `rect[0]`), and the page pixels
    /// it may pass (x0, y0, x1, y1).
    pub rect: [f32; 4],
    pub radii: [f32; 4],
    pub bounds: [f32; 4],
    /// The record it's inside, and the transform its rect is in.
    pub parent: u32,
    pub xform: u32,
    /// How far that transform moves its rect, and whether it also turns or scales it (then its rect isn't in
    /// page pixels and it's taken to trim whatever it clips).
    pub moved: [f32; 2],
    pub turns: bool,
    /// The command that pushed it, or [`NONE`].
    pub cmd: u32,
}

/// A pass, by value.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PassInfo {
    pub index: u32,
    /// Its texture (0 the frame's), and whether it's drawn late, at a backdrop.
    pub target: u32,
    pub late: bool,
    /// The page pixels it may draw.
    pub rect: [f32; 4],
    /// Draw calls, instances, fragments; and the effects, host canvases and backdrops in it.
    pub calls: u32,
    pub instances: u32,
    pub fragments: u64,
    pub effects: u32,
    pub hosts: u32,
    pub backdrops: u32,
}

/// A frame's draws, passes and clips, by value (see [`DrawTable::of`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrawTable {
    /// Every instance drawn, in the order a backend draws them: deeper layers first, the frame last.
    pub draws: Vec<Draw>,
    pub passes: Vec<PassInfo>,
    pub clips: Vec<ClipInfo>,
    pub stats: FrameStats,
}

impl DrawTable {
    /// The draws of `core`, prepared from `list`.
    pub fn of(core: &RenderCore, list: &DisplayList) -> DrawTable {
        let mut t = DrawTable {
            stats: core.frame_stats(),
            ..DrawTable::default()
        };
        if !core.prepared {
            return t;
        }
        let mut owner = vec![NONE; core.cpu_hot.len()];
        let mut clip_owner = vec![NONE; core.cpu_clips.len()];
        for (i, r) in core.records.iter().enumerate() {
            if r.first != NO_COMPOSITE && r.count > 0 {
                let end = (r.first + r.count).min(owner.len() as u32);
                for o in &mut owner[r.first.min(end) as usize..end as usize] {
                    *o = i as u32;
                }
            }
            match list.cmds.get(i) {
                Some(Cmd::PushClip(_) | Cmd::PushClipPath(_)) => {
                    if let Some(next) = core.records.get(i + 1)
                        && next.clip != r.clip
                        && let Some(o) = clip_owner.get_mut(next.clip as usize)
                    {
                        *o = i as u32;
                    }
                }
                Some(Cmd::PushOpacity { .. }) => {
                    if let Some(o) = clip_owner.get_mut(r.first as usize) {
                        *o = i as u32;
                    }
                }
                _ => {}
            }
        }
        t.clips = core
            .cpu_clips
            .iter()
            .zip(&clip_owner)
            .enumerate()
            .map(|(i, (c, &cmd))| {
                let kind = if c.flags & FADES != 0 {
                    ClipKind::Fade
                } else if c.radii[3] == MASK_CLIP {
                    ClipKind::Mask
                } else if c.radii[3] == EXACT_CLIP {
                    ClipKind::Exact
                } else if cmd == NONE && i > 0 {
                    ClipKind::Bounds
                } else if c.radii.iter().any(|&r| r > 0.0) {
                    ClipKind::Rounded
                } else {
                    ClipKind::Rect
                };
                let x = (c.xform != 0).then(|| core.xform_record(c.xform));
                ClipInfo {
                    kind,
                    rect: c.rect,
                    radii: c.radii,
                    bounds: c.bounds,
                    parent: c.parent,
                    xform: c.xform,
                    moved: x.map_or([0.0; 2], |x| [x.t[0], x.t[1]]),
                    turns: x.is_some_and(|x| x.t[3] != 0.0),
                    cmd,
                }
            })
            .collect();
        let mut call = 0u32;
        core.each_pass(|i, late| {
            let pass = &core.passes[i];
            let rect = core.pass_rect(i);
            let mut p = PassInfo {
                index: i as u32,
                target: pass.target as u32,
                late,
                rect,
                ..PassInfo::default()
            };
            for item in &pass.items {
                let (range, source) = match item {
                    PassItem::Instances(r) => (r.clone(), NONE),
                    PassItem::Image(_, k) => (*k..*k + 1, NONE),
                    PassItem::Layer(s, k) | PassItem::Masked(s, _, k) => (*k..*k + 1, *s as u32),
                    PassItem::Effect(e) => {
                        if core.effect_place(i, *e).is_some() {
                            p.effects += 1;
                            p.calls += 1;
                            call += 1;
                        }
                        continue;
                    }
                    PassItem::Host(_) => {
                        p.hosts += 1;
                        continue;
                    }
                    PassItem::Backdrop(_) => {
                        p.backdrops += 1;
                        continue;
                    }
                };
                for k in range {
                    let Some(draw) = t.draw(core, k as usize, i, rect, &owner) else {
                        continue;
                    };
                    p.instances += 1;
                    p.fragments += draw.fragments;
                    t.draws.push(Draw { call, source, ..draw });
                }
                p.calls += 1;
                call += 1;
            }
            t.passes.push(p);
        });
        t
    }

    /// Instance `k`, drawn in pass `pass` (whose rectangle is `rect`).
    fn draw(&self, core: &RenderCore, k: usize, pass: usize, rect: [f32; 4], owner: &[u32]) -> Option<Draw> {
        let hot = core.cpu_hot.get(k)?;
        let kind = match hot.kind & KIND {
            BARE_GLYPH => GLYPH,
            k => k,
        };
        let raw = core.raw_quad(k).unwrap_or_default();
        let quad = core.quad(k).and_then(|q| overlap(q, rect)).unwrap_or_default();
        let fragments = area(quad);
        let cold = core.cold_of(hot);
        let (stops, taps) = match kind {
            LINEAR | RADIAL | CONIC => (cold.flags, 0),
            BLUR => {
                let reach = ((3.0 * cold.param).ceil().max(0.0) as u64).min(MAX_BLUR_REACH);
                (0, (2 * reach + 1) as u32)
            }
            _ => (0, 0),
        };
        let trimming = self.trimming(hot.clip, raw);
        let alpha = core.fade_now(hot.clip);
        let color = core.cpu_colors.get(k).copied().unwrap_or(0);
        let moves_only = hot.transform == 0 || core.xform_record(hot.transform).t[3] == 0.0;
        let opaque = kind == FILL
            && hot.kind & !KIND == 0
            && color >> 24 == 255
            && alpha >= 1.0
            && cold.radii.iter().all(|&r| r == 0.0)
            && moves_only
            && trimming == 0
            && fragments > 0;
        Some(Draw {
            instance: k as u32,
            call: 0,
            pass: pass as u32,
            cmd: owner.get(k).copied().unwrap_or(NONE),
            kind: kind as u8,
            raw,
            quad,
            fragments,
            clip: hot.clip,
            clip_depth: core.clip_depth(hot.clip),
            trimming,
            stops,
            taps,
            color,
            alpha,
            opaque,
            source: NONE,
        })
    }

    /// How many clip records around `clip` trim quad `raw` (in page pixels): a clip whose shape holds it
    /// whole is tested for nothing. A clip through a transform that turns, or a mask, is taken to trim.
    fn trimming(&self, clip: u32, raw: [f32; 4]) -> u32 {
        self.clip_chain(clip)
            .filter(|&(_, c)| c.kind != ClipKind::Fade && !c.holds(raw))
            .count() as u32
    }

    /// Clip record `clip` and those it's inside, innermost first, with their indices.
    pub fn clip_chain(&self, clip: u32) -> impl Iterator<Item = (u32, &ClipInfo)> {
        let mut i = clip;
        std::iter::from_fn(move || {
            if i == 0 {
                return None;
            }
            let c = self.clips.get(i as usize)?;
            let at = i;
            i = c.parent;
            Some((at, c))
        })
    }

    /// The clip records draw `d` is tested against that pass every fragment it shades.
    pub fn idle_clips(&self, d: &Draw) -> impl Iterator<Item = (u32, &ClipInfo)> {
        self.clip_chain(d.clip)
            .filter(move |&(_, c)| c.kind != ClipKind::Fade && c.holds(d.raw))
    }

    /// The draws drawn for command `cmd`.
    pub fn draws_of(&self, cmd: u32) -> impl Iterator<Item = (usize, &Draw)> {
        self.draws.iter().enumerate().filter(move |(_, d)| d.cmd == cmd)
    }

    pub(crate) fn write(&self, w: &mut Writer) {
        w.len(self.draws.len());
        for d in &self.draws {
            for v in [d.instance, d.call, d.pass, d.cmd] {
                w.u32(v);
            }
            w.u8(d.kind);
            w.f32s(&d.raw);
            w.f32s(&d.quad);
            w.u64(d.fragments);
            for v in [d.clip, d.clip_depth, d.trimming, d.stops, d.taps, d.color] {
                w.u32(v);
            }
            w.f32(d.alpha);
            w.bool(d.opaque);
            w.u32(d.source);
        }
        w.len(self.passes.len());
        for p in &self.passes {
            w.u32(p.index);
            w.u32(p.target);
            w.bool(p.late);
            w.f32s(&p.rect);
            w.u32(p.calls);
            w.u32(p.instances);
            w.u64(p.fragments);
            w.u32(p.effects);
            w.u32(p.hosts);
            w.u32(p.backdrops);
        }
        w.len(self.clips.len());
        for c in &self.clips {
            w.u8(c.kind.index());
            w.f32s(&c.rect);
            w.f32s(&c.radii);
            w.f32s(&c.bounds);
            w.u32(c.parent);
            w.u32(c.xform);
            w.f32(c.moved[0]);
            w.f32(c.moved[1]);
            w.bool(c.turns);
            w.u32(c.cmd);
        }
        let s = &self.stats;
        for v in [s.render_passes, s.draws, s.pipeline_switches] {
            w.u32(v);
        }
        for v in [
            s.instances,
            s.empty,
            s.fragments,
            s.pixels,
            s.layer_pixels,
            s.clip_tests,
            s.stop_reads,
            s.blur_taps,
        ] {
            w.u64(v);
        }
        for k in &s.kinds {
            w.u64(k.instances);
            w.u64(k.fragments);
        }
        w.len(s.passes.len());
        for p in &s.passes {
            w.u64(p.pass as u64);
            w.u64(p.target as u64);
            w.u64(p.pixels);
            w.u32(p.draws);
            w.u64(p.instances);
            w.u64(p.fragments);
        }
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<DrawTable, CaptureError> {
        let n = r.len(90)?;
        let mut draws = Vec::with_capacity(n);
        for _ in 0..n {
            let [instance, call, pass, cmd] = [r.u32()?, r.u32()?, r.u32()?, r.u32()?];
            let kind = r.u8()?;
            let raw = r.f32s()?;
            let quad = r.f32s()?;
            let fragments = r.u64()?;
            let [clip, clip_depth, trimming, stops, taps, color] =
                [r.u32()?, r.u32()?, r.u32()?, r.u32()?, r.u32()?, r.u32()?];
            draws.push(Draw {
                instance,
                call,
                pass,
                cmd,
                kind,
                raw,
                quad,
                fragments,
                clip,
                clip_depth,
                trimming,
                stops,
                taps,
                color,
                alpha: r.f32()?,
                opaque: r.bool()?,
                source: r.u32()?,
            });
        }
        let n = r.len(53)?;
        let mut passes = Vec::with_capacity(n);
        for _ in 0..n {
            passes.push(PassInfo {
                index: r.u32()?,
                target: r.u32()?,
                late: r.bool()?,
                rect: r.f32s()?,
                calls: r.u32()?,
                instances: r.u32()?,
                fragments: r.u64()?,
                effects: r.u32()?,
                hosts: r.u32()?,
                backdrops: r.u32()?,
            });
        }
        let n = r.len(70)?;
        let mut clips = Vec::with_capacity(n);
        for _ in 0..n {
            let kind = r.u8()?;
            let kind = ClipKind::from_index(kind).ok_or_else(|| r.error(format!("{kind} isn't a clip kind")))?;
            clips.push(ClipInfo {
                kind,
                rect: r.f32s()?,
                radii: r.f32s()?,
                bounds: r.f32s()?,
                parent: r.u32()?,
                xform: r.u32()?,
                moved: [r.f32()?, r.f32()?],
                turns: r.bool()?,
                cmd: r.u32()?,
            });
        }
        let mut s = FrameStats {
            render_passes: r.u32()?,
            draws: r.u32()?,
            pipeline_switches: r.u32()?,
            ..FrameStats::default()
        };
        for v in [
            &mut s.instances,
            &mut s.empty,
            &mut s.fragments,
            &mut s.pixels,
            &mut s.layer_pixels,
            &mut s.clip_tests,
            &mut s.stop_reads,
            &mut s.blur_taps,
        ] {
            *v = r.u64()?;
        }
        for k in &mut s.kinds {
            k.instances = r.u64()?;
            k.fragments = r.u64()?;
        }
        let n = r.len(44)?;
        for _ in 0..n {
            s.passes.push(PassStats {
                pass: r.u64()? as usize,
                target: r.u64()? as usize,
                pixels: r.u64()?,
                draws: r.u32()?,
                instances: r.u64()?,
                fragments: r.u64()?,
            });
        }
        Ok(DrawTable {
            draws,
            passes,
            clips,
            stats: s,
        })
    }
}

impl ClipInfo {
    /// Whether it passes every pixel of quad `raw` (in page pixels): `raw` lies inside its rectangle and clear
    /// of its rounded corners. A clip that turns, a mask and a fade are taken not to.
    pub fn holds(&self, raw: [f32; 4]) -> bool {
        let rect = match self.kind {
            ClipKind::Rect | ClipKind::Rounded if !self.turns => {
                let [dx, dy] = self.moved;
                let r = self.rect;
                [r[0] + dx, r[1] + dy, r[0] + r[2] + dx, r[1] + r[3] + dy]
            }
            ClipKind::Bounds => self.bounds,
            _ => return false,
        };
        let inside = raw[0] >= rect[0] && raw[1] >= rect[1] && raw[2] <= rect[2] && raw[3] <= rect[3];
        if !inside || self.kind != ClipKind::Rounded {
            return inside;
        }
        // Clear of each corner's square: top left, top right, bottom right, bottom left.
        let [tl, tr, br, bl] = self.radii;
        let clear = |r: f32, left: bool, top: bool| {
            r <= 0.0
                || if left {
                    raw[0] >= rect[0] + r
                } else {
                    raw[2] <= rect[2] - r
                }
                || if top {
                    raw[1] >= rect[1] + r
                } else {
                    raw[3] <= rect[3] - r
                }
        };
        clear(tl, true, true) && clear(tr, false, true) && clear(br, false, false) && clear(bl, true, false)
    }
}
