//! Pictures' textures: every picture bigger than an icon has one of its own, just the size of the mip level it's drawn
//! from, and a host's render target is drawn from as it is, by the same path.
//!
//! An instance names the texture it reads in its cold record ([`Cold::tracks`], 0 for the shared image atlas, which
//! stays bound beside it), so a picture is an instance like any other: it's patched, spliced, hidden and kept as the
//! rest are. Only when a pass is drawn are its runs cut where the texture they need changes ([`PassItem::Textured`]).
//!
//! A picture of GPU blocks (BC1 to BC7, BC6H's light among them) keeps them on a GPU that reads them
//! ([`RenderCore::set_reads_blocks`]), and the shader does what decoding them would have. One with pixels brighter than
//! white has them as half floats, for a core that keeps light ([`RenderCore::set_keeps_light`]).
//!
//! A texture nothing draws is let go of at the next change to the page: at once when its picture is gone, or when
//! it's a host's; one whose picture is still around may stay a while, among the last few drawn, so that going back
//! and forth between two pages doesn't upload them again.

use super::*;
use crate::Change;
use crate::paint::image::Format;
use ruin_css::sort::Sort as _;
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::Weak;

/// A picture drawn from a level no longer than this on either side shares the image atlas; any other has a texture of
/// its own.
pub(crate) const ICON_SIDE: u32 = 64;

/// The bit of a texture's id that says its texels are the host's, or drawn on the GPU: they may change without the
/// page changing.
pub(crate) const HOST_TEXTURE: u32 = 1 << 31;

/// How many pictures' textures a backend that binds many at once binds ([`RenderCore::set_textures_at_once`]): as many as
/// [`crate::render::SHADER_BINDLESS`] has room for.
pub const TEXTURES_AT_ONCE: u32 = 128;

/// The low bits of a texture's id that are its slot, from 1, for a backend that binds many at once: those above say which of
/// the textures that had the slot it is, so an id isn't another's again.
const SLOT_BITS: u32 = 18;

/// The part of the budget that textures nothing draws may take, as a shift: a sixteenth.
const SPARE_SHIFT: u32 = 4;

/// The most bytes the image atlas may take, however big the budget: 64 MiB, thousands of icons.
const SHEET_BYTES: u64 = 1 << 26;

/// Which texels a texture holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Key {
    /// A mip level of an image, by its id.
    Level(u64, u32),
    /// A mip level of a host's texture, by its key and full size.
    Host(u64, (u32, u32), u32),
}

/// A picture as a texture of it holds on to it: the host's for good, others only to see whether they're still around.
enum Picture {
    Weak(Weak<Image>),
    Host(Arc<Image>),
}

struct Held {
    key: Key,
    size: (u32, u32),
    /// The bytes it takes: none, for a host's.
    bytes: u64,
    /// Whether its picture has pixels brighter than white.
    light: bool,
    picture: Picture,
    /// The last look at which something drew it ([`Textures::sweep`]).
    drawn: u64,
}

/// An image's flags for reading its texels on the GPU as they are there, a host's or its blocks'.
pub(crate) fn read_flags(image: &Image) -> u32 {
    let t = image.texels();
    let gray = image.texture_key().is_none() && image.format() == Some(Format::Bc4);
    let flags = [
        (t.straight, IMAGE_STRAIGHT),
        (t.linear, IMAGE_LINEAR),
        (t.opaque, IMAGE_OPAQUE),
        (gray, IMAGE_GRAY),
    ];
    flags.iter().filter(|f| f.0).fold(0, |all, f| all | f.1)
}

/// A texture to make and fill ([`RenderCore::texture_writes`]).
pub struct TextureWrite<'a> {
    /// What names it, in [`PassItem::Textured`] and [`RenderCore::texture_of`]. An id is never used again for another
    /// picture, but a host's or a 3D view's comes again when its [`Image`] is another one.
    pub id: u32,
    /// Its size in texels: a texture of blocks has whole ones, so its size is these rounded up to fours.
    pub width: u32,
    pub height: u32,
    /// The GPU blocks it's made of, read as they are (unorm, not sRGB); `None` for RGBA8 unorm, or half floats.
    pub format: Option<Format>,
    /// Whether it's of half floats (RGBA16F), for a picture brighter than white ([`Image::light`]) in a core that keeps
    /// it ([`RenderCore::set_keeps_light`]).
    pub light: bool,
    /// The host's key for a texture of its own ([`Image::texture_key`]): one it bound to that key is drawn from as it
    /// is, from mip level `level` alone, and the bytes are only for when it bound none.
    pub key: Option<u64>,
    /// The picture, and the mip level of it.
    pub image: &'a Arc<Image>,
    pub level: u32,
}

impl<'a> TextureWrite<'a> {
    /// What to fill it with, rows top to bottom: its blocks, or RGBA8 or half-float texels, premultiplied and
    /// sRGB-encoded, which are made when asked for and not kept.
    pub fn bytes(&self) -> Cow<'a, [u8]> {
        if self.light
            && let Some(texels) = self.image.light(self.level)
        {
            return texels;
        }
        match self.format {
            Some(_) => Cow::Borrowed(self.image.blocks_at(self.level).unwrap_or_default()),
            None => self.image.pixels(self.level),
        }
    }
}

/// A texture the core draws from ([`RenderCore::textures`]).
#[derive(Clone, Copy, Debug)]
pub struct TextureInfo<'a> {
    pub id: u32,
    pub width: u32,
    pub height: u32,
    /// The host's key, for a texture of its own.
    pub key: Option<u64>,
    /// The mip level of the picture, or of the host's texture, that it's read from.
    pub level: u32,
    /// The picture, for a host's texture or a 3D view's.
    pub image: Option<&'a Arc<Image>>,
}

/// How much GPU memory pictures take ([`RenderCore::image_stats`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImageStats {
    /// The textures of pictures' own: how many, and their bytes. Those a host made aren't counted.
    pub textures: usize,
    pub bytes: u64,
    /// Of those, the ones nothing on the page draws, kept for a while.
    pub spare: usize,
    pub spare_bytes: u64,
    /// The bytes of the image atlas, which icons share.
    pub atlas_bytes: u64,
    /// The most bytes all of it may take ([`RenderCore::set_image_budget`]).
    pub budget: u64,
    /// The longest side a picture is drawn from: less than the backend's largest texture when the page's pictures don't
    /// fit the budget, and the biggest draw softer.
    pub longest_side: u32,
}

/// The textures of pictures' own, by the ids instances name them with.
pub(crate) struct Textures {
    ids: SlimMap<Key, u32>,
    held: BTreeMap<u32, Held>,
    next: u32,
    /// How many textures the backend binds at once, and, when it's more than one, the slots let go of, by the id last
    /// there.
    at_once: u32,
    free: BTreeMap<u32, u32>,
    look: u64,
    /// The textures to fill, and those to let go of.
    pub(crate) writes: Vec<(u32, Arc<Image>, u32)>,
    pub(crate) drops: Vec<u32>,
    /// The bytes all pictures may take, and the longest side a texture of the backend's may have.
    pub(crate) budget: u64,
    max: u32,
    /// How many times that side is halved, for a page whose pictures don't fit the budget: the biggest are drawn from
    /// smaller mip levels, so that none is left out.
    pub(crate) halvings: u32,
    /// Whether the backend's GPU reads blocks (see [`RenderCore::set_reads_blocks`]).
    blocks: bool,
    /// Whether the backend draws pictures brighter than white as they are (see [`RenderCore::set_keeps_light`]).
    light: bool,
    /// The longest side of a picture that shares the image atlas ([`ICON_SIDE`]).
    pub(crate) icon: u32,
    /// Whether a full build is being made, which draws every picture there is; and the pictures and levels it would draw
    /// from if nothing were halved.
    pub(crate) building: bool,
    wanted: SlimMap<(u64, u32), Arc<Image>>,
    /// Whether the last full build's pictures went past the budget even as small as they get, and the bytes they took.
    over: bool,
    built: u64,
}

impl Textures {
    pub(crate) fn new(budget: u64, max: u32) -> Textures {
        Textures {
            ids: SlimMap::default(),
            held: BTreeMap::new(),
            next: 0,
            at_once: 1,
            free: BTreeMap::new(),
            look: 0,
            writes: Vec::new(),
            drops: Vec::new(),
            budget,
            max,
            halvings: 0,
            blocks: false,
            light: false,
            icon: ICON_SIDE,
            building: false,
            wanted: SlimMap::default(),
            over: false,
            built: 0,
        }
    }

    /// The most bytes the image atlas may take of the budget: half of it.
    pub(crate) fn sheet_bytes(&self) -> u64 {
        (self.budget / 2).min(SHEET_BYTES)
    }

    /// The longest side a picture may be drawn from.
    pub(crate) fn side(&self) -> u32 {
        self.max >> self.halvings
    }

    /// Starts a full build.
    pub(crate) fn begin(&mut self) {
        self.building = true;
        self.wanted.clear();
    }

    /// Notes that a full build draws `image`, from `level` if nothing were halved.
    pub(crate) fn want(&mut self, image: &Arc<Image>, level: u32) {
        let (w, h) = image.level_size(level);
        if self.building && (w.max(h) > self.icon || self.apart(image, level)) {
            let wanted = self.wanted.entry((image.id(), level));
            wanted.or_insert_with(|| image.clone());
        }
    }

    /// The blocks the texture of `image`'s level `level` is made of: `None` when the GPU can't read them, or the picture
    /// has none that small, so it's decoded.
    pub(crate) fn blocks(&self, image: &Image, level: u32) -> Option<Format> {
        (image.format()).filter(|_| self.blocks && image.blocks_at(level).is_some())
    }

    /// Keeps pictures brighter than white as they are, or not. Those there are now are let go of when that's news.
    pub(crate) fn keep_light(&mut self, on: bool) {
        if std::mem::replace(&mut self.light, on) != on {
            self.clear();
        }
    }

    /// Whether the texture of `image`'s level `level` is of half floats: it has pixels brighter than white, the backend
    /// draws them, and it can't read the blocks they're in, if they are.
    pub(crate) fn halves(&self, image: &Image, level: u32) -> bool {
        self.light && image.has_light() && image.texture_key().is_none() && self.blocks(image, level).is_none()
    }

    /// Whether `image`'s level `level` has a texture of its own however small it is: its texels aren't the atlas's kind.
    pub(crate) fn apart(&self, image: &Image, level: u32) -> bool {
        self.halves(image, level) || self.blocks(image, level).is_some()
    }

    /// The bytes a texture of `image`'s level `level` takes.
    fn level_bytes(&self, image: &Image, level: u32) -> u64 {
        let (w, h) = image.level_size(level);
        match self.blocks(image, level) {
            Some(f) => f.level_bytes(w, h) as u64,
            None => u64::from(w) * u64::from(h) * if self.halves(image, level) { 8 } else { 4 },
        }
    }

    /// Halves the longest side as often as the pictures of the build just made need to fit the budget beside `sheet`
    /// bytes of icons, and no more. Returns whether that's another number than they were built with.
    pub(crate) fn fit(&mut self, sheet: u64) -> bool {
        let bytes = |side: u32| -> u64 {
            let size = |(&(_, level), image): (&(u64, u32), &Arc<Image>)| {
                let big = |level| {
                    let (w, h) = image.level_size(level);
                    w.max(h) > side && level + 1 < image.levels()
                };
                let level = (level..).find(|&l| !big(l)).unwrap_or(level);
                self.level_bytes(image, level)
            };
            self.wanted.iter().map(size).sum()
        };
        let mut halvings = 0;
        while bytes(self.max >> halvings) + sheet > self.budget && self.max >> halvings > self.icon {
            halvings += 1;
        }
        std::mem::replace(&mut self.halvings, halvings) != halvings
    }

    /// The texture of `image`'s level `level`, made if there's none yet: the host's, for an image of the host's.
    pub(crate) fn of(&mut self, image: &Arc<Image>, level: u32) -> u32 {
        let (key, bytes) = match image.texture_key() {
            Some(key) => (Key::Host(key, image.size(), level), 0),
            None => {
                let bytes = self.level_bytes(image, level);
                (Key::Level(image.id(), level), bytes)
            }
        };
        if let Some(&id) = self.ids.get(&key) {
            // Another image behind the same key: a 3D view seen from elsewhere, drawn again into its texture.
            if let Some(Held {
                picture: Picture::Host(was),
                ..
            }) = self.held.get_mut(&id)
                && was.id() != image.id()
            {
                *was = image.clone();
                self.writes.retain(|w| w.0 != id);
                self.writes.push((id, image.clone(), level));
            }
            return id;
        }
        let host = matches!(key, Key::Host(..));
        let light = image.has_light() && image.texture_key().is_none();
        let id = self.name() | if host { HOST_TEXTURE } else { 0 };
        self.ids.insert(key, id);
        self.held.insert(
            id,
            Held {
                key,
                size: image.level_size(level),
                bytes,
                light,
                picture: match host {
                    true => Picture::Host(image.clone()),
                    false => Picture::Weak(Arc::downgrade(image)),
                },
                drawn: 0,
            },
        );
        self.writes.push((id, image.clone(), level));
        id
    }

    /// An id for a new texture: with the lowest slot there is, when the backend binds many at once, so that they're on as few
    /// pages as can be.
    fn name(&mut self) -> u32 {
        match self.free.pop_first() {
            Some((_, last)) => last.wrapping_add(1 << SLOT_BITS) & !HOST_TEXTURE,
            None => {
                self.next += 1;
                self.next
            }
        }
    }

    /// Lets go of what's no longer drawn, `drawn` being what is, with `sheet` bytes of icons beside it. Returns whether
    /// the page should be built again for its pictures' sizes: they're past the budget and can be smaller, or are
    /// small for want of a budget they'd now fit.
    pub(crate) fn sweep(&mut self, drawn: impl Iterator<Item = u32>, sheet: u64) -> bool {
        if self.held.is_empty() {
            return false;
        }
        self.look += 1;
        let look = self.look;
        for id in drawn {
            if let Some(h) = self.held.get_mut(&id) {
                h.drawn = look;
            }
        }
        let used = sheet
            + self
                .held
                .values()
                .filter(|h| h.drawn == look)
                .map(|h| h.bytes)
                .sum::<u64>();
        // The last drawn stay, while there's room for them and their pictures are still around.
        let mut room = (self.budget >> SPARE_SHIFT).min(self.budget.saturating_sub(used));
        let mut idle: Vec<(u64, u32)> = (self.held.iter())
            .filter(|(_, h)| h.drawn != look)
            .map(|(&id, h)| (h.drawn, id))
            .collect();
        idle.order_by(|a, b| b.cmp(a));
        for (at, id) in idle {
            let h = &self.held[&id];
            // One made by a build that was made again, and never drawn, holds nothing yet.
            let around = at > 0 && matches!(&h.picture, Picture::Weak(w) if w.strong_count() > 0);
            if around && h.bytes <= room {
                room -= h.bytes;
            } else {
                self.drop(id);
            }
        }
        if self.building {
            self.wanted.clear();
            (self.over, self.built) = (used > self.budget, used);
            return false;
        }
        let fewer = self.halvings > 0 && used < self.built && (used - sheet) * 4 + sheet <= self.budget;
        fewer || (used > self.budget && !self.over)
    }

    fn drop(&mut self, id: u32) {
        if let Some(h) = self.held.remove(&id) {
            self.ids.remove(&h.key);
            self.writes.retain(|w| w.0 != id);
            self.drops.push(id);
            self.free(id);
        }
    }

    /// Lets the slot of `id` be another's.
    fn free(&mut self, id: u32) {
        if self.at_once > 1 {
            self.free.insert(id & ((1 << SLOT_BITS) - 1), id);
        }
    }

    /// Lets go of all of them.
    pub(crate) fn clear(&mut self) {
        for id in std::mem::take(&mut self.held).into_keys() {
            self.drops.push(id);
            self.free(id);
        }
        self.ids.clear();
        self.writes.clear();
        self.wanted.clear();
        self.halvings = 0;
        self.over = false;
    }

    /// Whether a picture that's drawn has pixels brighter than white, which the backend draws.
    pub(crate) fn has_light(&self) -> bool {
        self.light && self.held.values().any(|h| h.light && h.drawn == self.look)
    }

    fn stats(&self, sheet: u64) -> ImageStats {
        let spare = |h: &&Held| h.drawn != self.look;
        ImageStats {
            textures: self.held.values().filter(|h| h.bytes > 0).count(),
            bytes: self.held.values().map(|h| h.bytes).sum(),
            spare: self.held.values().filter(spare).filter(|h| h.bytes > 0).count(),
            spare_bytes: self.held.values().filter(spare).map(|h| h.bytes).sum(),
            atlas_bytes: sheet,
            budget: self.budget,
            longest_side: self.side(),
        }
    }
}

/// What tells which texture each instance reads: enough of the core's records to cut a run where it changes.
#[derive(Clone, Copy)]
pub(crate) struct Sources<'a> {
    hot: &'a [Hot],
    colds: &'a [Cold],
    textured: &'a [u32],
    at_once: u32,
}

/// What a backend that binds `at_once` textures binds for texture `id`: the page of slots it's on, or itself.
fn page(id: u32, at_once: u32) -> u32 {
    match at_once {
        0 | 1 => id,
        n => ((id & ((1 << SLOT_BITS) - 1)) - 1) / n,
    }
}

impl Sources<'_> {
    /// The texture instance `k` reads, for a picture with one of its own.
    pub(crate) fn of(&self, k: u32) -> Option<u32> {
        let h = self.hot.get(k as usize).filter(|h| h.kind & KIND == IMAGE)?;
        let id = self.colds.get(h.more as usize)?.tracks;
        (id != 0).then_some(id)
    }

    /// The most of `r` from its start that one texture is enough for, or one page of them, as an item, and what's left of
    /// it.
    pub(crate) fn cut(&self, r: Range<u32>) -> (PassItem, Range<u32>) {
        let from = self.textured.partition_point(|&t| t < r.start);
        let mut pictures = (self.textured[from..].iter())
            .take_while(|&&k| k < r.end)
            .filter_map(|&k| Some((k, self.of(k)?)));
        let Some((_, id)) = pictures.next() else {
            return (PassItem::Instances(r.clone()), r.end..r.end);
        };
        let end = pictures
            .find(|p| page(p.1, self.at_once) != page(id, self.at_once))
            .map_or(r.end, |p| p.0);
        (PassItem::Textured(id, r.start..end), end..r.end)
    }
}

impl RenderCore {
    pub(crate) fn sources(&self) -> Sources<'_> {
        Sources {
            hot: &self.cpu_hot,
            colds: &self.cpu_colds,
            textured: &self.textured,
            at_once: self.atlas.textures.at_once,
        }
    }

    /// The bytes the image atlas takes, while icons are in it.
    fn sheet(&self) -> u64 {
        let images = &self.atlas.images;
        match images.slots.is_empty() {
            true => 0,
            false => u64::from(images.size()).pow(2) * 4,
        }
    }

    /// Whether the build just made should be made again for its pictures to fit the budget ([`Textures::fit`]).
    pub(crate) fn fit_pictures(&mut self) -> bool {
        let sheet = self.sheet();
        self.atlas.textures.fit(sheet)
    }

    /// After a build, patch or splice: takes in the instances it drew with textures of their own, `more`, and lets go of
    /// the textures nothing draws any more. Returns whether the page should be built again ([`Textures::sweep`]).
    pub(crate) fn sweep_textures(&mut self, more: Vec<u32>) -> bool {
        let mut textured = std::mem::take(&mut self.textured);
        if !more.is_empty() {
            textured.extend(more);
            textured.sort_unstable();
            textured.dedup();
        }
        textured.retain(|&k| self.sources().of(k).is_some());
        self.textured = textured;
        let sheet = self.sheet();
        let sources = Sources {
            hot: &self.cpu_hot,
            colds: &self.cpu_colds,
            textured: &[],
            at_once: 1,
        };
        let drawn = self.textured.iter().filter_map(|&k| sources.of(k));
        self.atlas.textures.sweep(drawn, sheet)
    }

    /// The textures to make and fill, in order, for pictures with one of their own: after
    /// [`RenderCore::texture_drops`], and before [`RenderCore::clear_writes`]. A backend that has one with the same id
    /// fills it again, or makes another in its place.
    pub fn texture_writes(&self) -> impl Iterator<Item = TextureWrite<'_>> {
        self.atlas.textures.writes.iter().map(|(id, image, level)| {
            let (width, height) = image.level_size(*level);
            TextureWrite {
                id: *id,
                width,
                height,
                format: (self.atlas.textures.blocks(image, *level)).filter(|_| image.texture_key().is_none()),
                light: self.atlas.textures.halves(image, *level),
                key: image.texture_key(),
                image,
                level: *level,
            }
        })
    }

    /// The textures nothing draws any more, by id, to let go of once the frames that drew with them are done. One
    /// may be of an id the backend never made a texture for.
    pub fn texture_drops(&self) -> &[u32] {
        &self.atlas.textures.drops
    }

    /// Every texture the core draws from, or keeps for a while.
    pub fn textures(&self) -> impl Iterator<Item = TextureInfo<'_>> {
        self.atlas.textures.held.iter().map(|(&id, h)| TextureInfo {
            id,
            width: h.size.0,
            height: h.size.1,
            key: match h.key {
                Key::Host(key, ..) => Some(key),
                Key::Level(..) => None,
            },
            level: match h.key {
                Key::Host(_, _, level) | Key::Level(_, level) => level,
            },
            image: match &h.picture {
                Picture::Host(image) => Some(image),
                Picture::Weak(_) => None,
            },
        })
    }

    /// The texture instance `k` reads, for one that's a picture with a texture of its own: what a backend binds for a
    /// [`PassItem::Trimmed`].
    pub fn texture_of(&self, k: u32) -> Option<u32> {
        self.sources().of(k)
    }

    /// Whether instance `k` draws a host's texture or a 3D view, whose texels may change without the page changing.
    pub(crate) fn draws_host_texture(&self, k: u32) -> bool {
        !self.textured.is_empty() && self.texture_of(k).is_some_and(|t| t & HOST_TEXTURE != 0)
    }

    /// Caps the bytes of GPU memory pictures may take, [`IMAGE_BUDGET`] to begin with, at four a texel, or eight
    /// for one brighter than white in a core that keeps light: the textures of their own, each just the size of the mip
    /// level it draws from, and the image atlas, which pictures drawn at 64 texels a side or less share (it takes at most
    /// half of this). Where a page's pictures don't fit, the biggest are drawn from smaller mip levels, softer, until they
    /// do. A host's own textures don't count.
    ///
    /// It takes effect with the next [`RenderCore::prepare`], which the next draw makes when it has to.
    pub fn set_image_budget(&mut self, bytes: u64) -> Change {
        let textures = &mut self.atlas.textures;
        if textures.budget == bytes {
            return Change::Unchanged;
        }
        textures.budget = bytes;
        let limit = atlas_side(textures.sheet_bytes() / 4, self.atlas.max);
        let images = &mut self.atlas.images;
        images.limit = limit;
        images.crowded = false;
        if images.size() > limit {
            images.resize(limit);
        }
        self.atlas.finest_fields();
        self.prepared = false;
        Change::Changed
    }

    /// Whether the backend's GPU reads block-compressed textures (BC1 to BC7): a picture made of blocks
    /// ([`Image::from_blocks`]) is given to it as they are then ([`TextureWrite::format`]), a quarter of its pixels'
    /// bytes or less, rather than decoded. Off to begin with. It takes effect with the next [`RenderCore::prepare`],
    /// which the next change makes when it has to.
    pub fn set_reads_blocks(&mut self, read: bool) -> Change {
        let change = Change::set(&mut self.atlas.textures.blocks, read);
        if change.changed() {
            self.atlas.textures.clear();
            self.prepared = false;
        }
        change
    }

    /// Says how many pictures' textures the backend binds at once: [`TEXTURES_AT_ONCE`], for one whose shaders choose among
    /// them ([`crate::render::SHADER_BINDLESS`]), rather than 1. A run is then cut only where what it draws is on another
    /// page of them ([`RenderCore::texture_page`]), so that many pictures are one draw. Call it before the first
    /// [`RenderCore::prepare`]: the textures there are now are let go of.
    pub fn set_textures_at_once(&mut self, count: u32) -> Change {
        let textures = &mut self.atlas.textures;
        let change = Change::set(&mut textures.at_once, count.max(1));
        if change.changed() {
            textures.clear();
            textures.free.clear();
            self.prepared = false;
        }
        change
    }

    /// Which textures to bind for texture `id`, for a backend that binds many at once: those of the page it's on, each at its
    /// place there. The shader finds the place in the id.
    pub fn texture_page(&self, id: u32) -> (usize, usize) {
        let n = self.atlas.textures.at_once.max(1);
        let slot = (id & ((1 << SLOT_BITS) - 1)).saturating_sub(1);
        ((slot / n) as usize, (slot % n) as usize)
    }

    /// Shares the image atlas among pictures drawn from `side` texels a side or less, rather than [`ICON_SIDE`]: to measure
    /// what suits.
    #[doc(hidden)]
    pub fn set_icon_side(&mut self, side: u32) -> Change {
        let change = Change::set(&mut self.atlas.textures.icon, side);
        self.forget_glyphs();
        change
    }

    /// How much GPU memory pictures take.
    pub fn image_stats(&self) -> ImageStats {
        self.atlas.textures.stats(self.sheet())
    }
}
