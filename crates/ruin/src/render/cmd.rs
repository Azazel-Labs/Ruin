//! Building one command: shapes, glyph runs, images, host slots and effects.

use super::*;

impl Build {
    /// Draws a shadow whose color, place or blur a transition moves.
    fn animated_shadow(&mut self, shadow: &crate::paint::AnimatedShadow) {
        let shape = shadow.base;
        let hole = if shadow.inset { shape } else { shadow.clip_out };
        let color = self.lights.pack(shadow.value.value.color);
        self.push(
            Instance {
                kind: if shadow.inset { INSET } else { SHADOW },
                rect: rect4(&shape),
                radii: shape.radii,
                aux0: rect4(&hole),
                aux1: hole.radii.map(f32::to_bits),
                color,
                ..Instance::default()
            },
            shadow.bounds,
        );
    }

    /// Draws `cmd`, of a list whose glyphs are `all_glyphs`.
    pub(crate) fn cmd(&mut self, cmd: &Cmd, all_glyphs: &[GlyphPos], atlas: &mut Atlas, engine: &mut dyn GlyphSource) {
        match cmd {
            Cmd::AnimatedShadow(shadow) => self.animated_shadow(shadow),
            Cmd::Fill { shape, paint, joins } => {
                let r = shape.rect;
                let mut inst = Instance {
                    rect: rect4(shape),
                    radii: shape.radii,
                    ..Instance::default()
                };
                match paint {
                    Paint::Solid(c) => {
                        inst.kind = FILL;
                        inst.color = self.lights.pack(*c);
                    }
                    Paint::Linear {
                        start,
                        end,
                        stops,
                        repeat,
                        tile,
                    } => {
                        inst.kind = LINEAR;
                        inst.aux0 = [start[0], start[1], end[0], end[1]];
                        gradient_tile(&mut inst, *repeat, tile.as_deref());
                        self.gradient(&mut inst, stops);
                    }
                    Paint::Radial {
                        center,
                        radius,
                        stops,
                        repeat,
                        tile,
                    } => {
                        inst.kind = RADIAL;
                        inst.aux0 = [center[0], center[1], radius[0], radius[1]];
                        gradient_tile(&mut inst, *repeat, tile.as_deref());
                        self.gradient(&mut inst, stops);
                    }
                    Paint::Conic {
                        center,
                        from,
                        aspect,
                        stops,
                        repeat,
                        tile,
                    } => {
                        inst.kind = CONIC;
                        inst.aux0 = [center[0], center[1], *from, *aspect];
                        gradient_tile(&mut inst, *repeat, tile.as_deref());
                        self.gradient(&mut inst, stops);
                    }
                }
                inst.aux1[0] |= (0..4).filter(|&k| joins[k]).fold(0, |f, k| f | FILL_JOIN_TOP << k);
                self.push(inst, [r.x, r.y, r.right(), r.bottom()]);
            }
            Cmd::Border {
                outer,
                widths,
                colors,
                dash,
                light,
            } => {
                let r = outer.rect;
                let mut flags = dash_flags(dash);
                let (mut color, mut aux1) = (0, self.lights.border(colors, light.as_deref()));
                if aux1.iter().all(|&c| c == aux1[0]) {
                    (color, aux1) = (aux1[0], [0; 4]);
                    flags |= ONE_COLOR;
                }
                self.push(
                    Instance {
                        kind: BORDER,
                        rect: rect4(outer),
                        radii: outer.radii,
                        aux0: *widths,
                        aux1,
                        color,
                        flags,
                        ..Instance::default()
                    },
                    [r.x, r.y, r.right(), r.bottom()],
                );
            }
            Cmd::SeamUnderlay(seam) => {
                let shape = seam.shape();
                let r = shape.rect;
                let color = self.lights.pack(seam.color);
                self.push(
                    Instance {
                        kind: SHADOW,
                        rect: rect4(&shape),
                        radii: shape.radii,
                        aux0: rect4(&seam.hole),
                        aux1: seam.hole.radii.map(f32::to_bits),
                        color,
                        flags: SEAM_UNDERLAY,
                        ..Instance::default()
                    },
                    [r.x - 1.0, r.y - 1.0, r.right() + 1.0, r.bottom() + 1.0],
                );
            }
            Cmd::Shadow {
                shape,
                color,
                sigma,
                clip_out,
            } => {
                let r = shape.rect;
                let pad = 3.0 * sigma + 1.0;
                let color = self.lights.pack(*color);
                self.push(
                    Instance {
                        kind: SHADOW,
                        rect: rect4(shape),
                        radii: shape.radii,
                        aux0: rect4(clip_out),
                        aux1: clip_out.radii.map(f32::to_bits),
                        color,
                        param: *sigma,
                        ..Instance::default()
                    },
                    [r.x - pad, r.y - pad, r.right() + pad, r.bottom() + pad],
                );
            }
            Cmd::InsetShadow {
                shape,
                hole,
                color,
                sigma,
            } => {
                let r = shape.rect;
                let color = self.lights.pack(*color);
                self.push(
                    Instance {
                        kind: INSET,
                        rect: rect4(shape),
                        radii: shape.radii,
                        aux0: rect4(hole),
                        aux1: hole.radii.map(f32::to_bits),
                        color,
                        param: *sigma,
                        ..Instance::default()
                    },
                    [r.x, r.y, r.right(), r.bottom()],
                );
            }
            Cmd::Glyphs {
                font,
                size,
                color,
                skew,
                blur,
                stroke,
                mask,
                origin,
                glyphs: run,
            } => {
                let glyphs = &all_glyphs[run.range()];
                let color = self.lights.pack(*color);
                // As [`Xf::draws_from_fields`] has it.
                let from_fields = match self.shows_text() {
                    None => *blur == 0.0,
                    Some(shown) => atlas.text_fields.draw(*size, shown, *blur),
                };
                if !mask && *blur == 0.0 && self.xform != 0 && self.patch.is_none() {
                    self.keep_text(&atlas.text_fields, *size, from_fields);
                }
                if !mask && *blur == 0.0 && atlas.emojis.font(engine, *font) {
                    self.emoji_run(
                        atlas,
                        engine,
                        (*font, *size, *skew, *stroke),
                        *origin,
                        glyphs,
                        Rgba8(color),
                    );
                    return;
                }
                if !mask && from_fields {
                    self.field_run(
                        atlas,
                        engine,
                        (*font, *size, *skew, *stroke / *size),
                        *origin,
                        glyphs,
                        color,
                    );
                    return;
                }
                let start = self.hot.len();
                if self.patch.is_none() {
                    self.run_key = glyph_key(*font, *size, [*skew, *blur, *stroke], *mask, glyphs);
                    if self.moved_run(*origin, color) {
                        let drawn = (self.hot.len() - start) as u32;
                        self.push_spare(self.run_spare(drawn));
                        return;
                    }
                }
                // Built afresh, the run's records go straight on the end, and are placed in a pass all at once
                // when the clip holds every one (most text). Patched with other glyphs than before (text that
                // changed), they go straight into the command's slots, when it has room for every glyph, and are
                // placed the same way. Otherwise each goes in its slot, compared with what was there.
                let direct = match &self.patch {
                    None => Some(start),
                    Some(p) if p.changed && glyphs.len() <= p.end - p.at => Some(p.at),
                    Some(_) => None,
                };
                let mut at = direct.unwrap_or(0);
                let mut bounds = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
                let face = atlas.face(*font, *size, [*skew, *blur, *stroke]);
                // As `snap_glyph_at`, with the origin rounded once.
                let [rx, ry] = match &self.patch {
                    Some(p) => p.run_at,
                    None => run_at(*origin),
                };
                // Written straight to their slots, glyphs the face has slots for already go through a loop of
                // their own, its page table looked up once; the rest from the first it lacks go the long way.
                let mut rest = glyphs;
                if let Some(from) = direct {
                    // Into the command's slots, or onto the end made room for and cut back to what was written.
                    let end = match &self.patch {
                        Some(p) => p.end,
                        None => {
                            self.hot.resize(from + glyphs.len(), Hot::default());
                            self.hot.len()
                        }
                    };
                    let head = (self.clip, self.xform);
                    let out = &mut self.hot[from..end];
                    let (taken, wrote) = known_glyphs(glyphs, &atlas.dense[face], (rx, ry), head, out, &mut bounds);
                    at = from + wrote;
                    if self.patch.is_none() {
                        self.hot.truncate(at);
                    }
                    rest = &glyphs[taken..];
                    if !rest.is_empty() {
                        atlas.letters_of(engine, (*font, *size, [*skew, *blur, *stroke]), rest);
                    }
                }
                for g in rest {
                    let (sx, sy, sub) = snap_glyph(g.x, g.y);
                    let (ox, oy) = (sx + rx, sy + ry);
                    let known = atlas.known_glyph(face, g.glyph, sub).ok_or(());
                    let style = [*skew, *blur, *stroke];
                    let slot = match known.or_else(|()| {
                        self.room(atlas, |a| a.face_glyph(face, engine, *font, g.glyph, *size, style, sub))
                    }) {
                        Ok(Some(s)) => s,
                        Ok(None) => continue,
                        Err(()) => {
                            self.full = true;
                            continue;
                        }
                    };
                    if direct.is_some() {
                        self.direct_glyph(&mut at, &mut bounds, (ox, oy), slot);
                    } else {
                        let (x, y) = (ox + slot.x, oy + slot.y);
                        self.push_glyph([x, y, slot.w, slot.h], slot.u(), slot.v(), color);
                    }
                }
                if let Some(from) = direct {
                    let whole = self.place_run(from, at, bounds, color);
                    if self.patch.is_none() && whole {
                        self.run_whole = (at - from) as u32;
                    }
                }
                // Room to grow: text that changes (a counter, a clock) is patched in place while it fits.
                let drawn = (self.hot.len() - start) as u32;
                self.push_spare(self.run_spare(drawn));
            }
            Cmd::Path {
                path,
                transform,
                style,
                brush,
            } => {
                if self.edge_path(path, transform, style, brush) {
                    return;
                }
                // From its mask, made in the command's coordinates whatever the scale: where its program was made
                // for a range of scales (`Build::edge_path` keeps them), a build draws it from a mask at all of
                // them; elsewhere, at another scale a build may cover it from its edges.
                if !self.snaps_units() {
                    self.keep_same_scale();
                }
                let (ox, oy, sub) = snap_path(transform);
                let key = vector::mask_key(path, transform, sub, style);
                let known = atlas.known_path(&key).ok_or(());
                let slot = match known.or_else(|()| self.room(atlas, |a| a.path(key, path, transform, style, sub))) {
                    Ok(Some(s)) => s,
                    Ok(None) => {
                        // Always one instance, so a path that comes into view is patched in place.
                        self.push_spare(1);
                        return;
                    }
                    Err(()) => {
                        self.full = true;
                        self.push_spare(1);
                        return;
                    }
                };
                let (x, y) = (ox + slot.x, oy + slot.y);
                let (w, h) = (slot.w, slot.h);
                let mut inst = Instance {
                    kind: GLYPH,
                    rect: [x, y, w, h],
                    aux0: [slot.u() as f32, slot.v() as f32, 0.0, 0.0],
                    ..Instance::default()
                };
                // The mask's coverage, painted with the brush.
                if !self.path_brush(&mut inst, brush, transform) {
                    self.push_spare(1);
                    return;
                }
                // A big one only where its tiles reach, and cut around the corners of the clips it's in.
                if w * h >= 4096.0 {
                    let tiles = atlas
                        .tiles
                        .get(&slot.uv)
                        .filter(|t| (t.w, t.h) == (w as u32, h as u32))
                        .map(Arc::as_ref);
                    if self.mask_pieces(inst, tiles) {
                        return;
                    }
                }
                self.push(inst, [x, y, x + w, y + h]);
            }
            Cmd::PushClip(c) => {
                // Inside a transform that moves, its bounds are those around it: the shader clips to its rect.
                let moving = self.in_motion();
                let bounds = if moving {
                    self.clip_bounds()
                } else {
                    let r = c.rect;
                    let device = self.xf().device_bounds([r.x, r.y, r.right(), r.bottom()]);
                    intersect(self.clip_bounds(), device)
                };
                self.clips.push(ClipRecord {
                    rect: rect4(c),
                    radii: c.radii,
                    bounds,
                    parent: self.clip,
                    xform: self.xform,
                    alpha: self.clips[self.clip as usize].alpha,
                    flags: 0,
                });
                self.clip = self.clips.len() as u32 - 1;
                // Inside a transform, a patch that moves it moves its bounds too.
                if self.xform != 0 {
                    self.clips_through.push((self.clip, !moving));
                }
            }
            Cmd::PushClipPath(c) => {
                self.pin_motions();
                let record = self.clip_path(c, atlas);
                self.clips.push(record);
                self.clip = self.clips.len() as u32 - 1;
                // It's in its transform's coordinates: a patch that moves that moves its bounds alone. Inside a loose
                // one, they're those around it.
                if self.xform != 0 {
                    let loose = self.loose();
                    self.clips_through.push((self.clip, !loose));
                }
            }
            Cmd::PushTransform(t) => {
                if self.patch.is_some() {
                    return;
                }
                let outer = self.xf();
                let mut xf = compose(&outer, t);
                if self.moving {
                    let motion = Motion {
                        most: self.motion_scales[1],
                        reshapes: self.motion_reshapes,
                    };
                    xf = xf.moving(&outer, motion);
                }
                self.xforms.push(XformRecord::of(&xf));
                // One a patch moved before is likely to move again, each frame.
                let moved = match xf.persp {
                    None => self.prev.moved(self.index, self.xf_info.len()),
                    Some(_) => 0,
                };
                let k = self.xf_info.len();
                let mut info = XfInfo {
                    moving: self.moving,
                    motion: self.motion_scales,
                    reshapes: self.motion_reshapes,
                    loose: moved != 0,
                    zoomed: moved & ZOOMED != 0,
                    cmd: self.index as u32,
                    ..XfInfo::new(self.xform, *t, None, xf)
                };
                info.trail = self.prev.trail(self.index, info.built[0]);
                self.cut_transform(&mut info, k, t);
                self.xf_info.push(info);
                self.xform = k as u32;
                // What a transition moves in a layer can come to be anywhere in its clips.
                if self.moving && self.open.len() > 1 {
                    self.grow_drawn(self.clip_bounds());
                }
            }
            Cmd::PopTransform => {
                let k = self.xform as usize;
                // One that only moves, with no transform inside, moves from its parent (unless a transition
                // moves it otherwise).
                if self.patch.is_none()
                    && k + 1 == self.xf_info.len()
                    && !self.xf_info[k].moving
                    && vector::is_translation(&self.xf_info[k].local)
                    && self.xf_info[self.xf_info[k].parent as usize].xf.persp.is_none()
                {
                    self.xf_info[k].relative = true;
                    self.xforms[k] = XformRecord::at(&self.xf_info, k);
                }
                self.xform = self.xf_info[k].parent;
            }
            Cmd::PopClip => {
                self.clip = self.clips[self.clip as usize].parent;
            }
            Cmd::PushLayer { opacity, blend } => {
                // Inside a transform that moves, it covers its clips (see `pop_layer`).
                if !self.in_motion() {
                    self.bounds_through_transforms();
                }
                let index = self.passes.len();
                // Bounded by its parent until it closes and its contents are known.
                let bounds = self.pass_bounds();
                let items = self.item_pool.pop().unwrap_or_default();
                self.passes.push(Pass {
                    bounds,
                    items,
                    composited: false,
                    target: 0,
                    offset: [0; 2],
                    late: false,
                    kind: PassKind::Layer,
                });
                self.open.push((index, *opacity, [0.0; 4], self.records.len()));
                self.blends.push(*blend);
            }
            Cmd::PushFilter(steps) => self.push_filter(steps),
            Cmd::PopFilter => self.pop_filter(),
            Cmd::PushProjection(h) => self.push_projection(h),
            Cmd::PopProjection => self.pop_projection(),
            Cmd::Backdrop { steps, .. } => self.backdrop(steps, None),
            Cmd::PushOpacity { opacity } => {
                // A record of its own, that the shader multiplies the alpha of what's inside by (`ruin_vertex` in
                // paint.wgsl): no pass. Its transition is the one tied to it, which `build` gives it.
                let record = ClipRecord::fade(*opacity, 0, self.clip, &self.clips, self.xform);
                self.clips.push(record);
                self.clip = self.clips.len() as u32 - 1;
                if self.xform != 0 {
                    self.clips_through.push((self.clip, false));
                }
            }
            Cmd::PopOpacity => {
                if self.clips[self.clip as usize].fades() {
                    self.clip = self.clips[self.clip as usize].parent;
                }
            }
            Cmd::PushMask { luminance, inverted } => {
                self.pin_motions();
                // A mask's passes cover its clip, not just what they drew, so what's in them can move when a
                // tick patches it. Inside a loose transform its clips are bounded by those around it, and so are
                // its passes; inside another, they keep their size wherever it moves them (see `MaskPlace`), unless
                // it's seen in perspective.
                let parent = self.open.last().expect("the root pass is open").0;
                let (loose, flat) = (self.loose(), self.flat());
                let through = self.xform != 0 && !loose && flat && self.sheet_here().is_none();
                if !loose && !flat {
                    self.bounds_through_transforms();
                }
                let bounds = if through {
                    let (c, shown) = mask_clip_box(&self.clips, &self.xf_info, self.clip);
                    mask_bounds(c, shown, self.passes[parent].bounds)
                } else {
                    self.clip_pass_bounds()
                };
                let fitted = bounds.map(|b| self.fit(b));
                let through = through && fitted == bounds;
                if fitted != bounds {
                    self.bounds_through_transforms();
                }
                let bounds = fitted.filter(|&b| !empty_px(b));
                let pass = self.open_pass(bounds, PassKind::Mask);
                self.passes[pass].composited = bounds.is_some();
                let place = through.then(|| {
                    self.masks_through.push(MaskPlace {
                        cmd: self.index,
                        clip: self.clip,
                        parent: parent as u32,
                        mask: pass as u32,
                        content: NO_PLACE,
                        instance: NO_PLACE,
                    });
                    self.masks_through.len() - 1
                });
                self.masks.push(MaskOpen {
                    pass,
                    drawn: bounds,
                    content: false,
                    luminance: *luminance,
                    inverted: *inverted,
                    place,
                });
                // The mask itself isn't faded by the opacity around it, only what it masks (as in cpu.rs).
                if self.clips[self.clip as usize].alpha != 0 {
                    let mut record = ClipRecord::fade(1.0, 0, self.clip, &self.clips, self.xform);
                    record.alpha = 0;
                    self.clips.push(record);
                    self.clip = self.clips.len() as u32 - 1;
                    if self.xform != 0 {
                        self.clips_through.push((self.clip, false));
                    }
                }
            }
            Cmd::MaskContent => {
                self.end_mask_fade();
                self.mask_content();
            }
            Cmd::PopMask => {
                self.end_mask_fade();
                self.pop_mask();
            }
            Cmd::PopLayer => {
                if self.open.len() > 1 {
                    self.pop_layer();
                }
            }
            Cmd::Image {
                image,
                region,
                tint,
                tile,
                shape,
                filter,
                joins,
            } => self.image(image, *region, *tint, tile, shape, (*filter, *joins), (0, 0), atlas),
            Cmd::Host { node, shape } => self.host(*node, shape),
            Cmd::Effect {
                node,
                shape,
                scale,
                call,
            } => match self.sheet_here() {
                Some(_) => self.effect_on_sheet(*node, shape, *scale, call),
                None => self.effect(*node, shape, *scale, call),
            },
        }
    }

    /// An image: its shape, filled with the level of it [`image_sampling`] picks, as large as a texture may be (a
    /// coarser level, for one bigger than that: [`Textures::side`]), sampled in paint.wgsl as [`image_color`] does: only
    /// `region` of it, multiplied by `tint`; its sides `joins` meets another image at, each pixel there wholly one's.
    /// `flags` are more of its flags, and `color` its instance's.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn image(
        &mut self,
        image: &Arc<Image>,
        region: [u32; 4],
        tint: [u8; 4],
        tile: &Tile,
        shape: &RRect,
        (filter, joins): (ImageFilter, [bool; 4]),
        (flags, color): (u32, u32),
        atlas: &mut Atlas,
    ) {
        if !(tile.size[0] > 0.0 && tile.size[1] > 0.0) {
            return;
        }
        let r = tile.bounds(shape.rect);
        if !(r.w > 0.0 && r.h > 0.0) {
            return;
        }
        let host = image.texture_key().is_some();
        // Its level is picked here alone: inside a transform a transition moves, for the biggest it's ever drawn, as
        // only the transform's record is rewritten while it runs; elsewhere, for as far as a patch may scale it.
        let xf = self.xf();
        let mut scale = xf.scale;
        if self.xform != 0 && xf.persp.is_none() && !host {
            if self.moving_here() {
                self.mark_motion_paths();
                scale = Some(self.motion_range()[1]).filter(|m| m.is_finite()).unwrap_or(scale);
            } else {
                let [lo, hi] = sampling_scales(image, region, tile, scale, filter);
                self.keep_scales(lo, hi);
            }
        }
        let mut s = image_sampling(image, region, tile, scale, filter);
        if !host {
            atlas.textures.want(image, s.level);
        }
        let limit = atlas.textures.side();
        let too_big = |level: u32| {
            let (w, h) = image.level_size(level);
            w > limit || h > limit
        };
        if !host && s.level + 1 < image.levels() && too_big(s.level) {
            let mut level = s.level + 1;
            while level + 1 < image.levels() && too_big(level) {
                level += 1;
            }
            s = level_sampling(image, region, tile, level, ImageFilter::Smooth);
        }
        // An icon shares the image atlas; any other picture has a texture of its own, its corner at texel 0, and so has
        // one of blocks the GPU reads or of light past white, however small: they aren't the atlas's kind of texel. So
        // does one that plays: its frames would fill the atlas.
        let blocks = !host && atlas.textures.blocks(image, s.level).is_some();
        let own = host || atlas.textures.apart(image, s.level) || image.animation().is_some();
        let read = if host || blocks { textures::read_flags(image) } else { 0 };
        let shared = match !own && atlas.images.takes(image.level_size(s.level), atlas.textures.icon) {
            true => self.image_room(atlas, image, s.level),
            false => Ok(None),
        };
        let (uv, texture) = match shared {
            Ok(Some(uv)) => (uv, 0),
            Ok(None) => (0, atlas.textures.of(image, s.level)),
            Err(()) => {
                self.images_full = true;
                return;
            }
        };
        let (lw, lh) = s.size;
        let uv = uv + (s.offset.0 | s.offset.1 << 16);
        let texels = s.texels;
        let flags = flags
            | read
            | [0, IMAGE_NEAREST][usize::from(s.nearest)]
            | [0, IMAGE_CUT][usize::from(tile.cut(shape.rect).is_some())]
            | [0, IMAGE_GAPS][usize::from(tile.has_gaps())]
            | [0, IMAGE_REPEAT_X][usize::from(tile.repeat[0])]
            | [0, IMAGE_REPEAT_Y][usize::from(tile.repeat[1])]
            | (0..4).filter(|&k| joins[k]).fold(0, |f, k| f | IMAGE_JOIN_TOP << k)
            | match s.pixelated {
                [1, 1] => 0,
                [kx, ky] => IMAGE_PIXELATED | kx << 16 | ky << 24,
            };
        self.push(
            Instance {
                kind: IMAGE,
                tracks: texture,
                tile_gap: tile
                    .has_gaps()
                    .then(|| std::array::from_fn(|k| if tile.repeat[k] { tile.gap[k] } else { 0.0 })),
                rect: rect4(shape),
                radii: shape.radii,
                aux0: [tile.origin[0], tile.origin[1], texels[0], texels[1]],
                aux1: [uv, lw | lh << 16, flags, u32::from_le_bytes(tint)],
                color,
                ..Instance::default()
            },
            [r.x, r.y, r.right(), r.bottom()],
        );
    }

    /// A glyph run drawn from its glyphs' distance fields (see [`ruin::text::TextFields`]), as the CPU's
    /// `Raster::field_run` draws it: a [`FIELD`] instance a glyph, at its own place across. It gets no spare instances:
    /// one with no cold record can't take a field's.
    pub(crate) fn field_run(
        &mut self,
        atlas: &mut Atlas,
        engine: &mut dyn GlyphSource,
        (font, size, skew, stroke_em): (FontId, f32, f32, f32),
        origin: [f32; 2],
        glyphs: &[GlyphPos],
        color: u32,
    ) {
        let (stroke_em, band) = crate::text::stroke_from(stroke_em, atlas.field_em());
        let seen = if self.xf_scale().1 {
            Seen::InPerspective
        } else {
            Seen::Flat
        };
        for (i, g) in glyphs.iter().enumerate() {
            let mut got = atlas.field(engine, font, &glyphs[i..], [skew, stroke_em]);
            while got.is_err() && atlas.images.evict() {
                got = atlas.field(engine, font, &glyphs[i..], [skew, stroke_em]);
            }
            let slot = match got {
                Ok(Some(s)) => s,
                Ok(None) => continue,
                Err(()) => {
                    self.images_full = true;
                    atlas.letters.full = true;
                    return;
                }
            };
            let (k, texels) = (size / slot.em, slot.em / size);
            let at = field_at(origin, g, size, seen);
            let (x, y) = (at[0] + slot.x as f32 * k, at[1] + slot.y as f32 * k);
            let (w, h) = ((slot.size & 0xffff) as f32 * k, (slot.size >> 16) as f32 * k);
            self.push(
                Instance {
                    kind: FIELD,
                    rect: [x, y, w, h],
                    aux0: [band * slot.em / 2.0 / crate::text::FIELD_RANGE, 0.0, texels, texels],
                    aux1: [slot.uv, slot.size, 0, 0],
                    color,
                    ..Instance::default()
                },
                [x, y, x + w, y + h],
            );
        }
    }

    /// A glyph run in a font with color glyphs, as the CPU's `Raster::emoji_run` draws it: each of those as its
    /// image, and the font's other glyphs as any font's.
    fn emoji_run(
        &mut self,
        atlas: &mut Atlas,
        engine: &mut dyn GlyphSource,
        (font, size, skew, stroke): (FontId, f32, f32, f32),
        origin: [f32; 2],
        glyphs: &[GlyphPos],
        color: Rgba8,
    ) {
        // It isn't found again by its key, as a run of plain glyphs is.
        self.run_key = 0;
        let smooth = self.xf().draws_from_fields(&atlas.text_fields, size, 0.0);
        // As `RenderCore::in_world` has it: a patch doesn't set `in_world`.
        let world = self.xf_info[0].xf.persp.is_some();
        for g in glyphs {
            if world && let Some(emoji) = atlas.emojis.in_world(engine, font, g.glyph, skew, color) {
                if stroke <= 0.0 {
                    self.world_emoji(&emoji, size, [origin[0] + g.x, origin[1] + g.y], color.0, atlas);
                }
                continue;
            }
            if let Some(emoji) = atlas.emojis.glyph(engine, font, g.glyph, size, skew, color) {
                if stroke > 0.0 {
                    continue;
                }
                let (tile, shape) = emoji.place(crate::paint::cpu::emoji_at(origin, g, EmojiAt::when(smooth)));
                let (w, h) = emoji.image.size();
                let how = (ImageFilter::Smooth, [false; 4]);
                let glyph = (IMAGE_GLYPH, color.0);
                self.image(&emoji.image, [0, 0, w, h], [255; 4], &tile, &shape, how, glyph, atlas);
                continue;
            }
            if smooth {
                let one = std::slice::from_ref(g);
                self.field_run(atlas, engine, (font, size, skew, stroke / size), origin, one, color.0);
                continue;
            }
            let (ox, oy, sub) = snap_glyph_at(origin, g.x, g.y);
            match self.room(atlas, |a| {
                a.glyph(engine, font, g.glyph, size, [skew, 0.0, stroke], sub)
            }) {
                Ok(Some(s)) => self.push_glyph([ox + s.x, oy + s.y, s.w, s.h], s.u(), s.v(), color.0),
                Ok(None) => {}
                Err(()) => self.full = true,
            }
        }
    }

    /// A color glyph on a page in a 3D scene, its origin at `at`, with all its levels ([`Emojis::in_world`]): each pixel says
    /// which of them it reads (`world_glyph` in paint.wgsl), as the camera moves with nothing built again.
    fn world_emoji(&mut self, emoji: &Emoji, size: f32, at: [f32; 2], color: u32, atlas: &mut Atlas) {
        let image = &emoji.image;
        atlas.textures.want(image, 0);
        // Short of memory, its image is halved as any picture's is, which halves each of its levels.
        let limit = atlas.textures.side();
        let fits = |level: u32| image.width() >> level <= limit && image.height() >> level <= limit;
        let level = (0..WORLD_LEVELS).find(|&l| fits(l)).unwrap_or(WORLD_LEVELS - 1);
        let texture = atlas.textures.of(image, level);
        let (w, h) = image.level_size(level);
        let r = emoji.rect;
        let r = [at[0] + r.x * size, at[1] + r.y * size, r.w * size, r.h * size];
        let texels = WORLD_EM / size / (1 << level) as f32;
        self.push(
            Instance {
                kind: IMAGE,
                tracks: texture,
                rect: r,
                aux0: [r[0], r[1], texels, texels],
                // The biggest level's size: the others are beside it, half as wide.
                aux1: [0, (w / 3 * 2) | h << 16, IMAGE_GLYPH | IMAGE_LEVELS, u32::MAX],
                color,
                ..Instance::default()
            },
            [r[0], r[1], r[0] + r[2], r[1] + r[3]],
        );
    }

    /// An icon's corner in the image atlas, letting the pages this build hasn't drawn from go while it finds no
    /// room (only in a full build: see [`ImageAtlas::evict`]): `None` when a full build finds none though it can't
    /// grow, for the icon to have a texture of its own.
    fn image_room(&mut self, atlas: &mut Atlas, image: &Arc<Image>, level: u32) -> Result<Option<u32>, ()> {
        let mut got = atlas.images.slot(image, level);
        while got.is_err() && atlas.images.evict() {
            got = atlas.images.slot(image, level);
        }
        match got {
            Ok(uv) => Ok(Some(uv)),
            Err(()) if atlas.textures.building && atlas.images.size() >= atlas.images.limit => Ok(None),
            Err(()) => Err(()),
        }
    }

    /// A canvas: drawn straight into the pass it's in, or into a texture of its own that's composited with its
    /// rounded corners and clips.
    pub(crate) fn host(&mut self, node: NodeId, shape: &RRect) {
        if self.patch.is_some() {
            return;
        }
        self.pin_motions();
        let shape = &host_shape(&self.xf(), shape);
        let parent = self.open.last().expect("the root pass is open").0;
        let bounds = host_bounds(shape, self.clip_bounds(), self.pass_bounds());
        // One inside a fade has a texture of its own too, as its composite is faded.
        let masked = self.rounding
            || !shape.is_rect()
            || self.clip_rounded()
            || self.clips[self.clip as usize].alpha != 0
            || self.sheet_here().is_some();
        // One drawn straight into its pass moves with the transforms around it when a patch changes them (see
        // `try_patch`); one out of view, or with a texture of its own, is where they are now.
        if masked || bounds.is_none() {
            self.bounds_through_transforms();
        }
        let Some(bounds) = bounds else {
            return;
        };
        let index = self.hosts.len();
        let cmd = self.records.len();
        if !masked {
            self.grow_drawn(bounds.map(|v| v as f32));
            self.hosts.push(HostSlot {
                node,
                shape: *shape,
                bounds,
                pass: parent,
                cmd,
                masked,
                effect: None,
            });
            self.passes[parent].items.push(PassItem::Host(index));
            return;
        }
        let pass = self.passes.len();
        let mut items = self.item_pool.pop().unwrap_or_default();
        items.push(PassItem::Host(index));
        self.passes.push(Pass {
            bounds,
            items,
            composited: true,
            target: 0,
            offset: [0; 2],
            late: false,
            kind: PassKind::Canvas,
        });
        self.hosts.push(HostSlot {
            node,
            shape: *shape,
            bounds,
            pass,
            cmd,
            masked,
            effect: None,
        });
        let instance = self.hot.len() as u32;
        let r = shape.rect;
        self.push(
            Instance {
                kind: HOST,
                rect: rect4(shape),
                radii: shape.radii,
                aux0: [bounds[0] as f32, bounds[1] as f32, 0.0, 0.0],
                ..Instance::default()
            },
            [r.x, r.y, r.right(), r.bottom()],
        );
        self.composite(PassItem::Layer(pass, instance), instance);
    }

    /// An effect: drawn straight into the pass it's in, around its border box, clipped to the clip's bounds
    /// (not its rounded corners), and faded by the opacities around it as they are when its shapes are made.
    pub(crate) fn effect(&mut self, node: NodeId, shape: &RRect, scale: f32, call: &Arc<crate::fx::effect::Call>) {
        if self.patch.is_some() {
            return;
        }
        self.pin_motions();
        let shape = host_shape(&self.xf(), shape);
        let parent = self.open.last().expect("the root pass is open").0;
        let bounds = host_bounds(
            &shape.outset(call.reach * scale),
            self.clip_bounds(),
            self.passes[parent].bounds,
        );
        let Some(bounds) = bounds else {
            self.bounds_through_transforms();
            return;
        };
        let index = self.hosts.len();
        self.grow_drawn(bounds.map(|v| v as f32));
        self.hosts.push(HostSlot {
            node,
            shape,
            bounds,
            pass: parent,
            cmd: self.records.len(),
            masked: false,
            effect: Some(EffectPart {
                call: call.clone(),
                scale,
                instances: 0..0,
            }),
        });
        self.passes[parent].items.push(PassItem::Effect(index));
    }
}

/// A border's flags for its dashed and dotted sides.
fn dash_flags(dash: &[Dash; 4]) -> u32 {
    dash.iter().enumerate().fold(0, |f, (i, d)| match d {
        Dash::Solid => f,
        Dash::Dashed => f | (1 << i),
        Dash::Dotted => f | (DOTTED << i),
    })
}

/// The color `cmd` draws its one instance in, when that instance, `hot` (the rest of it in `colds`), is what
/// it draws in all but its color: a solid fill or a one-color border that only changed color (a theme, a hover).
#[inline]
pub(crate) fn only_recolored(cmd: &Cmd, hot: &Hot, colds: &[Cold], lights: &mut Lights) -> Option<u32> {
    let (kind, rect, rest, color) = match cmd {
        Cmd::Fill {
            shape,
            paint: Paint::Solid(c),
            joins,
        } => (
            FILL,
            rect4(shape),
            Cold {
                radii: shape.radii,
                aux1: [
                    (0..4).filter(|&k| joins[k]).fold(0, |f, k| f | FILL_JOIN_TOP << k),
                    0,
                    0,
                    0,
                ],
                ..Cold::default()
            },
            lights.pack(*c),
        ),
        Cmd::Border {
            outer,
            widths,
            colors,
            dash,
            light: None,
        } if colors.iter().all(|c| *c == colors[0]) => (
            BORDER,
            rect4(outer),
            Cold {
                radii: outer.radii,
                aux0: *widths,
                flags: dash_flags(dash) | ONE_COLOR,
                ..Cold::default()
            },
            lights.border(colors, None)[0],
        ),
        _ => return None,
    };
    let cold = colds.get(hot.more as usize).filter(|_| hot.more != 0)?;
    (hot.kind == kind
        && hot.rect.map(f32::to_bits) == rect.map(f32::to_bits)
        && same_words(cold_words(cold), cold_words(&rest)))
    .then_some(color)
}
