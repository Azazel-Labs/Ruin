//! What masks a box or an svg's element: its `mask-image` layers, each a gradient or a picture placed as a
//! background's is, or an svg `mask` element, joined as `mask-composite` says.
//!
//! One layer is drawn as it is between [`Cmd::PushMask`] and [`Cmd::MaskContent`], and masks by its alpha or its
//! luminance. Several come to one mask by their alphas, made of masks in masks, so a renderer needs nothing for it: a
//! layer over the ones under it (`add`), the layer masked by the others (`intersect`) or by what they leave
//! (`subtract`), and for `exclude`, both in white under the blend mode of that name, which leaves one color minus the
//! other where they meet: its luminance is how much just one of them covers.

use std::sync::Arc;

use super::background::MaskPlace;
use super::corners::Shaped;
use super::vector::Transform;
use super::*;
use crate::style::computed::{MaskBox, MaskComposite, MaskImage, MaskLayer, MaskMode};
use crate::style::transition::AnimatedValue;
use crate::style::transition::image::{LayerImage, SoleImage};
use crate::style::values::Color;

/// How far past its box a `mask-clip: no-clip` mask reaches.
const NO_CLIP: f32 = 1.0e5;

/// What a mask's layers are placed in.
pub(crate) struct MaskSpace {
    /// The border or stroke box, the padding box, the content or fill box, and an svg's viewport, each as rounded as the
    /// border's corners are there.
    pub(crate) boxes: [RRect; 4],
    /// The corners, when any isn't round.
    pub(crate) shaped: Option<Shaped>,
    /// The `svg` whose `mask` elements it can name, or the page.
    pub(crate) root: NodeId,
    /// From the element's user space, which its svg masks are in, to what's drawn in.
    pub(crate) user: Transform,
    pub(crate) bbox: Option<[f32; 4]>,
    pub(crate) basis: [f32; 2],
    pub(crate) depth: u32,
    /// It's an svg's element: the boxes are in its user space too.
    pub(crate) svg: bool,
}

/// One layer's image.
#[derive(Clone, Copy)]
pub(crate) enum LayerDrawn<'a> {
    Nothing,
    /// The svg `mask` element with that id.
    Element(&'a str),
    Still(&'a BgImage),
    /// One that animates: one image, or several faded across.
    Moving(&'a [LayerImage]),
}

/// A mask's layers: the style's, or those of now where they animate.
struct Layers<'a> {
    now: Option<&'a SoleImage>,
    style: &'a ComputedStyle,
}

impl<'a> Layers<'a> {
    fn len(&self) -> usize {
        match self.now {
            Some(SoleImage::None) => 0,
            Some(SoleImage::Masks(l)) => l.len(),
            Some(SoleImage::Image(v)) => v.layers().len(),
            None => self.style.mask_image.as_ref().map_or(0, |l| l.len()),
        }
    }

    fn get(&self, k: usize) -> LayerDrawn<'a> {
        let still = |l: &'a [MaskImage]| match l.get(k) {
            Some(MaskImage::Element(id)) => LayerDrawn::Element(id),
            Some(MaskImage::Image(i)) => LayerDrawn::Still(i),
            Some(MaskImage::None) | None => LayerDrawn::Nothing,
        };
        match self.now {
            Some(SoleImage::None) => LayerDrawn::Nothing,
            Some(SoleImage::Masks(l)) => still(l),
            Some(SoleImage::Image(v)) => v.layers().get(k).map_or(LayerDrawn::Nothing, |l| LayerDrawn::Moving(l)),
            None => still(self.style.mask_image.as_deref().unwrap_or(&[])),
        }
    }
}

impl MaskSpace {
    fn area(&self, which: MaskBox) -> Rect {
        self.cut(which).rect
    }

    /// What `mask-clip` cuts a layer to.
    fn cut(&self, which: MaskBox) -> RRect {
        let [border, padding, content, view] = self.boxes;
        match which {
            MaskBox::Border | MaskBox::Stroke => border,
            MaskBox::Padding => padding,
            MaskBox::Content | MaskBox::Fill => content,
            MaskBox::View => view,
            // As far as it can draw, which is past anything on the page.
            MaskBox::NoClip => RRect::new(further(border.rect, NO_CLIP), [0.0; 4]),
        }
    }
}

/// `mask-mode` as whether it's the luminance, `None` where the image says.
fn by_luminance(mode: MaskMode) -> Option<bool> {
    match mode {
        MaskMode::MatchSource => None,
        MaskMode::Alpha => Some(false),
        MaskMode::Luminance => Some(true),
    }
}

fn push_mask(luminance: bool, inverted: bool) -> Cmd {
    Cmd::PushMask { luminance, inverted }
}

/// `r` and `by` more all round.
fn further(r: Rect, by: f32) -> Rect {
    Rect::new(r.x - by, r.y - by, r.w + 2.0 * by, r.h + 2.0 * by)
}

fn around(a: Rect, b: Rect) -> Rect {
    let (x, y) = (a.x.min(b.x), a.y.min(b.y));
    Rect::new(x, y, a.right().max(b.right()) - x, a.bottom().max(b.bottom()) - y)
}

/// What every layer of one mask is drawn with.
struct Masking<'a> {
    node: NodeId,
    style: &'a ComputedStyle,
    ctx: LengthCtx,
    space: &'a MaskSpace,
    layers: Layers<'a>,
    moved: Moved,
    /// What several layers are joined in.
    all: Rect,
}

impl Masking<'_> {
    fn placed(&self, k: usize) -> MaskLayer {
        self.style.mask_layer(k)
    }
}

impl Builder<'_> {
    /// Box `node`'s `mask-image` at the clock's time, when it animates.
    fn mask_now(&self, node: NodeId) -> Option<Arc<SoleImage>> {
        let k = self.track(node, Animatable::MaskImage)?;
        match self.media.tracks[k].at(self.media.time) {
            AnimatedValue::SoleImage(v) => Some(v),
            _ => None,
        }
    }

    /// Whether `node`, styled `style`, has a mask, or is on its way to or from one.
    pub(crate) fn may_mask(&self, node: NodeId, style: &ComputedStyle) -> bool {
        (style.mask_image.is_some() || self.track(node, Animatable::MaskImage).is_some()) && self.may_layer(node)
    }

    /// Opens a box's `mask`, if it has one: see [`Self::open_mask`]. An svg `mask`'s user space is the border box's, in
    /// pixels from its corner, as a clip path's is. An element with a CSS box has no svg boxes: its `fill-box` is its
    /// content box, and the others its border box.
    pub(crate) fn box_mask(&mut self, b: &BoxLayout, style: &ComputedStyle) -> bool {
        if !self.may_mask(b.node, style) {
            return false;
        }
        let r = b.rect;
        let border = RRect::new(r, radii(style, r, &self.ctx(style)));
        let padding = border.inset(b.border);
        let space = MaskSpace {
            boxes: [border, padding, padding.inset(b.padding), border],
            shaped: Shaped::of(style, border),
            root: self.tree.root(),
            user: [1.0, 0.0, 0.0, 1.0, r.x, r.y],
            bbox: Some([0.0, 0.0, r.w, r.h]),
            basis: [r.w, r.h],
            depth: 0,
            svg: false,
        };
        self.open_mask(b.node, style, &space)
    }

    /// Opens the mask of `node`, whose layers are placed in `space`: a clip to where it masks, [`Cmd::PushMask`], what
    /// masks and [`Cmd::MaskContent`]. False where it has none. A layer whose image is missing or isn't loaded yet has
    /// nothing in it, so on its own it hides all it masks; an svg's element is drawn unmasked then.
    pub(crate) fn open_mask(&mut self, node: NodeId, style: &ComputedStyle, space: &MaskSpace) -> bool {
        let now = self.mask_now(node);
        let layers = Layers {
            now: now.as_deref(),
            style,
        };
        let count = layers.len();
        if count == 0 {
            return false;
        }
        let m = Masking {
            node,
            style,
            ctx: self.ctx(style),
            space,
            layers,
            moved: self.mask_moved(node),
            all: Rect::default(),
        };
        if count > 1 {
            self.joined_mask(m, count);
            return true;
        }
        let (layer, drawn) = (m.placed(0), m.layers.get(0));
        match drawn {
            LayerDrawn::Element(_) if self.mask_element(&m, 0) => return true,
            LayerDrawn::Element(_) if space.svg => return false,
            LayerDrawn::Still(image) if space.svg && !self.mask_loaded(image, style) => return false,
            _ => {}
        }
        // Square, as the layer itself is drawn with the corners.
        self.mask_clip(space, space.area(layer.clip));
        self.cmds.push(push_mask(by_luminance(layer.mode) == Some(true), false));
        self.mask_drawn(&m, 0);
        self.cmds.push(Cmd::MaskContent);
        true
    }

    /// Whether a mask's image has something to draw.
    fn mask_loaded(&self, image: &BgImage, style: &ComputedStyle) -> bool {
        match image {
            BgImage::Gradient(_) => true,
            image => {
                (image.picture()).is_some_and(|(src, _)| self.media.sprite(src, style.image_orientation).is_some())
            }
        }
    }

    /// Opens a mask of `count` layers, two or more, joined from the last up.
    fn joined_mask(&mut self, mut m: Masking<'_>, count: usize) {
        let reach = |b: &mut Self, k: usize| match m.layers.get(k) {
            LayerDrawn::Nothing => None,
            LayerDrawn::Element(id) => b.svg_mask_region(m.space, id),
            _ => Some(m.space.area(m.placed(k).clip)),
        };
        let all = (0..count).filter_map(|k| reach(self, k)).reduce(around);
        // A pixel more all round: what's in it ends at its own edge.
        m.all = all.map_or(Rect::default(), |r| further(r, 1.0));
        self.mask_clip(m.space, m.all);
        self.cmds.push(push_mask(false, false));
        // Each layer opens what the ones under it are drawn in, down to the last, which is drawn, then each closes it on
        // the way up.
        let how = |k: usize| m.placed(k).composite;
        for k in 0..count - 1 {
            match how(k) {
                MaskComposite::Add => {}
                MaskComposite::Intersect => self.cmds.push(push_mask(false, false)),
                MaskComposite::Subtract => self.cmds.push(push_mask(false, true)),
                MaskComposite::Exclude => self.cmds.extend([push_mask(true, false), push_mask(false, false)]),
            }
        }
        self.mask_alpha(&m, count - 1);
        for k in (0..count - 1).rev() {
            match how(k) {
                MaskComposite::Add => self.mask_alpha(&m, k),
                MaskComposite::Intersect | MaskComposite::Subtract => {
                    self.cmds.push(Cmd::MaskContent);
                    self.mask_alpha(&m, k);
                    self.cmds.push(Cmd::PopMask);
                }
                MaskComposite::Exclude => {
                    self.mask_white(&m);
                    self.cmds.push(Cmd::PushLayer {
                        opacity: 1.0,
                        blend: BlendMode::Exclusion,
                    });
                    self.cmds.push(push_mask(false, false));
                    self.mask_alpha(&m, k);
                    self.mask_white(&m);
                    self.cmds.push(Cmd::PopLayer);
                    self.mask_white(&m);
                }
            }
        }
        self.cmds.push(Cmd::MaskContent);
    }

    /// Ends a mask's drawing with white behind it, which leaves white as opaque as the mask says.
    fn mask_white(&mut self, m: &Masking<'_>) {
        self.cmds.push(Cmd::MaskContent);
        self.in_space(m.space, |b| {
            b.cmds.push(Cmd::Fill {
                joins: [false; 4],
                shape: RRect::new(m.all, [0.0; 4]),
                paint: Paint::Solid(Color::WHITE),
            });
        });
        self.cmds.push(Cmd::PopMask);
    }

    /// Draws layer `k` as opaque as it masks.
    fn mask_alpha(&mut self, m: &Masking<'_>, k: usize) {
        let layer = m.placed(k);
        match m.layers.get(k) {
            LayerDrawn::Nothing => {}
            LayerDrawn::Element(_) => {
                if self.mask_element(m, k) {
                    // `mask_white` starts with the end of the mask's own drawing, which is there already.
                    self.cmds.pop();
                    self.mask_white(m);
                    self.cmds.push(Cmd::PopClip);
                }
            }
            _ => {
                let luminance = by_luminance(layer.mode) == Some(true);
                if luminance {
                    self.cmds.push(push_mask(true, false));
                }
                self.mask_drawn(m, k);
                if luminance {
                    self.mask_white(m);
                }
            }
        }
    }

    /// Opens the svg `mask` that layer `k` names: false where there's no such mask.
    fn mask_element(&mut self, m: &Masking<'_>, k: usize) -> bool {
        let LayerDrawn::Element(id) = m.layers.get(k) else {
            return false;
        };
        if !m.space.svg {
            self.note_reader(m.node);
        }
        let s = m.space;
        let luminance = by_luminance(m.placed(k).mode);
        self.svg_mask(s.root, id, s.user, s.bbox, s.basis, luminance, s.depth)
    }

    /// Draws layer `k`'s image, cut to its box.
    fn mask_drawn(&mut self, m: &Masking<'_>, k: usize) {
        let layer = m.placed(k);
        let mut cut = m.space.cut(layer.clip);
        let shaped = m.space.shaped.filter(|_| layer.clip != MaskBox::NoClip);
        if let Some(s) = shaped {
            self.cmds.push(s.clip(cut.rect));
            cut.radii = [0.0; 4];
        }
        let area = m.space.area(layer.origin);
        let place = MaskPlace {
            style: m.style,
            ctx: &m.ctx,
            area,
            tiling: Tiling::of_mask(&layer, k, &m.moved, area),
            cut,
            endless: layer.clip == MaskBox::NoClip,
        };
        let drawn = m.layers.get(k);
        self.in_space(m.space, |b| b.mask_image(place, drawn));
        if shaped.is_some() {
            self.cmds.push(Cmd::PopClip);
        }
    }

    /// The clip to `r`, where it masks.
    fn mask_clip(&mut self, space: &MaskSpace, r: Rect) {
        let shape = RRect::new(r, [0.0; 4]);
        self.cmds.push(match space.svg {
            false => Cmd::PushClip(shape),
            true => Cmd::PushClipPath(ClipPath {
                parts: Arc::from([ClipPart::exact(ExactShape::Rounded(shape), vector::FillRule::NonZero)]),
                transform: space.user,
            }),
        });
    }

    /// Draws `what` where `space`'s boxes are.
    fn in_space(&mut self, space: &MaskSpace, what: impl FnOnce(&mut Self)) {
        if space.svg {
            self.cmds.push(Cmd::PushTransform(space.user));
        }
        what(self);
        if space.svg {
            self.cmds.push(Cmd::PopTransform);
        }
    }

    /// Queues what a painted box's mask draws now. One whose region or drawing changed shape, or that came or went, is a
    /// rebuild.
    pub(crate) fn patch_mask(
        &mut self,
        list: &DisplayList,
        bc: &BoxCmds,
        b: &BoxLayout,
        style: &ComputedStyle,
        edits: &mut Vec<Edit>,
    ) -> Result<bool, Fallback> {
        let at = self.cmds.len();
        let masked = self.box_mask(b, style);
        match bc.mask() {
            None if !masked => {}
            Some(r) if masked && self.cmds.len() - at == r.len() && list.cmds.get(r.start) == self.cmds.get(at) => {
                edits.push(Edit::new(r.clone(), at));
            }
            _ => return Err(Fallback::MaskChanged),
        }
        Ok(masked)
    }
}
