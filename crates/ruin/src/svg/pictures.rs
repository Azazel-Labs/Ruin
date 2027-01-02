//! What SVG has no way to say, as pictures that Ruin draws of it, placed by the page's pixels.

use super::*;
use paint::RRect;

/// How many of a picture's pixels there are to one of the page, across and down.
const SHARP: f32 = 2.;
/// As many pixels as one picture may have. A bigger one is drawn less finely.
const MOST: f32 = 32e6;

/// Pixels, and where on the page they go.
struct Picture {
    image: cpu::Image,
    at: [f32; 2],
    /// The page's pixels to each of its own.
    unit: f32,
}

impl Writer {
    /// The pixels of the page that `drawn` may be seen on, as whole ones.
    fn seen(&self, drawn: [f32; 4]) -> Option<[f32; 4]> {
        let (w, h) = self.page;
        let [x0, y0, x1, y1] = drawn;
        let on = [
            x0.floor().max(0.),
            y0.floor().max(0.),
            x1.ceil().min(w.ceil()),
            y1.ceil().min(h.ceil()),
        ];
        (on[0] < on[2] && on[1] < on[3]).then_some(on)
    }

    /// The pixels of the page that a picture of `cmds`, which are in its coordinates, is drawn on.
    fn needed(&self, cmds: &[Cmd], list: &DisplayList) -> Option<[f32; 4]> {
        let on = reach::of(cmds, list, &vector::IDENTITY).and_then(|r| self.seen(r))?;
        if !cmds.iter().any(|c| matches!(c, Cmd::PushProjection(_))) {
            return Some(on);
        }
        // What's seen in perspective is drawn flat first, and only as much of it as there's room for.
        let flat = |c: &&Cmd| !matches!(c, Cmd::PushProjection(_) | Cmd::PopProjection);
        let flat: Vec<Cmd> = cmds.iter().filter(flat).cloned().collect();
        let flat = reach::of(&flat, list, &vector::IDENTITY).and_then(|r| self.seen(r));
        Some(flat.map_or(on, |f| {
            [on[0].min(f[0]), on[1].min(f[1]), on[2].max(f[2]), on[3].max(f[3])]
        }))
    }

    /// Draws `cmds`, which are in the page's coordinates and end at command `index`, where they may be seen. Light that
    /// an effect adds to what's behind it is more than a picture's pixels can have, and goes in one of its own that's
    /// added.
    pub(super) fn picture(&mut self, mut cmds: Vec<Cmd>, index: usize, from: &mut Source<'_>) -> Result<(), String> {
        // Light can be brighter than a pixel holds, and still be white once it's faded: so it fades as it's drawn.
        let opacity = std::mem::replace(&mut self.alpha, 1.);
        if opacity < 1. {
            cmds.insert(0, Cmd::PushOpacity { opacity });
            cmds.push(Cmd::PopOpacity);
        }
        let made = self.pixels(cmds, index, from);
        self.alpha = opacity;
        made
    }

    fn pixels(&mut self, cmds: Vec<Cmd>, index: usize, from: &mut Source<'_>) -> Result<(), String> {
        let Some(on) = self.needed(&cmds, from.list) else {
            return Ok(());
        };
        if !cmds.iter().any(|c| matches!(c, Cmd::Effect { .. })) {
            let p = draw(cmds, on, SHARP, Color::TRANSPARENT, from)?;
            return self.place(&p);
        }
        let black = Color {
            a: 1.,
            ..Color::TRANSPARENT
        };
        let mut cover = draw(cmds.clone(), on, SHARP, Color::TRANSPARENT, from)?;
        let mut light = draw(cmds, on, SHARP, black, from)?;
        apart(&mut cover.image, &mut light.image);
        self.place(&cover)?;
        if inked(&light.image).is_none() {
            return Ok(());
        }
        if let Some(over) = self.over(index, from.list) {
            // It's added once the layer is done, so what the layer draws over it has to dim it here.
            let over = draw(over, on, SHARP, Color::TRANSPARENT, from)?;
            let over = over.image.pixels.as_chunks::<4>().0;
            for (l, o) in light.image.pixels.as_chunks_mut::<4>().0.iter_mut().zip(over) {
                l[3] = ((u32::from(l[3]) * (255 - u32::from(o[3])) + 127) / 255) as u8;
            }
        }
        if let Some(image) = self.placed(&light)? {
            self.light(image)?;
        }
        Ok(())
    }

    /// Adds `light` to what's behind. In a layer that only fades there's nothing yet to add it to, so it's added to
    /// what's behind the layer, when that's done.
    fn light(&mut self, light: String) -> Result<(), String> {
        let under = self.groups.iter().rposition(|g| g.kind.is_layer());
        if let Some(i) = under
            && let Kind::Fade(_) = self.groups[i].kind
        {
            let mut s = String::new();
            let around = &self.groups[i + 1..];
            for g in around {
                write!(s, "<g {}>", g.attrs).unwrap();
            }
            s.push_str(&light);
            s.push_str(&"</g>".repeat(around.len()));
            self.lights.push((i, s));
            return Ok(());
        }
        self.blend(r#"style="mix-blend-mode:plus-lighter""#);
        self.body.push_str(&light);
        self.end_layer()
    }

    /// Adds the light of what was in the layer that was the one at `index` of the groups, and faded by `opacity`.
    pub(super) fn lights(&mut self, index: usize, opacity: f32) -> Result<(), String> {
        while let Some((_, light)) = self.lights.pop_if(|(layer, _)| *layer == index) {
            self.light(if opacity < 1. {
                format!(r#"<g opacity="{opacity}">{light}</g>"#)
            } else {
                light
            })?;
        }
        Ok(())
    }

    /// What's drawn after command `index` in the layers that are open and only fade, in the page's coordinates.
    fn over(&self, index: usize, list: &DisplayList) -> Option<Vec<Cmd>> {
        let fades = |i: usize| match &list.cmds[i] {
            Cmd::PushLayer { blend, .. } => Some(*blend == BlendMode::Normal),
            Cmd::PushFilter(_) | Cmd::PushMask { .. } | Cmd::MaskContent => Some(false),
            _ => None,
        };
        let layers = self.open.iter().enumerate().rev();
        let layers = layers.filter_map(|(k, &i)| fades(i).map(|f| (k, f)));
        let (layer, _) = layers.take_while(|&(_, fades)| fades).last()?;
        let mut out = Vec::new();
        for (k, &i) in self.open.iter().enumerate() {
            match &list.cmds[i] {
                cmd @ Cmd::PushTransform(_) => out.push(cmd.clone()),
                // A layer's own fade is the light's too.
                Cmd::PushLayer { .. } if k > layer => out.push(Cmd::PushLayer {
                    opacity: 1.,
                    blend: BlendMode::Normal,
                }),
                cmd if k > layer => out.push(cmd.clone()),
                _ => {}
            }
        }
        out.extend_from_slice(&list.cmds[index + 1..end_of(&list.cmds, self.open[layer])]);
        close(&mut out, 0);
        Some(out)
    }

    /// Writes a picture, without what's clear around it.
    fn place(&mut self, p: &Picture) -> Result<(), String> {
        if let Some(image) = self.placed(p)? {
            self.body.push_str(&image);
        }
        Ok(())
    }

    fn placed(&self, p: &Picture) -> Result<Option<String>, String> {
        let (Some(back), Some([x0, y0, x1, y1])) = (vector::invert(&self.at()), inked(&p.image)) else {
            return Ok(None);
        };
        let (w, h) = (x1 - x0, y1 - y0);
        let mut rgba = Vec::with_capacity((w * h * 4) as usize);
        for y in y0..y1 {
            let i = ((y * p.image.width + x0) * 4) as usize;
            rgba.extend_from_slice(&p.image.pixels[i..i + w as usize * 4]);
        }
        let png = images::embedded(w, h, &rgba)?;
        let [x, y] = [p.at[0] + x0 as f32 * p.unit, p.at[1] + y0 as f32 * p.unit];
        let (w, h) = (w as f32 * p.unit, h as f32 * p.unit);
        Ok(Some(format!(
            r#"<image x="{x}" y="{y}" width="{w}" height="{h}"{} opacity="{}" preserveAspectRatio="none" href="{png}"/>
"#,
            matrix(&back),
            self.alpha
        )))
    }

    /// Opens a clip to `shape`, which is in the page's coordinates.
    fn clip_page(&mut self, s: RRect) {
        let back = vector::invert(&self.at()).unwrap_or(vector::IDENTITY);
        self.clip(&format!("{}{}/>", shape(s), matrix(&back)));
    }

    /// A custom effect.
    pub(super) fn effect(&mut self, cmd: &Cmd, index: usize, from: &mut Source<'_>) -> Result<(), String> {
        let cmds = vec![Cmd::PushTransform(self.at()), cmd.clone(), Cmd::PopTransform];
        self.picture(cmds, index, from)
    }

    /// A canvas, which its host draws at the page's own size.
    pub(super) fn canvas(&mut self, cmd: &Cmd, from: &mut Source<'_>) -> Result<(), String> {
        let Cmd::Host { node, shape } = cmd else { return Ok(()) };
        let shape = cpu::host_shape(&cpu::Xf::new(self.at()), shape);
        let r = shape.rect;
        let Some(on) = self.seen([r.x, r.y, r.right(), r.bottom()]) else {
            return Ok(());
        };
        let slot = cpu::HostSlot {
            node: *node,
            shape,
            region: region(on),
        };
        // As in Ruin's own drawing, one that nothing draws shows what's under it.
        let Some(image) = hosted(from.host, &slot)? else {
            return Ok(());
        };
        let p = Picture {
            image,
            at: [on[0], on[1]],
            unit: 1.,
        };
        if shape.is_rect() {
            return self.place(&p);
        }
        self.clip_page(shape);
        self.place(&p)?;
        self.end()
    }

    /// What's behind a box, through its `backdrop-filter`: what was drawn so far in the layer it's in, drawn again.
    pub(super) fn backdrop(
        &mut self,
        rect: &Rect,
        steps: &[FilterStep],
        index: usize,
        from: &mut Source<'_>,
    ) -> Result<(), String> {
        let at = self.at();
        let Some(on) = self.seen(vector::bounds(&at, [rect.x, rect.y, rect.right(), rect.bottom()])) else {
            return Ok(());
        };
        let scale = paint::filter_scale(vector::max_scale(&at));
        let reach = paint::scaled_filter_reach(steps, scale);
        let steps: Vec<_> = steps.iter().map(|s| s.scaled(scale)).collect();
        // A blurred picture shows nothing finer than its blur, so it needs few pixels.
        let sigma = steps.iter().fold(0f32, |most, s| match s {
            FilterStep::Blur(sigma) => most.max(*sigma),
            _ => most,
        });
        let sharp = [0.25, 0.5, 1.].into_iter().find(|s| sigma * s >= 4.).unwrap_or(SHARP);
        let read = [on[0] - reach, on[1] - reach, on[2] + reach, on[3] + reach];
        let Some(read) = self.seen(read) else { return Ok(()) };
        let (w, h) = self.page;
        let mut cmds = vec![
            Cmd::PushFilter(steps.into()),
            Cmd::PushClip(RRect::new(Rect::new(0., 0., w, h), [0.; 4])),
        ];
        self.behind(&mut cmds, index, from.list);
        cmds.extend([Cmd::PopClip, Cmd::PopFilter]);
        let p = draw(cmds, read, sharp, Color::TRANSPARENT, from)?;
        self.clip_page(RRect::new(
            Rect::new(on[0], on[1], on[2] - on[0], on[3] - on[1]),
            [0.; 4],
        ));
        self.place(&p)?;
        self.end()
    }

    /// Adds what was drawn before command `index` in the innermost layer that's open, in the page's coordinates.
    fn behind(&self, out: &mut Vec<Cmd>, index: usize, list: &DisplayList) {
        let layer = self.open.iter().rposition(|&i| {
            matches!(
                list.cmds[i],
                Cmd::PushLayer { .. } | Cmd::PushFilter(_) | Cmd::PushMask { .. } | Cmd::MaskContent
            )
        });
        let Some(layer) = layer else {
            if list.canvas.a > 0. {
                let (w, h) = self.page;
                out.push(Cmd::Fill {
                    shape: RRect::new(Rect::new(0., 0., w, h), [0.; 4]),
                    paint: paint::Paint::Solid(list.canvas),
                    joins: Default::default(),
                });
            }
            out.extend_from_slice(&list.cmds[..index]);
            return close(out, 2);
        };
        // What's around the layer places, cuts and fades what's in it, but a filter draws what's in it whole.
        let whole = self.open[..=layer]
            .iter()
            .rposition(|&i| matches!(list.cmds[i], Cmd::PushFilter(_)))
            .map_or(0, |i| i + 1);
        for (i, &open) in self.open[..layer].iter().enumerate() {
            match &list.cmds[open] {
                cmd @ Cmd::PushTransform(_) => out.push(cmd.clone()),
                cmd @ (Cmd::PushClip(_) | Cmd::PushClipPath(_) | Cmd::PushOpacity { .. }) if i >= whole => {
                    out.push(cmd.clone());
                }
                _ => {}
            }
        }
        out.extend_from_slice(&list.cmds[self.open[layer] + 1..index]);
        close(out, 2);
    }
}

/// Takes the light that drawing over black shows, `light`, from what drawing over nothing does, `cover`: what each
/// pixel has past its alpha.
fn apart(cover: &mut cpu::Image, light: &mut cpu::Image) {
    let pixels = cover.pixels.as_chunks_mut::<4>().0;
    for (c, l) in pixels.iter_mut().zip(light.pixels.as_chunks_mut::<4>().0) {
        // Over black it's as bright as its color, premultiplied.
        let a = u32::from(c[3]);
        let more = [l[0], l[1], l[2]].map(|v| u32::from(v).saturating_sub(a));
        // A shade or two is rounding.
        let most = more.into_iter().max().unwrap_or(0);
        if most <= 2 {
            *l = [0; 4];
            continue;
        }
        for k in 0..3 {
            let held = u32::from(l[k]) - more[k];
            c[k] = ((held * 255 + a / 2) / a.max(1)).min(255) as u8;
            l[k] = ((more[k] * 255 + most / 2) / most) as u8;
        }
        l[3] = most as u8;
    }
}

/// Closes what `cmds` leave open, past the first few that `skip` counts.
fn close(cmds: &mut Vec<Cmd>, skip: usize) {
    let mut open = Vec::new();
    for cmd in &cmds[skip..] {
        if opens(cmd) {
            open.push(match cmd {
                Cmd::PushTransform(_) => Cmd::PopTransform,
                Cmd::PushLayer { .. } => Cmd::PopLayer,
                Cmd::PushOpacity { .. } => Cmd::PopOpacity,
                Cmd::PushFilter(_) => Cmd::PopFilter,
                Cmd::PushMask { .. } => Cmd::PopMask,
                Cmd::PushProjection(_) => Cmd::PopProjection,
                _ => Cmd::PopClip,
            });
        } else if closes(cmd) {
            open.pop();
        }
    }
    cmds.extend(open.into_iter().rev());
}

fn region([x0, y0, x1, y1]: [f32; 4]) -> (u32, u32, u32, u32) {
    (x0 as u32, y0 as u32, (x1 - x0) as u32, (y1 - y0) as u32)
}

/// The host's drawing of a canvas, which has to be as big as it was asked for.
fn hosted(
    host: &mut dyn FnMut(&cpu::HostSlot) -> Option<cpu::Image>,
    slot: &cpu::HostSlot,
) -> Result<Option<cpu::Image>, String> {
    let (_, _, w, h) = slot.region;
    let made = host(slot);
    match &made {
        Some(i) if (i.width, i.height) != (w, h) => Err(format!(
            "canvas needs a drawing of {w} by {h} pixels, and its host's is {} by {}",
            i.width, i.height
        )),
        _ => Ok(made),
    }
}

/// Draws `cmds`, in the page's coordinates, over `canvas`, on the page's whole pixels `on`, with `sharp` of the picture's
/// to one of them or fewer.
fn draw(cmds: Vec<Cmd>, on: [f32; 4], sharp: f32, canvas: Color, from: &mut Source<'_>) -> Result<Picture, String> {
    let [x0, y0, x1, y1] = on;
    let (w, h) = (x1 - x0, y1 - y0);
    let mut sharp = sharp;
    while w * sharp * h * sharp > MOST {
        sharp /= 2.;
    }
    let list = DisplayList {
        size: (w, h),
        canvas,
        text_fields: from.list.text_fields,
        cmds: std::iter::once(Cmd::PushTransform([1., 0., 0., 1., -x0, -y0]))
            .chain(cmds)
            .chain([Cmd::PopTransform])
            .collect(),
        glyphs: from.list.glyphs.clone(),
        time: from.list.time,
        ..DisplayList::default()
    };
    let mut wrong = None;
    let host = &mut *from.host;
    let image = cpu::render_with(&list.scaled(sharp), from.fonts, &mut |slot| {
        canvas_in(host, slot, [x0, y0], sharp).unwrap_or_else(|e| {
            wrong = Some(e);
            None
        })
    });
    if let Some(e) = wrong {
        return Err(e);
    }
    Ok(Picture {
        image,
        at: [x0, y0],
        unit: 1. / sharp,
    })
}

/// A canvas in a picture, from its host's drawing at the page's own size.
fn canvas_in(
    host: &mut dyn FnMut(&cpu::HostSlot) -> Option<cpu::Image>,
    slot: &cpu::HostSlot,
    [left, top]: [f32; 2],
    sharp: f32,
) -> Result<Option<cpu::Image>, String> {
    let (x, y, w, h) = slot.region;
    let on_page = |v: u32, from: f32| v as f32 / sharp + from;
    let on = [
        on_page(x, left).floor(),
        on_page(y, top).floor(),
        on_page(x + w, left).ceil(),
        on_page(y + h, top).ceil(),
    ];
    let r = slot.shape.rect;
    let unit = 1. / sharp;
    let asked = cpu::HostSlot {
        node: slot.node,
        shape: RRect {
            rect: Rect::new(r.x * unit + left, r.y * unit + top, r.w * unit, r.h * unit),
            radii: slot.shape.radii.map(|v| crate::style::corner::scale(v, unit)),
        },
        region: region(on),
    };
    let Some(made) = hosted(host, &asked)? else {
        return Ok(None);
    };
    let mut pixels = Vec::with_capacity((w * h * 4) as usize);
    for py in y..y + h {
        let sy = ((py as f32 + 0.5) * unit + top - on[1]) as u32;
        for px in x..x + w {
            let sx = ((px as f32 + 0.5) * unit + left - on[0]) as u32;
            let i = ((sy.min(made.height - 1) * made.width + sx.min(made.width - 1)) * 4) as usize;
            pixels.extend_from_slice(&made.pixels[i..i + 4]);
        }
    }
    Ok(Some(cpu::Image {
        width: w,
        height: h,
        pixels,
    }))
}

/// The part of a picture that isn't clear, as x and y of its corners.
fn inked(image: &cpu::Image) -> Option<[u32; 4]> {
    let mut on: Option<[u32; 4]> = None;
    if image.width == 0 {
        return None;
    }
    for (y, row) in image.pixels.chunks_exact(image.width as usize * 4).enumerate() {
        let mut inked = row.as_chunks::<4>().0.iter().map(|p| p[3] > 0);
        let Some(first) = inked.clone().position(|i| i) else {
            continue;
        };
        let last = inked.rposition(|i| i).unwrap_or(first);
        let (x0, x1, y) = (first as u32, last as u32 + 1, y as u32);
        on = Some(on.map_or([x0, y, x1, y + 1], |o| [o[0].min(x0), o[1], o[2].max(x1), y + 1]));
    }
    on
}
