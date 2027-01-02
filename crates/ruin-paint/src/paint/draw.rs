//! Drawing boxes: their decoration, content, clips and children.

use super::*;

/// Where an animation draws.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LottieFit {
    /// Its frame at the media's time.
    pub(crate) frame: f32,
    /// What fits it into the content box, centered.
    pub(crate) to_page: vector::Transform,
    /// The composition's frame on the page.
    pub(crate) frame_rect: Rect,
}

impl<'a> Builder<'a> {
    pub(crate) fn ctx(&self, style: &ComputedStyle) -> LengthCtx {
        style.length_ctx(self.styles.root, self.viewport)
    }

    /// Box `b`, styled `style`, in the coordinates being drawn in, its edges where they're drawn (see [`crisp`]).
    #[inline]
    pub(crate) fn local(&self, b: &BoxLayout, style: &ComputedStyle) -> BoxLayout {
        let mut b = self.laid(b);
        if style.crisp_edges > 0.0 {
            crisp::snap(style, &mut b.rect, &mut b.border, &mut b.padding);
        }
        b
    }

    /// Box `b` in the coordinates being drawn in, its edges where they're laid out.
    #[inline]
    pub(crate) fn laid(&self, b: &BoxLayout) -> BoxLayout {
        let (x, y) = self.origin;
        let rect = self.media.drawn_size(b);
        BoxLayout {
            rect: Rect::new(rect.x - x, rect.y - y, rect.w, rect.h),
            ..b.clone()
        }
    }

    /// Whether a box, styled `style`, draws what's under it in coordinates of its own, moved to its place by a
    /// translation (see [`group_origin`]): one that holds more than a single item, opening no transform, layer,
    /// clip or mask, and not scrolled. When the box moves, its group's transform is all that changes in what it
    /// holds: a resize that moves every card in a grid rewrites each card's transform and border, not its text.
    /// Nor does one with crisp edges where a CSS pixel isn't whole device pixels (see [`crisp`]).
    pub(crate) fn groups(&self, b: &BoxLayout, style: &ComputedStyle) -> bool {
        self.layout.children(b).len() >= 2 && !self.clips(b, style) && !scrolls(style) && crisp::may_move(style)
    }

    /// Where text `t` starts in the coordinates being drawn in.
    #[inline]
    pub(crate) fn text_at(&self, t: &TextLayout) -> (f32, f32) {
        (t.rect.x - self.origin.0, t.rect.y - self.origin.1)
    }

    pub(crate) fn item(&mut self, item: Item) {
        match item {
            Item::Box(i) => self.boxed(i),
            Item::Text(i) => self.text(i),
        }
    }

    pub(crate) fn boxed(&mut self, i: usize) {
        if !self.plainly_boxed(i) {
            self.wholly_boxed(i);
        }
    }

    /// Draws box `i`, whatever its style and the host do to it.
    #[inline(never)]
    fn wholly_boxed(&mut self, i: usize) {
        let layout = self.layout;
        let Some(style) = self.styles.get(layout.boxes[i].node) else {
            return;
        };
        if self.shown_elsewhere(layout.boxes[i].node) {
            return;
        }
        let fades = self.fades(layout.boxes[i].node) || fade::keeps_fade(style);
        if (style.opacity <= 0.0 && !fades) || self.media.hides(layout.boxes[i].node) || self.media.host_draws(style) {
            return;
        }
        // A box starting a 3D scene draws it, itself among its planes; one of its planes is placed by it.
        let plane = self.plane == Some(i as u32);
        if !plane && style.preserves_3d() {
            self.scene(i);
            return;
        }
        let outer = self.local(&layout.boxes[i], style);
        let b = &outer;
        let sampled = self.sampled(b.node, style, (b.rect.w, b.rect.h));
        let style = sampled.as_deref().unwrap_or(style);
        let transform = if plane {
            None
        } else {
            self.placed_at(style, &layout.boxes[i], b)
        };
        let transform_at = self.cmds.len();
        let projected = match transform {
            // Turned away with `backface-visibility: hidden`: nothing of it or in it shows.
            Some(Placement::Hidden) => return,
            Some(Placement::Flat(t)) => {
                self.cmds.push(Cmd::PushTransform(t));
                false
            }
            Some(Placement::Projected(p)) => {
                self.cmds.push(Cmd::PushProjection(p));
                true
            }
            None => false,
        };
        // Below full opacity, it multiplies the alpha of what it draws, unless it's isolated in a layer of its own.
        // So does an inline element it's in.
        // A blend mode draws it into a layer too, mixed with what's under it as the layer's composited.
        let (opacity, faded, boxed_parent) = self.fade_around(layout.boxes[i].node, style);
        let may_layer = self.may_layer(layout.boxes[i].node);
        let blend = if may_layer {
            style.mix_blend_mode
        } else {
            BlendMode::Normal
        };
        // A view transition's two pictures of one thing add up in a layer of their own.
        let pair = (self.media.view_transition.as_ref()).is_some_and(|v| v.pairs.contains(&layout.boxes[i].node));
        let layer = opacity < 1.0 || faded || blend != BlendMode::Normal || pair;
        let isolated = may_layer && style.isolation == Isolation::Isolate || blend != BlendMode::Normal || pair;
        let layer_at = self.cmds.len();
        if layer {
            self.cmds.push(match isolated {
                true => Cmd::PushLayer { opacity, blend },
                false => Cmd::PushOpacity { opacity },
            });
        }
        let clip_path_at = self.cmds.len();
        let clip_path = self.box_clip(b, style);
        let clipped = clip_path.is_some();
        self.cmds.extend(clip_path);
        let mask_at = self.cmds.len();
        let masked = self.box_mask(b, style);
        let mask = masked.then_some(mask_at..self.cmds.len());
        // A filter runs over what the box and what it holds draw, inside its clip path and mask.
        let filter_at = self.cmds.len();
        let filter = self.box_filter(b.node, style);
        let filtered = filter.is_some();
        self.cmds.extend(filter);
        // A group draws itself and what it holds in its own coordinates.
        let group =
            transform.is_none() && !plane && !layer && !clipped && !masked && !filtered && self.groups(b, style);
        let (origin, space) = (self.origin, self.space);
        let group_at = self.cmds.len();
        let inner;
        let b = if group {
            let o = group_origin(layout.boxes[i].rect);
            self.cmds.push(group_transform(o, origin));
            (self.origin, self.space) = (o, i as u32);
            inner = self.local(&layout.boxes[i], style);
            &inner
        } else {
            b
        };
        let start = self.cmds.len();
        let (seamed, radius_len) = self.box_decor(b, style);
        let end = self.cmds.len();
        if let Some(index) = &mut self.index {
            if seamed {
                index.seamed.push(b.node);
            }
            index.box_units[i] = self.unit;
            index.drawn_boxes.push(i as u32);
            if self.plane.is_some() {
                index.scene_boxes.push(i as u32);
            }
            let flag = |on: bool, flag: u16| if on { flag } else { 0 };
            let flags = flag(transform.is_some(), BoxCmds::TRANSFORM)
                | flag(layer, BoxCmds::LAYER)
                | flag(clipped, BoxCmds::CLIP_PATH)
                | flag(masked, BoxCmds::MASK)
                | flag(filtered, BoxCmds::FILTER)
                | flag(group, BoxCmds::GROUP)
                | flag(projected, BoxCmds::PROJECTED)
                | flag(boxed_parent, BoxCmds::BOXED_PARENT);
            let mut bc = BoxCmds::painted(flags, mask.as_ref().map_or(0, |m| m.len()), start..end, space);
            bc.radius_len = cmd_index(radius_len);
            // Its places before its decor are found back from it.
            debug_assert_eq!(
                (
                    bc.transform(),
                    bc.layer(),
                    bc.clip_path(),
                    bc.mask(),
                    bc.filter(),
                    bc.group()
                ),
                (
                    transform.map(|_| transform_at),
                    layer.then_some(layer_at),
                    clipped.then_some(clip_path_at),
                    mask,
                    filtered.then_some(filter_at),
                    group.then_some(group_at)
                )
            );
            index.boxes[i] = bc;
        }
        let clip = self.clips(b, style);
        if clip {
            if let Some(index) = &mut self.index {
                let bc = &mut index.boxes[i];
                debug_assert_eq!(
                    bc.decor.end as usize,
                    self.cmds.len(),
                    "a box's clip is where its decor ends"
                );
                bc.set(BoxCmds::CLIP, true);
            }
            let clip = self.overflow_clip(b, style);
            self.cmds.push(clip);
        }
        let content = self.cmds.len();
        self.content(b, style);
        if let Some(index) = &mut self.index {
            let bc = &mut index.boxes[i];
            debug_assert_eq!(
                bc.content().start as usize,
                content,
                "a box's content is after its decor and clip"
            );
            bc.content_end = cmd_index(self.cmds.len());
        }
        // A scroll container's children move through a transform of their own, even unscrolled, so scrolling
        // rewrites it alone.
        let scrolled = scrolls(style);
        if scrolled {
            if let Some(index) = &mut self.index {
                let bc = &mut index.boxes[i];
                debug_assert_eq!(
                    bc.content_end as usize,
                    self.cmds.len(),
                    "a box scrolls where its content ends"
                );
                bc.set(BoxCmds::SCROLL, true);
            }
            self.cmds.push(scroll_transform(self.media.scroll_offset(b.node)));
        }
        let layout = self.layout;
        // A scroll container that clips draws only the children that reach into its window: all of them are
        // units first, one after another, then those drawn are.
        let unit = self.unit;
        let children = layout.children(b);
        let first = match &mut self.index {
            Some(index) if scrolled && clip => {
                let rect = window_rect(layout, self.media, i);
                let first = index.units.len() as u32;
                index.windows.push(Window {
                    scroller: i as u32,
                    rect,
                    first,
                    count: children.len() as u32,
                    sorted: false,
                    span: (0, children.len() as u32),
                });
                Some((first, index.windows.len() as u32 - 1, rect))
            }
            _ => None,
        };
        if let Some((_, w, rect)) = first {
            self.units(i, children, w, rect);
        }
        // Only the children that may be drawn are looked at: those in a sorted window's span.
        let (from, to) = match (&first, &self.index) {
            (Some((_, w, _)), Some(index)) => index.windows[*w as usize].span,
            _ => (0, children.len() as u32),
        };
        let first = first.map(|(first, ..)| first);
        // A plane that carries its scene on holds planes of their own, which the scene draws.
        let planes = plane && style.preserves_3d();
        for (k, &child) in children.iter().enumerate().take(to as usize).skip(from as usize) {
            if planes && matches!(child, Item::Box(_)) {
                continue;
            }
            let start = self.cmds.len();
            if let (Some(first), Some(index)) = (first, &self.index) {
                let u = first + k as u32;
                if !index.units[u as usize].drawn {
                    continue;
                }
                self.unit = u;
            }
            self.item(child);
            if let (Some(_), Some(index)) = (first, &mut self.index) {
                index.units[self.unit as usize].cmds = Span::new(start..self.cmds.len());
            }
        }
        self.unit = unit;
        if scrolled {
            self.cmds.push(Cmd::PopTransform);
            if clip {
                if let Some(index) = &mut self.index {
                    index.boxes[i].bars = cmd_index(self.cmds.len());
                }
                scrollbar_cmds(&mut self.cmds, b.node, b.padding_box(), self.media, style);
            }
        }
        if clip {
            self.cmds.push(Cmd::PopClip);
        }
        let outline = self.cmds.len();
        self.box_outline(b, style);
        if self.index.is_some() {
            let by_kind = self.draws_by_kind(b.node);
            let draws_nothing = self.draws_nothing(b.node, style, by_kind);
            if let Some(index) = &mut self.index {
                let bc = &mut index.boxes[i];
                bc.outline = Span::new(outline..self.cmds.len());
                bc.set(BoxCmds::INERT, !bc.opens() && draws_nothing);
                bc.set(BoxCmds::BY_KIND, by_kind);
            }
        }
        if group {
            self.cmds.push(Cmd::PopTransform);
            (self.origin, self.space) = (origin, space);
        }
        if filtered {
            self.cmds.push(Cmd::PopFilter);
        }
        if masked {
            self.cmds.push(Cmd::PopMask);
            self.cmds.push(Cmd::PopClip);
        }
        if clipped {
            self.cmds.push(Cmd::PopClip);
        }
        if layer {
            self.cmds.push(if isolated { Cmd::PopLayer } else { Cmd::PopOpacity });
        }
        if projected {
            self.cmds.push(Cmd::PopProjection);
        } else if transform.is_some() {
            self.cmds.push(Cmd::PopTransform);
        }
    }

    /// What a replaced element draws in its content box: an svg's shapes, or a lottie's animation.
    pub(crate) fn content(&mut self, b: &BoxLayout, style: &ComputedStyle) {
        self.gap_rules(b, style);
        #[cfg(feature = "math")]
        self.math_marks(b, style);
        self.svg_content(b, style);
        self.lottie_content(b, style);
        self.image_content(b, style);
        self.view_content(b, style);
        self.view_picture(b);
        self.leaving_picture(b);
    }

    /// A 3D view's shapes, through its camera, in its content box and clipped to it, rounded as the padding
    /// edge's corners continue inward.
    pub(crate) fn view_content(&mut self, b: &BoxLayout, style: &ComputedStyle) {
        if self.media.views.is_empty() || style.visibility != Visibility::Visible {
            return;
        }
        let Some(view) = self.media.views.get(&b.node) else {
            return;
        };
        let ctx = self.ctx(style);
        let shape = RRect::new(b.rect, radii(style, b.rect, &ctx));
        let content = shape.inset(b.border).inset(b.padding);
        if !(content.rect.w > 0.0 && content.rect.h > 0.0) {
            return;
        }
        self.cmds.push(match Shaped::of(style, shape) {
            Some(s) => s.clip(content.rect),
            None => Cmd::PushClip(content),
        });
        let samples = match self.media.samples3d {
            0 => view3d::SAMPLES,
            n => n,
        };
        view.paint(view3d::id_of(b.node), content.rect, samples, &mut self.cmds);
        self.cmds.push(Cmd::PopClip);
    }

    /// An `img` element's image, or that of any box's `content`, sized and placed in its content box by `object-fit` and `object-position`, and
    /// clipped to it, rounded as the padding edge's corners continue inward.
    pub(crate) fn image_content(&mut self, b: &BoxLayout, style: &ComputedStyle) {
        if !self.media.shows_image(b.node, style) || style.visibility != Visibility::Visible {
            return;
        }
        // The image with its own pixels for each CSS pixel, or a gradient.
        let shown = match style.content.replacement().map(|i| &**i) {
            Some(BgImage::Gradient(g)) => Err(g),
            Some(image) => {
                let Some((src, density)) = image.picture() else { return };
                let Some(sprite) = self.media.upright_sprite(src) else {
                    return;
                };
                Ok((sprite, Some(density)))
            }
            None => Ok((self.media.images[&b.node].clone(), None)),
        };
        let ctx = self.ctx(style);
        let shape = RRect::new(b.rect, radii(style, b.rect, &ctx));
        let content = shape.inset(b.border).inset(b.padding);
        let c = content.rect;
        if !(c.w > 0.0 && c.h > 0.0) {
            return;
        }
        let (sprite, density) = match shown {
            Ok((sprite, density)) => (sprite.oriented(style.image_orientation), density),
            // It has no size of its own, so it fills the box however it's to fit.
            Err(g) => {
                self.cmds.push(Cmd::Fill {
                    joins: [false; 4],
                    shape: content,
                    paint: gradient(g, c, style.color, &ctx, None),
                });
                return;
            }
        };
        let (iw, ih) = match density {
            Some(density) => sprite.size_at(density, (c.w, c.h)).unwrap_or((c.w, c.h)),
            None => sprite.natural_size(),
        };
        let (contain, cover) = ((c.w / iw).min(c.h / ih), (c.w / iw).max(c.h / ih));
        let (w, h) = match style.object_fit {
            ObjectFit::Fill => (c.w, c.h),
            ObjectFit::Contain => (iw * contain, ih * contain),
            ObjectFit::Cover => (iw * cover, ih * cover),
            ObjectFit::None => (iw, ih),
            ObjectFit::ScaleDown => (iw * contain.min(1.0), ih * contain.min(1.0)),
            ObjectFit::CoverScaleDown => (iw * cover.min(1.0), ih * cover.min(1.0)),
        };
        let (px_, py_) = style.object_position;
        let dest = Rect::new(c.x + px_.resolve(c.w - w, &ctx), c.y + py_.resolve(c.h - h, &ctx), w, h);
        let tile = Tile {
            origin: [dest.x, dest.y],
            size: [w, h],
            repeat: [false; 2],
            gap: [0.0; 2],
        };
        let filter = ImageFilter::of(style.image_rendering);
        let (image, region, tint) = (sprite.image.clone(), sprite.region, border_image::tint(style));
        let bounds = tile.bounds(c);
        if bounds.w <= 0.0 || bounds.h <= 0.0 {
            return;
        }
        // Along the content edge of a box with shaped corners, it's clipped to it.
        let shaped = Shaped::of(style, shape);
        let content = match &shaped {
            Some(s) => {
                self.cmds.push(s.clip(c));
                RRect::new(c, [0.0; 4])
            }
            None => content,
        };
        let close = shaped.map(|_| Cmd::PopClip);
        if let Some(picture) = &sprite.picture {
            picture.draw(tile, content, &mut self.cmds);
            self.cmds.extend(close);
            return;
        }
        self.cmds.push(Cmd::Image {
            image,
            region,
            tint,
            tile,
            shape: content,
            filter,
            joins: [false; 4],
        });
        self.cmds.extend(close);
    }

    /// A `lottie` element's animation, at the media's time, fitted into its content box and centered. It plays
    /// once and holds its last frame, or loops with a `loop` attribute.
    pub(crate) fn lottie_content(&mut self, b: &BoxLayout, style: &ComputedStyle) {
        let Some((
            anim,
            LottieFit {
                frame,
                to_page,
                frame_rect,
            },
        )) = self.lottie_fit(b, style)
        else {
            return;
        };
        self.cmds.push(Cmd::PushClip(RRect::new(frame_rect, [0.0; 4])));
        anim.draw_with(frame, &to_page, &mut self.cmds, &mut self.lottie);
        self.cmds.push(Cmd::PopClip);
    }

    /// Where [`Builder::lottie_redraw`] can draw box `b`'s animation over `was`, what it drew in its content
    /// box, if it can: an animation drawn in as many commands as before, none of them glyphs.
    pub(crate) fn lottie_fits(&mut self, b: &BoxLayout, style: &ComputedStyle, was: &[Cmd]) -> Option<LottieFit> {
        let (anim, fit) = self.lottie_fit(b, style)?;
        let [Cmd::PushClip(_), inner @ .., Cmd::PopClip] = was else {
            return None;
        };
        let fits = !inner.iter().any(|c| matches!(c, Cmd::Glyphs { .. }))
            && anim.drawn_len(fit.frame, &fit.to_page, &mut self.lottie) == inner.len();
        fits.then_some(fit)
    }

    /// Draws the animation of `node`'s box over `into`, what it drew in its content box, as [`Builder::lottie_content`]
    /// draws it, where [`Builder::lottie_fits`] says it can, calling `changed` with the index in `into` of each
    /// command that changed; returns false, changing nothing, when it can't.
    pub(crate) fn lottie_redraw(
        &mut self,
        node: NodeId,
        fit: &LottieFit,
        into: &mut [Cmd],
        mut changed: impl FnMut(usize),
    ) -> bool {
        let Some(Playing { animation: anim, .. }) = self.media.playing.get(&node) else {
            return false;
        };
        let LottieFit {
            frame,
            to_page,
            frame_rect,
        } = *fit;
        let n = into.len();
        if n < 2
            || !anim.draw_in_place(frame, &to_page, &mut into[1..n - 1], &mut self.lottie, |k| {
                changed(k + 1)
            })
        {
            return false;
        }
        let clip = RRect::new(frame_rect, [0.0; 4]);
        if !matches!(&into[0], Cmd::PushClip(was) if *was == clip) {
            into[0] = Cmd::PushClip(clip);
            changed(0);
        }
        true
    }

    /// A `lottie` element's animation, and where it draws, if it does.
    pub(crate) fn lottie_fit(
        &self,
        b: &BoxLayout,
        style: &ComputedStyle,
    ) -> Option<(&'a lottie::Animation, LottieFit)> {
        if style.visibility != Visibility::Visible {
            return None;
        }
        let Playing {
            animation: anim,
            repeat,
            playback,
        } = self.media.playing.get(&b.node)?;
        let content = b.rect.inset(b.border).inset(b.padding);
        if content.w <= 0.0 || content.h <= 0.0 {
            return None;
        }
        let s = (content.w / anim.width).min(content.h / anim.height);
        let to_page = [
            s,
            0.0,
            0.0,
            s,
            content.x + (content.w - anim.width * s) / 2.0,
            content.y + (content.h - anim.height * s) / 2.0,
        ];
        let frame = playback.frame(anim, self.media.time, *repeat);
        // The composition's frame clips it, as a web player's does; it also bounds what a mask draws into.
        let frame_rect = Rect {
            x: to_page[4],
            y: to_page[5],
            w: anim.width * s,
            h: anim.height * s,
        };
        let fit = LottieFit {
            frame,
            to_page,
            frame_rect,
        };
        Some((anim, fit))
    }

    /// A broken box has one background positioning area and one border. Slice that
    /// decoration into columns so a gradient continues and only the ends have caps. What it draws outside its border box,
    /// its shadows, is cut off where the box is cut and nowhere else.
    fn column_decor(&mut self, b: &BoxLayout, style: &ComputedStyle, rest: impl Iterator<Item = Rect> + Clone) {
        let ctx = self.ctx(style);
        let first = Rect::new(0.0, 0.0, b.rect.w, b.rect.h);
        let height = first.h + rest.clone().map(|r| r.h).sum::<f32>();
        // A square-cornered solid fill takes one command per piece, with no clip.
        let corners = radii(style, Rect::new(0.0, 0.0, first.w, height), &ctx);
        let solid = b.border == [0.0; 4] && corners == [0.0; 4] && plain::plain_box(style) && !self.has_tracks(b.node);
        let moving = self.track(b.node, Animatable::BoxShadow);
        let out = moving.map_or(0.0, |k| shadow::reach(&self.media.tracks[k]));
        let out = self.ink_outset(b.node, style).max(out);
        let last = rest.clone().count();
        let mut consumed = 0.0;
        for (k, part) in std::iter::once(first).chain(rest).enumerate() {
            let clip = Rect::new(b.rect.x + part.x, b.rect.y + part.y, part.w, part.h);
            if solid {
                if let Some(color) = self.bg_fill(b.node, style) {
                    self.cmds.push(Cmd::Fill {
                        joins: [false; 4],
                        shape: RRect::new(clip, corners),
                        paint: Paint::Solid(color),
                    });
                }
                continue;
            }
            let rect = Rect::new(clip.x, clip.y - consumed, clip.w, height);
            let shape = RRect::new(rect, corners);
            if let Some(backdrop) = self.box_backdrop(b.node, style, clip) {
                self.cmds.push(Cmd::PushClip(RRect::new(clip, [0.0; 4])));
                self.backdrop_in(style, shape, backdrop);
                self.cmds.push(Cmd::PopClip);
            }
            let (top, bottom) = (if k == 0 { out } else { 0.0 }, if k == last { out } else { 0.0 });
            let clip = Rect::new(clip.x - out, clip.y - top, clip.w + 2.0 * out, clip.h + top + bottom);
            self.cmds.push(Cmd::PushClip(RRect::new(clip, [0.0; 4])));
            self.decorate_shaped(b.node, style, &ctx, shape, b.border, &BgEdges::of(b));
            self.cmds.push(Cmd::PopClip);
            consumed += part.h;
        }
    }

    /// What's under a border box `shape`, filtered (`backdrop`) and cut to its shape, under all it draws.
    fn backdrop_in(&mut self, style: &ComputedStyle, shape: RRect, backdrop: Cmd) {
        let clip = match Shaped::of(style, shape) {
            Some(shaped) => shaped.clip(shape.rect),
            None => Cmd::PushClip(shape),
        };
        self.cmds.extend([clip, backdrop, Cmd::PopClip]);
    }

    /// A box's shadows, background and border, if it's visible, and a canvas's host slot. Returns whether its
    /// border lays its color under the edges of children that touch it ([`Builder::seam_underlays`]), and how
    /// many leading commands follow the box's corner radii (excluding border images and seam underlays).
    pub(crate) fn box_decor(&mut self, b: &BoxLayout, style: &ComputedStyle) -> (bool, usize) {
        let mut seamed = false;
        let start = self.cmds.len();
        let mut radius_end = start;
        if self.canvas.root == Some(b.node) {
            self.canvas_within(b, style);
            let drawn = self.cmds.len() - start;
            // None of its commands follow the corner radii then, as those that do come first.
            let by = std::mem::take(&mut self.canvas.root);
            let (seamed, _) = self.box_decor(b, style);
            self.canvas.root = by;
            return (seamed, if drawn > 0 { 0 } else { self.cmds.len() - start });
        }
        if style.visibility == Visibility::Visible {
            // Most boxes (a paragraph, a row) draw none of it: told apart before their shape is worked out.
            if self.bare(b, style) {
                return (false, 0);
            }
            if let Some(mark) = self.table_mark(b.node) {
                return (false, self.table_decor(b, style, mark));
            }
            let layout = self.layout;
            if layout.has_continuations()
                && let Some(i) = layout.box_index(b.node)
            {
                let rest = layout.continuations(i);
                if rest.clone().next().is_some() {
                    self.column_decor(b, style, rest);
                    return (false, 0);
                }
            }
            let ctx = self.ctx(style);
            let shape = RRect::new(b.rect, radii(style, b.rect, &ctx));
            if let Some(backdrop) = self.box_backdrop(b.node, style, b.rect) {
                self.backdrop_in(style, shape, backdrop);
            }
            let (end, shaped) = self.decorate_shaped(b.node, style, &ctx, shape, b.border, &BgEdges::of(b));
            radius_end = end;
            seamed = !shaped && self.seam_underlays(b, style, shape);
            if self.canvas_tag.is_some() && self.tree.element(b.node).map(|e| e.tag) == self.canvas_tag {
                // The host draws in the content box, rounded as the padding edge's corners continue inward.
                let content = shape.inset(b.border).inset(b.padding);
                if content.rect.w > 0.0 && content.rect.h > 0.0 {
                    self.cmds.push(Cmd::Host {
                        node: b.node,
                        shape: content,
                    });
                }
            }
        }
        (seamed, radius_end - start)
    }

    /// Whether a visible box draws no decor at all: [`plain`], with no transition that may draw it, and not a
    /// canvas (whose host slot is in its decor).
    #[inline(always)]
    pub(crate) fn bare(&self, b: &BoxLayout, style: &ComputedStyle) -> bool {
        plain(style, b.border)
            && !self.has_tracks(b.node)
            && self.canvas.root != Some(b.node)
            && (self.canvas_tag.is_none() || self.tree.element(b.node).map(|e| e.tag) != self.canvas_tag)
    }

    /// The color of the background box `node` fills, if it fills one: not when it's transparent (unless it's
    /// transitioning), nor when the canvas took it.
    #[inline]
    pub(crate) fn bg_fill(&self, node: NodeId, style: &ComputedStyle) -> Option<Color> {
        let bg = style.background_color.resolve(style.color);
        let bg_track = self.track(node, Animatable::BackgroundColor).is_some();
        ((!bg.is_transparent() || bg_track) && self.canvas.from != Some(node)).then_some(bg)
    }

    /// The colors of box `node`'s border sides, and whether they're transitioning (when a ring is drawn even
    /// where it's transparent now).
    #[inline]
    pub(crate) fn border_colors(&self, node: NodeId, style: &ComputedStyle) -> ([Color; 4], bool) {
        let colors = map4(style.border_color, |c| c.resolve(style.color));
        const COLORS: u128 = kinds(&Animatable::BORDER_COLORS);
        let moving = self.running.kinds & COLORS != 0 && self.tracks_any(node, &Animatable::BORDER_COLORS);
        (colors, moving)
    }

    /// The width and color of the ring an outline draws, if it draws one (see [`Builder::outline`]).
    #[inline]
    pub(crate) fn outline_ring(style: &ComputedStyle, ctx: &LengthCtx) -> Option<(f32, Color)> {
        if style.outline_style == BorderStyle::None {
            return None;
        }
        let width = style.whole_line(px(style.outline_width, ctx).max(0.0));
        let color = style.outline_color.resolve(style.color);
        (width > 0.0 && !color.is_transparent()).then_some((width, color))
    }

    /// A box's `PushFilter`, when its filter changes anything.
    pub(crate) fn box_filter(&self, node: NodeId, style: &ComputedStyle) -> Option<Cmd> {
        let animated = self.track(node, Animatable::Filter).is_some();
        if style.filter.is_empty() && !animated || !self.may_layer(node) {
            return None;
        }
        let steps = filter_steps(&style.filter, &self.ctx(style), style.color);
        (animated || !steps.is_empty()).then_some(Cmd::PushFilter(steps))
    }

    /// A box's `Backdrop` over `rect`, when its `backdrop-filter` changes anything.
    pub(crate) fn box_backdrop(&self, node: NodeId, style: &ComputedStyle, rect: Rect) -> Option<Cmd> {
        let animated = self.track(node, Animatable::BackdropFilter).is_some();
        if (style.backdrop_filter.is_empty() && !animated) || rect.w <= 0.0 || rect.h <= 0.0 {
            return None;
        }
        let steps = filter_steps(&style.backdrop_filter, &self.ctx(style), style.color);
        (animated || !steps.is_empty()).then_some(Cmd::Backdrop { rect, steps })
    }

    /// Whether box `node` draws nothing of its own however it's laid out: no background, border, shadow or
    /// outline, no clip path or mask, and no drawing (an svg's, a lottie's, a canvas) in its content box.
    /// `by_kind` is [`Builder::draws_by_kind`]'s answer for it.
    pub(crate) fn draws_nothing(&self, node: NodeId, style: &ComputedStyle, by_kind: bool) -> bool {
        if span_decorated(style)
            || self.canvas.root == Some(node)
            || style.effect.is_some()
            || !style.backdrop_filter.is_empty()
            || !matches!(style.clip_path, ClipPathValue::None)
            || style.mask_image.is_some()
        {
            return false;
        }
        if style.visibility != Visibility::Visible {
            // A hidden table still draws the borders of the cells in it that show.
            return self.table_mark(node).is_none();
        }
        #[cfg(feature = "math")]
        if let Some(i) = self.layout.box_index(node)
            && self.layout.math_marks(i).is_some()
        {
            return false;
        }
        !by_kind
            && self.table_mark(node).is_none()
            && !style.has_gap_rules()
            && (self.media.playing.is_empty() || !self.media.playing.contains_key(&node))
            && !self.media.shows_image(node, style)
            && (self.media.views.is_empty() || !self.media.views.contains_key(&node))
            && !self.has_tracks(node)
    }

    /// Whether `node`'s element is of a kind that draws in its content box: an svg or a canvas. (A lottie plays
    /// in any element.)
    /// How far outside its box element `style` may draw: its outline, its outer shadows, its text's shadows, its
    /// border image's outset.
    pub(crate) fn ink_outset(&self, node: NodeId, style: &ComputedStyle) -> f32 {
        let outline = style.outline_style != BorderStyle::None;
        let image = style
            .border_image
            .as_deref()
            .filter(|b| b.shows() || self.track(node, Animatable::BorderImageSource).is_some());
        if !outline && image.is_none() && style.box_shadow.is_empty() && style.text_shadow.is_empty() {
            return style.pixel();
        }
        let ctx = self.ctx(style);
        let mut out = if outline {
            (px(style.outline_offset, &ctx) + px(style.outline_width, &ctx).max(0.0)).max(0.0)
        } else {
            0.0
        };
        if let Some(bi) = image {
            let border = map4([0, 1, 2, 3], |k| style.border_px(k, &ctx));
            out = border_image::outsets(bi, border, &ctx).into_iter().fold(out, f32::max);
        }
        for s in style.box_shadow.iter().filter(|s| !s.inset) {
            let reach = px(s.x, &ctx).abs().max(px(s.y, &ctx).abs()) + px(s.blur, &ctx).max(0.0);
            out = out.max(reach + px(s.spread, &ctx).max(0.0));
        }
        for s in style.text_shadow.iter() {
            out = out.max(px(s.x, &ctx).abs().max(px(s.y, &ctx).abs()) + px(s.blur, &ctx).max(0.0));
        }
        out + style.pixel()
    }

    /// Where `item` and what it holds may draw, `[x0, y0, x1, y1]` on the page: `None` when that can't be told
    /// from the layout (something in it is transformed, transitions, or draws a drawing of its own unclipped).
    pub(crate) fn reach(&self, item: Item) -> Option<[f32; 4]> {
        let grow = |r: Rect, by: f32, into: &mut [f32; 4]| {
            *into = [
                into[0].min(r.x - by),
                into[1].min(r.y - by),
                into[2].max(r.x + r.w + by),
                into[3].max(r.y + r.h + by),
            ];
        };
        let mut out = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
        match item {
            Item::Text(t) => {
                let t = &self.layout.texts[t];
                if t.nodes().any(|n| self.text_shadow_track(n).is_some()) {
                    return None;
                }
                let p = &t.paragraph;
                let w = t.rect.w.max(t.align_width).max(p.content_width);
                let rect = Rect {
                    w,
                    h: t.rect.h.max(p.height),
                    ..t.rect
                };
                let by = t
                    .nodes()
                    .chain(t.content.spans.iter().map(|s| s.node))
                    .filter_map(|n| Some(self.ink_outset(n, self.styles.get(n)?)))
                    .fold(0.0, f32::max);
                grow(rect, by, &mut out);
            }
            Item::Box(i) => {
                let b = &self.layout.boxes[i];
                let Some(style) = self.styles.get(b.node) else {
                    return Some(out);
                };
                // A filter's reach is the sum of its steps' (see `filter_reach`): told apart, not here.
                if style.has_transform()
                    || !style.filter.is_empty()
                    || self.media.translated(b.node)
                    || self.has_tracks(b.node)
                {
                    return None;
                }
                let clips = style.clip_axes() == [true; 2] && self.clips(b, style);
                if !clips && self.draws_by_kind(b.node) {
                    return None;
                }
                let by = self.ink_outset(b.node, style).max(self.effect_reach(b.node, style));
                grow(b.rect, by, &mut out);
                if self.layout.has_continuations() {
                    for r in self.layout.continuations(i) {
                        grow(Rect::new(b.rect.x + r.x, b.rect.y + r.y, r.w, r.h), by, &mut out);
                    }
                }
                // What's clipped in the box doesn't clip these.
                if !clips {
                    for line in self.rule_lines(b.node, style) {
                        let r = line.rect;
                        grow(Rect::new(b.rect.x + r.x, b.rect.y + r.y, r.w, r.h), 0.0, &mut out);
                    }
                }
                if !clips {
                    for &child in self.layout.children(b) {
                        let r = self.reach(child)?;
                        out = [out[0].min(r[0]), out[1].min(r[1]), out[2].max(r[2]), out[3].max(r[3])];
                    }
                }
            }
        }
        Some(out)
    }

    /// [`Builder::reach`] from the top left of the padding box of the scroll container at box `i`.
    pub(crate) fn reach_in(&self, item: Item, i: usize) -> [f32; 4] {
        let p = self.layout.boxes[i].padding_box();
        self.reach(item)
            .map_or(ANYWHERE, |r| [r[0] - p.x, r[1] - p.y, r[2] - p.x, r[3] - p.y])
    }

    /// Adds the units of `children`, those of the scroll container at box `i` with window `w` at `rect`, and
    /// puts what's in each one not drawn in it. Each one's reach is the last build's when only scrolling
    /// changed since, the children the same.
    pub(crate) fn units(&mut self, i: usize, children: &[Item], w: u32, rect: [f32; 4]) {
        if self.units_moved(i, children.len(), w, rect) {
            return;
        }
        let layout = self.layout;
        let held = self.prev.as_ref().filter(|p| p.reaches_hold).and_then(|p| {
            let at = p.windows.binary_search_by_key(&(i as u32), |w| w.scroller).ok()?;
            let old = &p.windows[at];
            p.units.get(old.first as usize..(old.first + old.count) as usize)
        });
        let held = held.filter(|old| old.len() == children.len());
        // Built again for a scroll alone, the boxes and texts keep the units they were in (see [`rebuild`]): a
        // child is marked again unless it's drawn or culled as it was, in the unit it was.
        let carried = self.prev.as_ref().is_some_and(|p| p.reaches_hold);
        let first = self.index.as_ref().map_or(0, |index| index.units.len() as u32);
        let mut sorted = true;
        for (k, &child) in children.iter().enumerate() {
            let old = held.map(|old| old[k]).filter(|old| old.item == child);
            let reach = match old {
                Some(old) => old.reach,
                None => self.reach_in(child, i),
            };
            let drawn = into_window(reach, rect);
            let Some(index) = &mut self.index else { return };
            let u = index.units.len() as u32;
            sorted = sorted
                && index
                    .units
                    .last()
                    .is_none_or(|l| u == first || in_order(l.reach, reach));
            index.units.push(Unit {
                item: child,
                window: w,
                drawn,
                reach,
                cmds: Span::default(),
            });
            // A culled child's boxes and texts are all in its unit; a drawn one's are put in it as they're drawn,
            // from none (what isn't drawn, under `opacity: 0`, stays in none).
            match old {
                Some(old) if old.drawn == drawn && box_unit(index, child) == Some(u) => {}
                _ if carried || !drawn => mark_culled(layout, index, child, if drawn { NO_CMD } else { u }),
                _ => {}
            }
        }
        if let Some(index) = &mut self.index {
            let window = &mut index.windows[w as usize];
            window.sorted = sorted;
            if sorted {
                window.span = span_of(&index.units[first as usize..], rect);
            }
        }
    }

    /// [`Builder::units`] when the list is built again for a scroll alone and the window's children were sorted
    /// (see [`Window::sorted`]), numbered as they are now: their units are the last build's, moved over whole
    /// when they were all it had (or else copied), and only those in the span they had or have now are looked at.
    /// Returns false, doing nothing, otherwise.
    pub(crate) fn units_moved(&mut self, i: usize, count: usize, w: u32, rect: [f32; 4]) -> bool {
        let (Some(prev), Some(index)) = (&mut self.prev, &mut self.index) else {
            return false;
        };
        if !prev.reaches_hold {
            return false;
        }
        let Ok(at) = prev.windows.binary_search_by_key(&(i as u32), |w| w.scroller) else {
            return false;
        };
        let old = prev.windows[at];
        let first = index.units.len() as u32;
        if !old.sorted || old.count as usize != count || old.first != first || at as u32 != w {
            return false;
        }
        let units = old.first as usize..(old.first + old.count) as usize;
        if first == 0 && units.end == prev.units.len() {
            // The empty buffer kept for the next build's.
            std::mem::swap(&mut index.units, &mut prev.units);
        } else {
            index.units.extend_from_slice(&prev.units[units]);
        }
        let layout = self.layout;
        let looked = &index.units[first as usize..];
        let now = span_of(looked, rect);
        for k in old.span.0.min(now.0)..old.span.1.max(now.1) {
            let u = first + k;
            let unit = &mut index.units[u as usize];
            let drawn = into_window(unit.reach, rect);
            if drawn != unit.drawn {
                unit.drawn = drawn;
                let item = unit.item;
                mark_culled(layout, index, item, if drawn { NO_CMD } else { u });
            }
        }
        let window = &mut index.windows[w as usize];
        (window.sorted, window.span) = (true, now);
        true
    }

    /// Whether the scroll containers among `nodes`, and the containers' children that `nodes` and `texts` are
    /// in, draw the same children of them as the index says: the windows the same, and every child changed
    /// still reaching into its window.
    pub(crate) fn windows_hold(&self, index: &mut PaintIndex, nodes: &[NodeId], texts: &[usize]) -> bool {
        if std::mem::take(&mut index.reached) || index.windows.is_empty() {
            return true;
        }
        let mut units = std::mem::take(&mut index.changed_units);
        units.clear();
        let held = self.units_hold(index, nodes, texts, &mut units);
        index.changed_units = units;
        held
    }

    /// [`Builder::windows_hold`], collecting the units changed in `units`.
    pub(crate) fn units_hold(
        &self,
        index: &mut PaintIndex,
        nodes: &[NodeId],
        texts: &[usize],
        units: &mut Vec<u32>,
    ) -> bool {
        let layout = self.layout;
        // The nodes are mostly in order: their texts are found from where the last one's were.
        let mut texts_of = Sorted::default();
        for &node in nodes {
            if let Some(i) = layout.box_index(node) {
                units.extend(index.box_units.get(i).filter(|&&u| u != NO_CMD));
            }
            let at = texts_of.seek(&index.node_texts, node, |&(n, _)| n);
            let of = index.node_texts[at..].iter().take_while(|&&(n, _)| n == node);
            units.extend(
                of.filter_map(|&(_, t)| index.text_units.get(t as usize))
                    .filter(|&&u| u != NO_CMD),
            );
        }
        units.extend(
            texts
                .iter()
                .filter_map(|&t| index.text_units.get(t))
                .filter(|&&u| u != NO_CMD),
        );
        units.sort_unstable();
        units.dedup();
        // The units changed reach where they do now, kept for the windows' next moves.
        for &u in units.iter() {
            let unit = index.units[u as usize];
            let window = index.windows[unit.window as usize];
            let reach = self.reach_in(unit.item, window.scroller as usize);
            index.units[u as usize].reach = reach;
            // Out of order with the children beside it, its window's children are looked at one by one now.
            let (first, end) = (window.first, window.first + window.count);
            if window.sorted
                && (u > first && !in_order(index.units[u as usize - 1].reach, reach)
                    || u + 1 < end && !in_order(reach, index.units[u as usize + 1].reach))
            {
                index.windows[unit.window as usize].sorted = false;
            }
        }
        // A window that moved (scrolled into another chunk, or resized) holds when every child is drawn or not
        // as it was, and is the new one from then on.
        for &node in nodes {
            if let Some(i) = layout.box_index(node)
                && let Some(w) = index.window(i)
            {
                let rect = window_rect(layout, self.media, i);
                if index.windows[w].rect != rect {
                    if !index.window_holds(w, rect) {
                        return false;
                    }
                    index.move_window(w, rect);
                }
            }
        }
        units.iter().all(|&u| {
            let unit = index.units[u as usize];
            into_window(unit.reach, index.windows[unit.window as usize].rect) == unit.drawn
        })
    }

    pub(crate) fn draws_by_kind(&self, node: NodeId) -> bool {
        let tag = self.tree.element(node).map(|e| e.tag);
        tag.is_some() && (tag == self.svg_tag || tag == self.canvas_tag) || self.media.leaving.contains_key(&node)
    }

    /// The borders a table's cells share, a box's outline, if it's visible and has one, and then its effects.
    pub(crate) fn box_outline(&mut self, b: &BoxLayout, style: &ComputedStyle) {
        self.table_lines(b);
        if style.visibility == Visibility::Visible
            && style.outline_style != BorderStyle::None
            && self.outlined(b, style)
        {
            let ctx = self.ctx(style);
            self.outline(style, &ctx, self.decor_shape(b, style, &ctx));
        }
        if style.effect.is_some() && style.visibility == Visibility::Visible && !self.media.effects.is_empty() {
            let ctx = self.ctx(style);
            let shape = RRect::new(b.rect, radii(style, b.rect, &ctx));
            let names = style.effect.iter().flat_map(|n| n.iter());
            for name in names {
                if let Some(call) = self.effect_call(b.node, style, &ctx, name) {
                    self.cmds.push(Cmd::Effect {
                        node: b.node,
                        shape,
                        scale: 1.0,
                        call: Arc::new(call),
                    });
                }
            }
        }
    }

    /// Effect `name` as `node` draws it, if it's registered: each input from its custom property, or its default
    /// where that's unset or isn't one, and those transitioning on their way there.
    pub(crate) fn effect_call(
        &self,
        node: NodeId,
        style: &ComputedStyle,
        ctx: &LengthCtx,
        name: &str,
    ) -> Option<crate::fx::effect::Call> {
        let e = self.media.effects.get(name)?;
        let seed = crate::fx::effect::seed(node.index() as u32);
        let call = e.call(seed, |i, property| {
            self.media
                .effect_input(node, name, &e.params()[i].name)
                .or_else(|| e.params()[i].parse(style.custom_property(property)?, ctx, style.color))
        });
        if self.media.ramps.is_empty() {
            return Some(call);
        }
        let ramps = (0..e.params().len()).filter_map(|i| {
            if self.media.effect_input(node, name, &e.params()[i].name).is_some() {
                return None;
            }
            self.media
                .ramp(node, e.property(i))
                .map(|k| (i, self.media.ramps[k].ramp.clone()))
        });
        Some(call.ramped(ramps))
    }

    /// How far past its border box element `style` draws effects.
    pub(crate) fn effect_reach(&self, node: NodeId, style: &ComputedStyle) -> f32 {
        let Some(names) = &style.effect else { return 0.0 };
        if self.media.effects.is_empty() {
            return 0.0;
        }
        let ctx = self.ctx(style);
        names
            .iter()
            .filter_map(|n| self.effect_call(node, style, &ctx, n))
            .map(|c| c.reach)
            .fold(0.0, f32::max)
    }

    /// The outline around `shape` (a border box, or an inline element's line fragment): a ring outside it, its
    /// corners following the shape's.
    pub(crate) fn outline(&mut self, style: &ComputedStyle, ctx: &LengthCtx, shape: RRect) {
        let Some((width, color)) = Self::outline_ring(style, ctx) else {
            return;
        };
        let outer = shape.outset(style.whole_edge(px(style.outline_offset, ctx)) + width);
        let start = self.cmds.len();
        self.border(outer, [width; 4], [color; 4], [style.outline_style; 4], false);
        if let Some(shaped) = Shaped::of(style, shape) {
            self.reshape(start, &shaped);
        }
    }

    /// A border inside `shape`, of `widths`, `colors` and `styles` per side (top, right, bottom, left): one ring,
    /// and a second inside it where a side is double (thirds, with a gap) or a groove or ridge (halves shaded
    /// opposite ways). Nothing when no side shows, unless `always` (its colors are transitioning).
    pub(crate) fn border(
        &mut self,
        shape: RRect,
        widths: [f32; 4],
        colors: [Color; 4],
        styles: [BorderStyle; 4],
        always: bool,
    ) {
        border_cmds(&mut self.cmds, shape, widths, colors, styles, always);
    }

    /// Where an outer shadow of the box `shape`, whose background fills `fill`, isn't drawn. CSS has it be the box, but
    /// two layers cut along the same antialiased edge add up short of the whole pixel: a hard shadow the color of the
    /// border shows a light seam along it. So where the box's edge is opaque (a solid background, or a border that
    /// hides it, which has `fill` be smaller) the hole is smaller too, reaching under the edge's soft pixels.
    fn shadow_hole(&self, node: NodeId, style: &ComputedStyle, shape: RRect, fill: RRect) -> RRect {
        let opaque = self.bg_fill(node, style).is_some_and(|c| c.a >= 1.0);
        if opaque && self.track(node, Animatable::BackgroundColor).is_none() {
            shape.outset(-1.0)
        } else {
            fill
        }
    }

    /// The shape the inner shadows of the box `shape` are drawn in, whose background fills `fill`. Like a background, an
    /// inner shadow goes on a little way under a border that hides it, rather than end along the border's inner edge with
    /// the background showing between them. Not through the gap of a double one, nor where the corners it has to
    /// follow are worked out from the padding box: moving ones, and those of another shape.
    fn inner_shadow_shape(
        &self,
        node: NodeId,
        style: &ComputedStyle,
        border: [f32; 4],
        [shape, padding_shape, fill]: [RRect; 3],
    ) -> RRect {
        if fill.rect == shape.rect
            || style.border_style.contains(&BorderStyle::Double)
            || style.corner_shape.is_some()
            || self.tracks_any(node, &Animatable::RADII)
        {
            padding_shape
        } else {
            shape.inset(border.map(|w| w - (w / 2.0).min(1.0)))
        }
    }

    /// How far inside its border box the box's background is filled ([`fill_insets`]) under a border of `colors`
    /// ([`Builder::border_colors`]): `None`, to the edges, under a border whose colors are on their way to or from one
    /// that isn't opaque, or that's an image, which may let it show anywhere.
    #[inline]
    pub(crate) fn hidden_insets(
        &self,
        node: NodeId,
        style: &ComputedStyle,
        border: [f32; 4],
        (colors, moving): ([Color; 4], bool),
    ) -> Option<[f32; 4]> {
        if style.border_image.is_some() || self.track(node, Animatable::BorderImageSource).is_some() {
            return None;
        }
        let insets = fill_insets(border, colors, style.border_style)?;
        let opaque = |&p: &Animatable| self.track(node, p).is_none_or(|k| self.media.tracks[k].opaque());
        (!moving || Animatable::BORDER_COLORS.iter().all(opaque)).then_some(insets)
    }

    /// Whether the box's border is solid, opaque, still and 2px wide or more all round, so what's drawn up to a pixel
    /// under any of its edges is hidden.
    pub(crate) fn ring_hides_fill(&self, node: NodeId, style: &ComputedStyle, border: [f32; 4]) -> bool {
        // Widths and styles first: most borders are thinner, and the colors look for transitions.
        if !(0..4).all(|k| border[k] >= 2.0 && style.border_style[k] == BorderStyle::Solid) {
            return false;
        }
        let (colors, moving) = self.border_colors(node, style);
        !moving && colors.iter().all(|c| c.a >= 1.0)
    }

    /// Shadows, background and border of one box (or one line fragment of an inline element), whose border box
    /// is `shape`, border widths `border` and padding and glyphs `edges`.
    /// Returns where commands following its corner radii end; border images keep their own corners.
    pub(crate) fn decorate(
        &mut self,
        node: NodeId,
        style: &ComputedStyle,
        ctx: &LengthCtx,
        shape: RRect,
        border: [f32; 4],
        edges: &BgEdges,
    ) -> usize {
        let padding_shape = if border == [0.0; 4] { shape } else { shape.inset(border) };
        let border = if edges.bordered { border } else { [0.0; 4] };
        let current = style.color;
        let colors = (border != [0.0; 4]).then(|| self.border_colors(node, style));
        let insets = colors.and_then(|c| self.hidden_insets(node, style, border, c));
        let fill = insets.map_or(shape, |s| shape.inset(s));
        let shadow_track = self.track(node, Animatable::BoxShadow);
        if let Some(k) = shadow_track {
            let hole = self.shadow_hole(node, style, shape, fill);
            shadow::animated_shadows(&mut self.cmds, &self.media.tracks[k], shape, hole, false);
        }
        // The first shadow is on top, so they paint last to first.
        for s in style
            .box_shadow
            .iter()
            .rev()
            .filter(|s| !s.inset && shadow_track.is_none())
        {
            let color = s.color.resolve(current);
            if color.is_transparent() {
                continue;
            }
            let (x, y) = (px(s.x, ctx), px(s.y, ctx));
            let spread = px(s.spread, ctx);
            self.cmds.push(Cmd::Shadow {
                shape: shape.outset(spread).translate(x, y),
                color,
                sigma: px(s.blur, ctx).max(0.0) / 2.0,
                clip_out: self.shadow_hole(node, style, shape, fill),
            });
        }
        // Where each layer is placed and shows, and how it mixes (background.rs).
        if let Some(index) = &mut self.index {
            note(index, self.tree, self.styles, self.layout, node, style);
        }
        let own = self.canvas.from != Some(node);
        let now = self.images_now(node).filter(|_| own);
        let count = match &now {
            Some(now) => now.layers().len(),
            None => style.background_image.as_ref().map_or(1, |l| l.len()),
        };
        let mut plan = self.bg_plan(node, style, shape, padding_shape, edges, count.max(1));
        let bg = self.bg_fill(node, style);
        if bg.is_some() || now.is_some() || own && style.background_image.is_some() {
            self.bg_open(&mut plan, node);
        }
        if let Some(bg) = bg {
            self.bg_layer(&mut plan, node, None);
            self.cmds.push(Cmd::Fill {
                joins: [false; 4],
                shape: plan.color_clip().unwrap_or(fill),
                paint: Paint::Solid(bg),
            });
        }
        if own {
            self.bg_images(&mut plan, node, style, ctx, [shape, fill], now.as_deref());
        }
        self.bg_close(&mut plan, node);
        if let Some(k) = shadow_track {
            shadow::animated_shadows(
                &mut self.cmds,
                &self.media.tracks[k],
                padding_shape,
                padding_shape,
                true,
            );
        }
        for s in style
            .box_shadow
            .iter()
            .rev()
            .filter(|s| s.inset && shadow_track.is_none())
        {
            let color = s.color.resolve(current);
            if color.is_transparent() {
                continue;
            }
            let (x, y) = (px(s.x, ctx), px(s.y, ctx));
            let spread = px(s.spread, ctx);
            self.cmds.push(Cmd::InsetShadow {
                shape: self.inner_shadow_shape(node, style, border, [shape, padding_shape, fill]),
                hole: padding_shape.outset(-spread).translate(x, y),
                color,
                sigma: px(s.blur, ctx).max(0.0) / 2.0,
            });
        }
        let radius_end = self.cmds.len();
        if !edges.bordered {
            return radius_end;
        }
        if self.border_image(node, style, ctx, shape.rect, border) {
            return radius_end;
        }
        if let Some((colors, always)) = colors {
            self.border(shape, border, colors, style.border_style, always);
        }
        self.cmds.len()
    }
}

/// What [`Builder::border`] draws.
pub(crate) fn border_cmds(
    cmds: &mut Vec<Cmd>,
    shape: RRect,
    widths: [f32; 4],
    colors: [Color; 4],
    styles: [BorderStyle; 4],
    always: bool,
) {
    let [outer, inner] = rings(widths, colors, styles, always);
    if let Some((widths, colors)) = outer {
        cmds.push(Cmd::Border {
            outer: shape,
            widths,
            colors: Rgba8::pack4(colors),
            dash: map4(styles, |s| match s {
                BorderStyle::Dashed => Dash::Dashed,
                BorderStyle::Dotted => Dash::Dotted,
                _ => Dash::Solid,
            }),
            light: border_light(&colors),
        });
    }
    if let Some((inner, colors)) = inner {
        let inset = map4([0, 1, 2, 3], |i| match styles[i] {
            BorderStyle::Double => widths[i] * 2.0 / 3.0,
            BorderStyle::Groove | BorderStyle::Ridge => widths[i] / 2.0,
            _ => widths[i],
        });
        cmds.push(Cmd::Border {
            outer: shape.inset(inset),
            widths: inner,
            colors: Rgba8::pack4(colors),
            dash: [Dash::Solid; 4],
            light: border_light(&colors),
        });
    }
}

/// Whether a box with style `style` and `border` widths draws no shadow, background, border, border image or
/// backdrop filter (with no transition running, which may draw a background or border that's transparent now).
#[inline]
pub(crate) fn plain(style: &ComputedStyle, border: [f32; 4]) -> bool {
    style.box_shadow.is_empty()
        && style.background_image.is_none()
        && style.border_image.is_none()
        && style.backdrop_filter.is_empty()
        && !border.iter().any(|&w| w > 0.0)
        && style.background_color.resolve(style.color).is_transparent()
}
