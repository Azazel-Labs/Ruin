//! What a page draws from outside its markup: the clock, scroll offsets, offsets set from code, and the tracks that animate commands.

use super::*;
use crate::style::HighlightStyle;
use crate::style::transition::AnimatedValue;
use ruin_css::sort::Sort as _;

/// How far a host moves a box, as CSS's `translate` property with lengths and percentages: pixels, plus shares of
/// the box's own width and height. Painted alone, with nothing restyled or laid out (see
/// `Document::set_offset`): a slider's fill moved by a percentage of itself, say.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Translate {
    pub x: f32,
    pub y: f32,
    /// Percent of the box's width, added to `x`.
    pub x_percent: f32,
    /// Percent of the box's height, added to `y`.
    pub y_percent: f32,
}

impl Translate {
    /// A move of `x` by `y` pixels.
    pub const fn px(x: f32, y: f32) -> Translate {
        Translate {
            x,
            y,
            x_percent: 0.0,
            y_percent: 0.0,
        }
    }

    /// A move by `x` percent of the box's width and `y` percent of its height.
    pub const fn percent(x: f32, y: f32) -> Translate {
        Translate {
            x: 0.0,
            y: 0.0,
            x_percent: x,
            y_percent: y,
        }
    }

    /// The move in pixels, for a box `w` by `h`.
    #[inline]
    pub fn resolve(self, w: f32, h: f32) -> (f32, f32) {
        (self.x + self.x_percent * w / 100.0, self.y + self.y_percent * h / 100.0)
    }
}

/// What a page is drawn into.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DrawnIn {
    /// A picture of the page, seen head-on.
    Page,
    /// A 3D scene, straight into it ([`Media::in_world`]).
    World,
}

ruin_css::when!(DrawnIn: World else Page);

/// What a page draws that isn't in its markup: loaded Lottie animations by their `src`, the time they're
/// drawn at, how far its scroll containers are scrolled, and how far the host moved boxes.
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct Media {
    pub animations: FastMap<String, Arc<lottie::Animation>>,
    /// The `lottie` elements whose `src` is loaded, with what they play: what's drawn. Kept up to date with
    /// their attributes and `animations` by whoever changes those.
    pub playing: FastMap<NodeId, Playing>,
    /// The `img` elements whose `src` is loaded, with their image: what's drawn. Kept up to date with their
    /// attributes by whoever loads images.
    pub images: FastMap<NodeId, Sprite>,
    /// Loaded images by the address that names them: what an `img`'s `src` and a `background-image`'s `url()`
    /// name, without a fragment (see [`Media::sprite`]). Backgrounds whose image is missing draw nothing.
    pub sources: FastMap<String, Arc<image::Image>>,
    /// Loaded vector images (SVG files) by the address that names them, as `sources` has images.
    pub pictures: FastMap<String, Arc<Picture>>,
    /// The 3D views, by the element whose content box each draws in (see [`crate::paint::view3d`]).
    pub views: FastMap<NodeId, Arc<view3d::View3d>>,
    /// How many samples a pixel 3D views are drawn with unless a view says otherwise
    /// ([`view3d::View3d::set_samples`]); 0 for [`view3d::SAMPLES`].
    pub samples3d: u8,
    /// Whether the page is drawn straight into a 3D scene, where what a transform lifts off the page stands off it:
    /// one that's flat as the page alone shows it (`translateZ` seen head-on, which only scales) is then still drawn
    /// through its projection, which says how far off it is.
    pub in_world: bool,
    /// Which text is drawn from its letters' distance fields rather than from masks, and how fine the fields are.
    pub text_fields: TextFields,
    /// Seconds since the animations started.
    pub time: f64,
    /// Each scrolled scroll container's offset, `(x, y)`: how far its content is moved left and up. Those
    /// missing aren't scrolled.
    pub scroll: FastMap<NodeId, (f32, f32)>,
    /// How far each scroll container whose content overflows can be scrolled, `(x, y)`: what its scrollbars
    /// show (see [`scrollbars`]). Those missing have none. Kept up to date by whoever lays the page out.
    pub scroll_range: FastMap<NodeId, (f32, f32)>,
    /// How the scrollbars are drawn where they come and go, as the native style's do. `None` for those that always
    /// show.
    pub bars: Option<ScrollbarLook>,
    /// How much of the scrollbars that come and go shows, the vertical one's and the horizontal one's, by scroll
    /// container; by the root element for the page's own. Those missing don't show.
    pub bars_shown: FastMap<NodeId, [ScrollbarShown; 2]>,
    /// What the mice are over, or press, of the scrollbars that a page of the web's styles
    /// ([`ComputedStyle::web_bars`](crate::style::ComputedStyle::web_bars)).
    pub web_bars: Vec<WebBarUse>,
    /// The page's own scrollbar, where the host scrolls its view of the page and has Ruin draw one.
    pub page_bar: Option<PageBar>,
    /// Boxes the host moves, by a translate before their `transform` (see [`element_transform`]).
    pub translate: FastMap<NodeId, Translate>,
    /// Anchored boxes moved with the scroll containers their default anchors are in and they aren't (see
    /// docs/anchor.md), by how far, after the host's translate. Kept up to date by whoever lays the page out.
    pub follow: FastMap<NodeId, (f32, f32)>,
    /// Anchored boxes their `position-visibility` hides: nothing of them or in them is drawn or hit. Kept up to
    /// date by whoever lays the page out.
    pub hidden: crate::hash::FastSet<NodeId>,
    /// The looks the host draws itself: an element styled `appearance: host(<name>)` with one of these names is laid
    /// out and hit, and nothing of it or in it is drawn.
    pub looks: crate::hash::FastSet<Arc<str>>,
    /// The running transitions, in order of element and property, one at most for each: the renderers
    /// evaluate them, and paint keeps what they change drawn (a box fading in from `opacity: 0`, a background
    /// fading to transparent) while they run.
    pub tracks: Vec<Track>,
    /// The marked text (selected, found, misspelled), in order of text, and in each from the lowest to the topmost.
    /// Kept up to date with the layout and the styles by whoever keeps what's marked.
    pub highlights: Vec<Highlight>,
    /// The effects elements can name with `effect`, registered by the host.
    pub effects: crate::fx::effect::Effects,
    /// Host input overrides, local to each element. Values are validated against registered parameters.
    pub effect_inputs: FastMap<NodeId, Vec<EffectInput>>,
    /// The running transitions of effects' inputs, in order of element and custom property, one at most for
    /// each: an element's effect is drawn with them (see [`crate::fx::effect::Call::ramped`]).
    pub ramps: Vec<ParamRamp>,
    /// The running transitions of registered custom properties (`@property`), in order of element and name, one
    /// at most for each. They aren't drawn by the renderers: their values restyle their elements each update, so
    /// what reads them with `var()` follows.
    pub properties: Vec<crate::style::property::Track>,
    /// The running view transition, if there's one.
    pub view_transition: Option<Arc<ViewTransition>>,
    /// What was taken out of the page and is still on its way out, as it was drawn, by the box that shows it.
    pub leaving: FastMap<NodeId, Arc<Snapshot>>,
}

/// A host value that takes precedence over an effect's CSS input and its transition.
#[derive(Clone, Debug, PartialEq)]
pub struct EffectInput {
    pub effect: Arc<str>,
    pub param: Arc<str>,
    pub value: crate::fx::effect::Value,
}

/// A transition of an effect's input, for one element: the custom property it's read from, the value it's headed
/// to (what the property says now), and how it gets there.
#[derive(Clone, Debug, PartialEq)]
pub struct ParamRamp {
    pub node: NodeId,
    pub property: Arc<str>,
    pub to: crate::fx::effect::Value,
    pub ramp: crate::fx::effect::Ramp,
}

/// Text marked on the page (selected, found, misspelled): bytes of one of the layout's texts, and how they're drawn
/// over how the text is. Where highlights overlap, the later is on top.
#[derive(Clone, Debug, PartialEq)]
pub struct Highlight {
    /// The text, an index into the layout's texts.
    pub text: u32,
    /// The bytes marked.
    pub range: Range<u32>,
    pub style: HighlightStyle,
}

/// An image, or the region of one that an address's `#xywh=` fragment names: a sprite on a sheet. Drawn, it's as
/// big as its region, and nothing of the image outside it shows (blending doesn't reach past it either).
#[derive(Clone, Debug, PartialEq)]
pub struct Sprite {
    pub image: Arc<image::Image>,
    /// The region in the image's pixels: x, y, width, height, inside the image and not empty.
    pub region: [u32; 4],
    /// A vector image, drawn in place of `image` (an empty one, then), with `region` its natural size rounded
    /// to pixels.
    pub picture: Option<Arc<Picture>>,
}

impl Sprite {
    /// A vector image.
    pub fn picture(picture: Arc<Picture>) -> Sprite {
        static EMPTY: std::sync::OnceLock<Arc<image::Image>> = std::sync::OnceLock::new();
        let image = EMPTY.get_or_init(|| Arc::new(image::Image::from_rgba8(1, 1, vec![0; 4]).expect("a pixel")));
        let side = |v: f32| (v.round() as u32).max(1);
        Sprite {
            image: Arc::clone(image),
            region: [0, 0, side(picture.size.0), side(picture.size.1)],
            picture: Some(picture),
        }
    }

    /// Its natural size in CSS pixels: a picture's own, or its region's.
    pub fn natural_size(&self) -> (f32, f32) {
        match &self.picture {
            Some(p) => p.size,
            None => (self.region[2] as f32, self.region[3] as f32),
        }
    }

    /// What it says of its size, in its own pixels.
    pub fn natural(&self) -> NaturalSize {
        match &self.picture {
            Some(p) => p.natural,
            None => NaturalSize::of(self.region[2] as f32, self.region[3] as f32),
        }
    }

    /// Its natural size in CSS pixels where `room` stands in for what a picture doesn't give: see
    /// [`Picture::size_in`].
    pub fn natural_size_in(&self, room: (f32, f32)) -> Option<(f32, f32)> {
        match &self.picture {
            Some(p) => p.size_in(room),
            None => Some(self.natural_size()),
        }
    }

    /// [`Sprite::natural_size_in`] where the image has `density` of its own pixels for each CSS pixel.
    pub fn size_at(&self, density: f32, room: (f32, f32)) -> Option<(f32, f32)> {
        if density == 1.0 {
            return self.natural_size_in(room);
        }
        let (w, h) = self.natural_size_in((room.0 * density, room.1 * density))?;
        Some((w / density, h / density))
    }

    /// The sprite as `image-orientation` `o` shows it: as it is (its image turned upright, as decoded), or with
    /// `none`, the same region of its pixels in its image as the file stored them ([`crate::image::Image::as_encoded`]).
    pub fn oriented(self, o: ImageOrientation) -> Sprite {
        if o == ImageOrientation::FromImage || self.picture.is_some() || self.image.orientation() == 1 {
            return self;
        }
        Sprite {
            region: self.image.encoded_region(self.region),
            image: self.image.as_encoded(),
            picture: None,
        }
    }

    /// All of `image`.
    pub fn whole(image: Arc<image::Image>) -> Sprite {
        let (w, h) = image.size();
        Sprite {
            image,
            region: [0, 0, w, h],
            picture: None,
        }
    }

    /// The sprite that `src`'s fragment names in `image`: a media fragment's `xywh=x,y,w,h`, in pixels (or with
    /// `pixel:`) or in percent of the image (with `percent:`), cut to the image. All of it, without a fragment or
    /// with one that doesn't parse; `None` when the region is outside the image.
    pub fn of(image: Arc<image::Image>, src: &str) -> Option<Sprite> {
        let (w, h) = image.size();
        let whole = Sprite::whole(image);
        match src.split_once('#').and_then(|(_, f)| xywh(f, w, h)) {
            Some(r) => whole.part(r),
            None => Some(whole),
        }
    }

    /// How big it's drawn at its natural size: its region's size.
    #[inline]
    pub fn size(&self) -> (u32, u32) {
        (self.region[2], self.region[3])
    }

    /// Part of it: region `r` (x, y, width, height, from this one's corner) cut to this one; `None` when nothing's
    /// left.
    pub fn part(&self, r: [u32; 4]) -> Option<Sprite> {
        let [x, y, w, h] = self.region;
        let (x0, y0) = (r[0].min(w), r[1].min(h));
        let (x1, y1) = (r[0].saturating_add(r[2]).min(w), r[1].saturating_add(r[3]).min(h));
        (x1 > x0 && y1 > y0).then(|| Sprite {
            image: Arc::clone(&self.image),
            region: [x + x0, y + y0, x1 - x0, y1 - y0],
            picture: None,
        })
    }
}

/// A media fragment's `xywh` region in an image `w` by `h`, rounded to pixels, if `fragment` has one that parses.
fn xywh(fragment: &str, w: u32, h: u32) -> Option<[u32; 4]> {
    let value = fragment.split('&').find_map(|p| p.strip_prefix("xywh="))?;
    let (percent, value) = match value.split_once(':') {
        Some(("pixel", v)) => (false, v),
        Some(("percent", v)) => (true, v),
        Some(_) => return None,
        None => (false, value),
    };
    let mut n = [0.0f32; 4];
    let mut parts = value.split(',');
    for v in &mut n {
        *v = parts.next()?.trim().parse().ok()?;
        if !(v.is_finite() && *v >= 0.0) {
            return None;
        }
    }
    if parts.next().is_some() {
        return None;
    }
    if percent {
        for (v, s) in n.iter_mut().zip([w, h, w, h]) {
            *v *= s as f32 / 100.0;
        }
    }
    Some(n.map(|v| v.round() as u32))
}

/// What a `lottie` element plays: its animation, whether it loops (its `loop` attribute isn't `false`), and how
/// (paused, at a speed, through a stretch of it; see `Document::pause_lottie`).
#[derive(Clone, Debug)]
pub struct Playing {
    pub animation: Arc<lottie::Animation>,
    pub repeat: lottie::Repeat,
    pub playback: lottie::Playback,
}

impl Media {
    /// The nearest text-shadow track inherited by this run, stopping at an explicit shadow declaration.
    pub(crate) fn text_shadow_track(&self, tree: &Tree, styles: &Styles, mut node: NodeId) -> Option<usize> {
        if !self.tracks.iter().any(|t| t.property == Animatable::TextShadow) {
            return None;
        }
        loop {
            if let Some(k) = self.track(node, Animatable::TextShadow) {
                return Some(k);
            }
            if styles.get(node)?.text_shadow_set {
                return None;
            }
            node = tree.node(node).parent()?;
        }
    }
    /// A host override for one parameter, if present.
    pub fn effect_input(&self, node: NodeId, effect: &str, param: &str) -> Option<crate::fx::effect::Value> {
        self.effect_inputs
            .get(&node)?
            .iter()
            .find(|v| &*v.effect == effect && &*v.param == param)
            .map(|v| v.value)
    }

    /// The sprite an address names: a loaded image's whole, or with a `#xywh=` fragment, the region of the image
    /// its address before the `#` names (an image loaded under the whole address, `#` and all, comes first); or
    /// a loaded picture; shown as `image-orientation` `o` says ([`Sprite::oriented`]).
    pub fn sprite(&self, src: &str, o: ImageOrientation) -> Option<Sprite> {
        self.upright_sprite(src).map(|s| s.oriented(o))
    }

    /// [`Media::sprite`] turned upright, as `image-orientation: from-image` shows it: what an `img` keeps in
    /// `images`, whatever its style.
    pub fn upright_sprite(&self, src: &str) -> Option<Sprite> {
        if let Some(image) = self.sources.get(src) {
            return Some(Sprite::whole(Arc::clone(image)));
        }
        if !self.pictures.is_empty()
            && let Some(picture) = (self.pictures.get(src)).or_else(|| self.pictures.get(src.split_once('#')?.0))
        {
            // A fragment names a view of an SVG, which isn't drawn apart: the whole is.
            return Some(Sprite::picture(Arc::clone(picture)));
        }
        let (base, _) = src.split_once('#')?;
        Sprite::of(Arc::clone(self.sources.get(base)?), src)
    }

    /// How far a scroll container is scrolled.
    #[inline]
    pub fn scroll_offset(&self, node: NodeId) -> (f32, f32) {
        self.scroll.get(&node).copied().unwrap_or_default()
    }

    /// How far a box `w` by `h` is moved, in pixels, if it is: by the host, with its anchor, and on its way to where
    /// it's laid out ([`Media::place`]).
    #[inline]
    pub fn translate(&self, node: NodeId, w: f32, h: f32) -> Option<(f32, f32)> {
        let host = self.translate.get(&node).map(|t| t.resolve(w, h));
        let follow = self.follow.get(&node).copied();
        let place = self.place(node).map(|[x, y, ..]| (x, y));
        [host, follow, place]
            .into_iter()
            .flatten()
            .reduce(|(x, y), (dx, dy)| (x + dx, y + dy))
    }

    /// Whether the host moves, hides or fills no box at all: [`Media::sets`] is false of every one.
    pub(crate) fn sets_none(&self) -> bool {
        self.translate.is_empty()
            && self.follow.is_empty()
            && self.hidden.is_empty()
            && self.images.is_empty()
            && self.playing.is_empty()
            && self.views.is_empty()
            && self.leaving.is_empty()
    }

    /// Whether the host moves box `node` or hides it, or it draws an image, an animation, a 3D view or what left the page.
    pub(crate) fn sets(&self, node: NodeId) -> bool {
        self.translated(node)
            || self.hides(node)
            || self.images.contains_key(&node)
            || self.playing.contains_key(&node)
            || self.views.contains_key(&node)
            || self.leaving.contains_key(&node)
    }

    /// Whether element `node`, styled `style`, shows an image in its content box: an `img`'s, or its `content`'s.
    #[inline]
    pub(crate) fn shows_image(&self, node: NodeId, style: &ComputedStyle) -> bool {
        style.content.replacement().is_some() || (!self.images.is_empty() && self.images.contains_key(&node))
    }

    /// Whether the host moves a box, or it follows its anchor, or is on its way to where it's laid out.
    #[inline]
    pub fn translated(&self, node: NodeId) -> bool {
        (!self.translate.is_empty() && self.translate.contains_key(&node))
            || (!self.follow.is_empty() && self.follow.contains_key(&node))
            || self.track(node, Animatable::Place).is_some()
    }

    /// Whether every box is where it's laid out, and as big, but for its style's own transform and what scrolled:
    /// [`Media::translated`] is false of every one, and none has a transform in transition.
    pub fn moves_none(&self) -> bool {
        let moves = |t: &Track| matches!(t.property, Animatable::Transform | Animatable::Place);
        self.translate.is_empty() && self.follow.is_empty() && !self.tracks.iter().any(moves)
    }

    /// How far from where it's laid out a box with a running transition of `-ruin-move` is drawn, across and down, and how
    /// much wider and taller than it's laid out.
    #[inline]
    pub fn place(&self, node: NodeId) -> Option<[f32; 4]> {
        match self.tracks[self.track(node, Animatable::Place)?].at(self.time) {
            AnimatedValue::Place(p) => Some(p),
            _ => None,
        }
    }

    /// The border box of `b` as big as it's drawn: on its way to the size it's laid out at ([`Media::place`]), the
    /// size it has now, at the least its borders. What it holds is as it's laid out.
    #[inline]
    pub fn drawn_size(&self, b: &BoxLayout) -> Rect {
        match self.place(b.node) {
            Some([_, _, w, h]) => Rect::new(
                b.rect.x,
                b.rect.y,
                (b.rect.w + w).max(b.border[1] + b.border[3]),
                (b.rect.h + h).max(b.border[0] + b.border[2]),
            ),
            None => b.rect,
        }
    }

    /// Whether `position-visibility` hides a box.
    #[inline]
    pub fn hides(&self, node: NodeId) -> bool {
        !self.hidden.is_empty() && self.hidden.contains(&node)
    }

    /// Whether the host draws a box with this style itself (see [`Media::looks`]).
    #[inline]
    pub fn host_draws(&self, style: &ComputedStyle) -> bool {
        !self.looks.is_empty() && style.look().is_some_and(|name| self.looks.contains(name))
    }

    /// Whether any transition of `node`'s is in `tracks`.
    #[inline]
    pub(crate) fn has_tracks(&self, node: NodeId) -> bool {
        let at = self.tracks.partition_point(|t| t.node < node);
        self.tracks.get(at).is_some_and(|t| t.node == node)
    }

    /// Where `node`'s transition of `p` is in `tracks`, if it has one running.
    #[inline]
    pub fn track(&self, node: NodeId, p: Animatable) -> Option<usize> {
        if self.tracks.is_empty() {
            return None;
        }
        self.tracks
            .binary_search_by(|t| (t.node, t.property).cmp(&(node, p)))
            .ok()
    }

    /// Where `node`'s transition of custom property `property` is in `ramps`, if it has one running.
    #[inline]
    pub fn ramp(&self, node: NodeId, property: &str) -> Option<usize> {
        if self.ramps.is_empty() {
            return None;
        }
        self.ramps
            .binary_search_by(|r| (r.node, &*r.property).cmp(&(node, property)))
            .ok()
    }

    /// Whether `node` has a transition running of a property it draws with. Layout properties' (sorted after the
    /// others) move its box, which layout takes in, and draw nothing of their own.
    #[inline]
    pub fn animates(&self, node: NodeId) -> bool {
        !self.tracks.is_empty() && {
            let at = self.tracks.partition_point(|t| t.node < node);
            self.tracks
                .get(at)
                .is_some_and(|t| t.node == node && !t.property.is_layout())
        }
    }

    /// Fill inherits its own animation until explicitly set; currentColor follows this element's color.
    pub(crate) fn text_fill_track(&self, tree: &Tree, styles: &Styles, node: NodeId) -> Option<usize> {
        self.text_paint_track(tree, styles, node, Animatable::TextFillColor)
    }

    pub(crate) fn text_stroke_track(&self, tree: &Tree, styles: &Styles, node: NodeId) -> Option<usize> {
        self.text_paint_track(tree, styles, node, Animatable::TextStrokeColor)
    }

    fn text_paint_track(&self, tree: &Tree, styles: &Styles, node: NodeId, property: Animatable) -> Option<usize> {
        let stroke = property == Animatable::TextStrokeColor;
        if self.tracks.iter().any(|t| t.property == property) {
            let mut at = node;
            loop {
                if let Some(k) = self.track(at, property) {
                    return Some(k);
                }
                if styles
                    .get(at)
                    .is_none_or(|s| if stroke { s.text_stroke_set } else { s.text_fill_set })
                {
                    break;
                }
                let Some(parent) = tree.node(at).parent() else { break };
                at = parent;
            }
        }
        let style = styles.get(node)?;
        let color = if stroke {
            style.text_stroke_color
        } else {
            style.text_fill_color
        };
        if color == crate::style::values::ColorValue::CurrentColor {
            self.color_track(tree, styles, node)
        } else {
            None
        }
    }

    /// The transition of `color` the text styled by `node` follows: `node`'s own, or that of the nearest
    /// element it inherits its color from (through elements that don't set theirs).
    pub(crate) fn color_track(&self, tree: &Tree, styles: &Styles, mut node: NodeId) -> Option<usize> {
        if !self.tracks.iter().any(|t| t.property == Animatable::Color) {
            return None;
        }
        loop {
            if let Some(k) = self.track(node, Animatable::Color) {
                return Some(k);
            }
            if styles.get(node)?.color_set {
                return None;
            }
            node = tree.node(node).parent()?;
        }
    }
}

/// Ties the running transitions of `media` to the commands they change ([`DisplayList::animated`]), after a
/// build or a patch, adding to `changed` each command whose tie changed (a renderer uploads it again).
#[allow(clippy::too_many_arguments)]
pub(crate) fn attach_tracks(
    list: &mut DisplayList,
    index: &PaintIndex,
    tree: &Tree,
    styles: &Styles,
    layout: &LayoutResult,
    viewport: (f32, f32),
    media: &Media,
    changed: &mut Vec<usize>,
) {
    list.time = media.time;
    if media.tracks.is_empty() && list.animated.is_empty() {
        list.tracks.clear();
        return;
    }
    let old_tracks = std::mem::replace(&mut list.tracks, media.tracks.clone());
    let old_track_count = old_tracks.len();
    let mut now: Vec<(u32, u32)> = Vec::with_capacity(list.animated.len());
    let mut pinned = Vec::new();
    let cmds = &list.cmds;
    let tie = |now: &mut Vec<(u32, u32)>, c: usize, k: usize| now.push((cmd_index(c), k as u32));
    let texts_of = |node: NodeId| {
        let at = index.node_texts.partition_point(|&(n, _)| n < node);
        index.node_texts[at..]
            .iter()
            .take_while(move |&&(n, _)| n == node)
            .map(|&(_, t)| t as usize)
    };
    let shapes = Shapes::of(media);
    for (k, t) in media.tracks.iter().enumerate() {
        if t.property.discrete()
            || matches!(
                t.property,
                Animatable::Place
                    | Animatable::Color
                    | Animatable::TextFillColor
                    | Animatable::TextStrokeColor
                    | Animatable::TextShadow
            )
        {
            continue;
        }
        let Some(style) = styles.get(t.node) else { continue };
        // Drawn at its value now, and again as the clock moves.
        if samples_corners(|| Some(style), media, shapes, t.node, t.property) {
            continue;
        }
        // The canvas is drawn by the root element, whoever's background it is.
        let on_canvas = t.property == Animatable::BackgroundColor && index.canvas.from == Some(t.node);
        let drawn_by = index.canvas.root.filter(|_| on_canvas).unwrap_or(t.node);
        let bc = layout
            .box_index(drawn_by)
            .and_then(|i| index.boxes.get(i))
            .filter(|bc| bc.is_painted());
        if t.property == Animatable::Opacity {
            // Its layer, and those of the boxes an inline element holds, and of those that fade with a box they aren't
            // drawn in: its opacity times the others that each takes on (a box whose own opacity runs keeps its own
            // track).
            let own = layout.box_index(t.node);
            let mut held: Vec<usize> = own.into_iter().collect();
            held.extend(layout.fades_too(t.node).filter_map(|n| layout.box_index(n)));
            if own.is_none() {
                fade::held_boxes(tree, layout, t.node, &mut held);
            }
            for i in held {
                let drawn = index.boxes.get(i).filter(|bc| bc.is_painted());
                let Some(l) = drawn.and_then(|bc| bc.layer()) else {
                    continue;
                };
                let node = layout.boxes[i].node;
                if node != t.node && media.track(node, Animatable::Opacity).is_some() {
                    continue;
                }
                let others = fade::other_opacities(tree, styles, layout, node, t.node);
                if others == 1.0 {
                    tie(&mut now, l, k);
                } else {
                    let at = list.tracks.len();
                    list.tracks.push(fade::scaled_opacity(t, others));
                    tie(&mut now, l, at);
                }
            }
            // An inline element's fades, in the texts it's in.
            for text in texts_of(t.node) {
                let Some(range) = index.text_cmds(text) else { continue };
                let Some(runs) = index.run_ranges.get(text).filter(|r| **r != STALE_RUNS) else {
                    continue;
                };
                for run in &index.text_runs[runs.start as usize..runs.end as usize] {
                    if let &TextRun::Fade { node, command } = run
                        && node == t.node
                    {
                        let c = range.start + command as usize;
                        if c < range.end && matches!(cmds[c], Cmd::PushOpacity { .. }) {
                            tie(&mut now, c, k);
                        }
                    }
                }
            }
            continue;
        }
        if t.property == Animatable::Filter {
            if let Some(c) = bc.and_then(|bc| bc.filter()) {
                tie(&mut now, c, k);
            }
            continue;
        }
        if t.property == Animatable::BackdropFilter {
            if let Some(bc) = bc {
                for at in bc.decor.range() {
                    if matches!(cmds.get(at), Some(Cmd::Backdrop { .. })) {
                        tie(&mut now, at, k);
                    }
                }
            }
            continue;
        }
        // A transform's command turns about the box's origin, where the box is drawn.
        if t.property == Animatable::Transform {
            if let (Some(i), Some(at)) = (layout.box_index(t.node), bc.and_then(|bc| bc.transform())) {
                let o = PaintIndex::origin(layout, index.boxes[i].space);
                let r = transform_rect(style, &layout.boxes[i]);
                let rect = Rect::new(r.x - o.0, r.y - o.1, r.w, r.h);
                let ctx = style.length_ctx(styles.root, viewport);
                list.tracks[k].pivot = transform_pivot(style, rect, &ctx, media.translate(t.node, rect.w, rect.h));
                // What a renderer can't move by rewriting the transform alone is drawn at the value now, and
                // painted again each time the clock moves (see `Document::set_time`): one seen in perspective
                // is, as it's drawn at the value now already (see `drawn_placement`). So is one on a motion
                // path, whose transform goes before the transition's value.
                if bc.is_some_and(BoxCmds::projected) {
                    continue;
                }
                let motion = motion_transform(tree, styles, layout, viewport, media, t.node);
                if motion.is_some() || pins_transform(cmds, at) {
                    if let Some(m) = list.tracks[k].transform_at(media.time) {
                        pinned.push((at, motion_before(m, motion, list.tracks[k].pivot)));
                    }
                } else {
                    tie(&mut now, at, k);
                }
            }
            continue;
        }
        if t.property.radius_corner().is_some() {
            let ctx = style.length_ctx(styles.root, viewport);
            let baseline = |size| style.corners(size, &ctx);
            if let Some(i) = layout.box_index(t.node) {
                // A box that's a group draws itself in its own coordinates too.
                let own = index.boxes[i].group().is_some();
                let o = PaintIndex::origin(layout, if own { i as u32 } else { index.boxes[i].space });
                let r = layout.boxes[i].rect;
                list.tracks[k] = crate::style::transition::radius::for_box(
                    t,
                    [r.x - o.0, r.y - o.1, r.w, r.h],
                    15,
                    baseline((r.w, r.h)),
                );
                if let Some(c) = bc.and_then(|b| b.clip()) {
                    tie(&mut now, c, k);
                }
                if let Some(bc) = bc {
                    let first = (bc.decor.start + bc.radius_len) as usize;
                    for (offset, cmd) in cmds[first..bc.decor.end as usize].iter().enumerate() {
                        if matches!(cmd, Cmd::SeamUnderlay(_)) {
                            tie(&mut now, first + offset, k);
                        }
                    }
                    // A canvas slot follows the content edge and comes after seam underlays.
                    if let Some(c) = (bc.decor.end as usize).checked_sub(1)
                        && matches!(cmds[c], Cmd::Host { .. })
                    {
                        tie(&mut now, c, k);
                    }
                }
            } else {
                for text in texts_of(t.node) {
                    let Some(range) = index.text_cmds(text) else { continue };
                    let Some(runs) = index.run_ranges.get(text).filter(|r| **r != STALE_RUNS) else {
                        continue;
                    };
                    let runs = &index.text_runs[runs.start as usize..runs.end as usize];
                    for pair in runs.windows(2) {
                        let &[TextRun::Fragment { node, start, end, mask }, TextRun::Area(rect)] = pair else {
                            continue;
                        };
                        if node != t.node || start == end {
                            continue;
                        }
                        let at = list.tracks.len();
                        list.tracks.push(crate::style::transition::radius::for_box(
                            t,
                            [rect.x, rect.y, rect.w, rect.h],
                            mask,
                            baseline((rect.w, rect.h)),
                        ));
                        let first = range.start + start as usize;
                        for c in first..range.start + end as usize {
                            if radius_command(cmds, c) {
                                tie(&mut now, c, at);
                            }
                        }
                    }
                }
                continue;
            }
        }
        // A box's background and border are with its shadows; an inline element's, with its text.
        let ranges = bc
            .map(|bc| {
                if t.property.radius_corner().is_some() {
                    bc.decor.start as usize..(bc.decor.start + bc.radius_len) as usize
                } else {
                    bc.decor.range()
                }
            })
            .into_iter()
            .chain(
                bc.filter(|_| t.property.radius_corner().is_some())
                    .map(|bc| bc.outline.range())
                    // (No corner's: one more link in this chain would cost every track.)
                    .or_else(|| on_canvas.then(|| index.canvas_ahead.clone())),
            )
            .chain(
                // SVG and Lottie content has its own geometry and viewport clips. Only an
                // img's content follows the CSS content edge, as image_content constructs it.
                bc.filter(|_| t.property.radius_corner().is_some() && media.shows_image(t.node, style))
                    .into_iter()
                    .map(|bc| bc.content().range()),
            )
            .chain(
                texts_of(t.node)
                    .filter(|_| t.property == Animatable::BoxShadow)
                    .filter_map(|i| index.text_cmds(i)),
            )
            // Its own box on each line, not the text's others, which may be of the same color.
            .chain(
                texts_of(t.node)
                    .filter(|_| t.property != Animatable::BoxShadow && t.property.radius_corner().is_none())
                    .flat_map(|i| index.fragments_of(i, t.node)),
            );
        // One lowered track per shadow slot, shared by its inline fragments and inset/outset draws.
        // Visit the animated node's ranges only; other animations must not scan the entire display list.
        let mut shadow_tracks = Vec::new();
        let cells_apart = layout.box_index(t.node).is_some_and(|i| {
            matches!(
                layout.table_mark(i),
                Some(crate::layout::TableMark::Part { cells: Some(_) })
            )
        });
        for r in ranges {
            for c in r {
                match (&cmds[c], t.property) {
                    (Cmd::AnimatedShadow(shadow), Animatable::BoxShadow) if shadow.node == t.node => {
                        let at = shadow_tracks
                            .iter()
                            .find_map(|&(slot, at)| (slot == shadow.index).then_some(at))
                            .unwrap_or_else(|| {
                                let at = list.tracks.len();
                                list.tracks
                                    .push(crate::style::transition::shadow::item_track(t, shadow.index));
                                shadow_tracks.push((shadow.index, at));
                                at
                            });
                        tie(&mut now, c, at);
                    }
                    (_, p) if p.radius_corner().is_some() && radius_command(cmds, c) => tie(&mut now, c, k),
                    (
                        Cmd::Fill {
                            paint: Paint::Solid(color),
                            ..
                        },
                        Animatable::BackgroundColor,
                    ) if *color == style.background_color.resolve(style.color) => {
                        tie(&mut now, c, k);
                        // Behind each of a table row's cells, one after another.
                        if !cells_apart {
                            break;
                        }
                    }
                    (Cmd::Border { .. }, p) if p.border_side().is_some() && plain_border(style) => tie(&mut now, c, k),
                    _ => {}
                }
            }
        }
    }
    if media.tracks.iter().any(|t| {
        matches!(
            t.property,
            Animatable::Color | Animatable::TextFillColor | Animatable::TextStrokeColor
        )
    }) {
        #[cfg(feature = "math")]
        for i in layout.marked() {
            // A formula's lines and signs are in its text's color.
            if let Some(k) = media.text_fill_track(tree, styles, layout.boxes[i].node)
                && let Some(bc) = index.boxes.get(i).filter(|bc| bc.is_painted())
            {
                bc.content().range().for_each(|c| tie(&mut now, c, k));
            }
        }
        for &(node, text) in &index.node_texts {
            let (Some(range), Some(style)) = (index.text_cmds(text as usize), styles.get(node)) else {
                continue;
            };
            if let Some(runs) = index.run_ranges.get(text as usize).filter(|r| **r != STALE_RUNS) {
                let fill = media.text_fill_track(tree, styles, node);
                let stroke = media.text_stroke_track(tree, styles, node);
                for run in &index.text_runs[runs.start as usize..runs.end as usize] {
                    let (n, command, track) = match run {
                        TextRun::Glyphs {
                            node,
                            drawn: true,
                            command,
                            ..
                        } => (node, command, fill),
                        TextRun::TextStroke { node, command } => (node, command, stroke),
                        _ => continue,
                    };
                    if *n == node
                        && let Some(k) = track
                    {
                        let c = range.start + *command as usize;
                        if c < range.end && matches!(cmds[c], Cmd::Glyphs { .. }) {
                            tie(&mut now, c, k);
                        }
                    }
                }
            }
            if let Some(k) = media.color_track(tree, styles, node) {
                for c in range.clone() {
                    if matches!(&cmds[c], Cmd::Fill { paint: Paint::Solid(color), .. } if *color == style.color)
                        && style.decorations != Default::default()
                    {
                        tie(&mut now, c, k);
                    }
                }
            }
        }
    }
    // A plane of a 3D scene drawn in pieces draws its commands again for each: they play what the first do.
    let copies = |at: usize| {
        index.copies.iter().filter_map(move |&(b, offset)| {
            let bc = index.boxes.get(b as usize).filter(|bc| bc.is_painted())?;
            bc.extent()
                .contains(&cmd_index(at))
                .then(|| (at as i64 + offset) as usize)
        })
    };
    for (at, m) in pinned {
        for at in std::iter::once(at).chain(copies(at)) {
            if !matches!(&list.cmds[at], Cmd::PushTransform(t) if *t == m) {
                list.cmds[at] = Cmd::PushTransform(m);
                changed.push(at);
            }
        }
    }
    text_shadow::attach(list, index, tree, styles, media, &mut now);
    if !index.copies.is_empty() {
        for j in 0..now.len() {
            let (c, k) = now[j];
            for at in copies(c as usize).collect::<Vec<_>>() {
                now.push((cmd_index(at), k));
            }
        }
    }
    // A pause, resume or timing change can leave every command and binding identical. The renderer
    // still needs the new track (including lowered tracks), so report its bound commands as changed.
    changed.extend(
        now.iter()
            .filter_map(|&(c, k)| (old_tracks.get(k as usize) != list.tracks.get(k as usize)).then_some(c as usize)),
    );
    now.order();
    now.dedup();
    if old_track_count != list.tracks.len() {
        // Linked binding records follow the tracks, so their addresses change with the track count.
        changed.extend(now.iter().map(|&(c, _)| c as usize));
    }
    // The commands whose tie changed, from the two lists in order.
    let (old, mut i, mut j) = (&list.animated, 0, 0);
    while i < old.len() || j < now.len() {
        match (old.get(i), now.get(j)) {
            (Some(a), Some(b)) if a == b => {
                i += 1;
                j += 1;
            }
            (Some(a), b) if b.is_none_or(|b| a < b) => {
                changed.push(a.0 as usize);
                i += 1;
            }
            (_, Some(b)) => {
                changed.push(b.0 as usize);
                j += 1;
            }
            _ => break,
        }
    }
    list.animated = now;
}

fn radius_command(cmds: &[Cmd], c: usize) -> bool {
    matches!(
        &cmds[c],
        Cmd::Fill { .. }
            | Cmd::Border { .. }
            | Cmd::Image { .. }
            | Cmd::PushClip(_)
            | Cmd::Shadow { .. }
            | Cmd::InsetShadow { .. }
            | Cmd::AnimatedShadow(_)
            | Cmd::Effect { .. }
    )
}
