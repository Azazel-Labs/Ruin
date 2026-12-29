//! A new page's letters, drawn on several threads. A build draws each letter's mask the first time it comes to it. Once
//! it has come to a few, it looks through the rest of the page for the others and draws them all at once, side by side;
//! each then waits here for the build to come to it. So what goes where in the atlas, and what the atlas does when it's
//! full, are the same on one thread or many. Letters' distance fields are made so too, and the rest of a run's with the
//! first: one takes some hundreds of times as long as a mask.

use super::*;
use crate::jobs::Pool;
use crate::paint::blur_reach;
use crate::paint::cpu::{LetterRoom, outline_mask};
use crate::text::{GlyphField, Outline};

/// How many new letters a build comes to before it looks ahead for more: fewer (a page that changed a little) aren't
/// worth the look.
const FEW: usize = 8;

/// The fewest letters a thread is given: about as long as starting it takes, several times over.
const A_THREAD: usize = 8;

/// About how many texels are drawn ahead at once, so that a page of many big shadows' doesn't hold them all: 16 MB.
const TEXELS: f32 = (4 << 20) as f32;

/// How many texels a field has at most to be made after one found no room in the image atlas: a plain letter's has some
/// thousands.
const BIG: f32 = (256 * 256) as f32;

/// The letters drawn ahead.
#[derive(Default)]
pub(crate) struct Letters {
    pub(crate) jobs: Pool,
    /// Those the build hasn't come to.
    drawn: FastMap<GlyphKey, GlyphMask>,
    /// Those to draw.
    wanted: Vec<Letter>,
    /// About how many texels `wanted` has.
    texels: f32,
    /// Those whose fields are to be made, and which they are.
    wanted_fields: Vec<FieldLetter>,
    wanted_keys: FastSet<FieldKey>,
    /// By face, a bit for each glyph and subpixel offset looked at.
    seen: Vec<Vec<u64>>,
    /// Whether a field found no room in the image atlas in this build: it's left out or built again, so no more big ones
    /// are made for it.
    pub(crate) full: bool,
    /// How many new letters the build came to.
    new: usize,
    /// The command from which the build looks ahead again.
    from: usize,
    /// Draws each letter when it's come to, for the tests that compare with that.
    #[cfg(test)]
    pub(crate) off: bool,
    /// How many were drawn ahead, for the tests.
    #[cfg(test)]
    pub(crate) ahead: usize,
    /// How many fields were made, for the tests.
    #[cfg(test)]
    pub(crate) fields_ahead: usize,
    /// How many texels they had, for the tests.
    #[cfg(test)]
    pub(crate) field_texels: usize,
}

struct Letter {
    key: GlyphKey,
    outline: Outline,
    mask: GlyphMask,
}

struct FieldLetter {
    key: FieldKey,
    outline: Outline,
    /// How many texels an em is: as asked for, then as it was made.
    em: f32,
    field: GlyphField,
}

/// What a run's glyphs share: their font, size, skew, blur and centered stroke width.
pub(crate) type RunStyle = (FontId, f32, [f32; 3]);

impl Letters {
    /// Starts a build.
    pub(crate) fn start(&mut self) {
        (self.new, self.from, self.full) = (0, 0, false);
    }

    /// Lets go of everything, once the page is built.
    pub(crate) fn done(&mut self) {
        self.drawn = FastMap::default();
        self.wanted = Vec::new();
        self.wanted_fields = Vec::new();
        self.seen = Vec::new();
    }

    /// The letter `key`'s mask, if it was drawn ahead. If not, it's one more the build came to.
    pub(crate) fn take(&mut self, key: &GlyphKey) -> Option<GlyphMask> {
        let drawn = match self.drawn.is_empty() {
            true => None,
            false => self.drawn.remove(key),
        };
        self.new += usize::from(drawn.is_none());
        drawn
    }

    /// Draws those wanted, on several threads when there are enough.
    fn draw(&mut self) {
        // Asked only when there are enough to share, as asking starts a pool.
        let threads = match self.wanted.len() / A_THREAD {
            0 | 1 => 1,
            most => self.jobs.threads().clamp(1, most),
        };
        if self.wanted.is_empty() {
            return;
        }
        profiling::scope!("ruin rasterize glyphs");
        crate::jobs::split(
            &*self.jobs,
            &mut self.wanted,
            &mut std::iter::repeat_with(LetterRoom::default)
                .take(threads)
                .collect::<Vec<_>>(),
            A_THREAD,
            |room, _, letters| {
                for l in letters {
                    let (_, _, size, sub, skew, blur, _) = l.key;
                    let [size, skew, blur] = [size, skew, blur].map(f32::from_bits);
                    l.mask = blur_mask(outline_mask(&l.outline, size, skew, sub, room), blur);
                    trim(&mut l.mask);
                }
            },
        );
        self.drawn.extend(self.wanted.drain(..).map(|l| (l.key, l.mask)));
        self.texels = 0.0;
        #[cfg(test)]
        {
            self.ahead += self.drawn.len();
        }
    }
}

impl Atlas {
    /// Makes the distance fields it has none of, of `glyphs` in `font`, sheared and stroked as `style` says.
    pub(crate) fn fields_of(
        &mut self,
        engine: &mut dyn GlyphSource,
        font: FontId,
        glyphs: &[GlyphPos],
        style: [f32; 2],
    ) {
        #[cfg(test)]
        let glyphs = if self.letters.off { &glyphs[..1] } else { glyphs };
        self.want_fields(engine, font, glyphs, style);
        // Fields are slow enough to make that one is worth the look for more.
        self.letters.new += FEW;
        self.make_fields();
    }

    /// Adds to the fields wanted those it has none of, of `glyphs`.
    fn want_fields(&mut self, engine: &mut dyn GlyphSource, font: FontId, glyphs: &[GlyphPos], style: [f32; 2]) {
        let em = self.field_em();
        for g in glyphs {
            let key = field_key(font, g.glyph, style);
            if self.fields.contains_key(&key) || !self.letters.wanted_keys.insert(key) {
                continue;
            }
            let outline = engine.outline(font, g.glyph);
            // A stroke many ems wide has a field of hundreds of times as many as a plain letter's.
            let texels = crate::text::field_texels(&outline, style[0], style[1], em);
            if self.letters.full && texels > BIG {
                self.letters.wanted_keys.remove(&key);
                continue;
            }
            self.letters.texels += texels;
            self.letters.wanted_fields.push(FieldLetter {
                key,
                outline,
                em,
                field: GlyphField::default(),
            });
            if self.letters.texels > TEXELS {
                break;
            }
        }
    }

    /// Makes the fields wanted, on several threads when there's more than one.
    fn make_fields(&mut self) {
        let letters = &mut self.letters;
        if letters.wanted_fields.is_empty() {
            return;
        }
        profiling::scope!("ruin glyph distance fields");
        let threads = match letters.wanted_fields.len() {
            1 => 1,
            most => letters.jobs.threads().clamp(1, most),
        };
        crate::jobs::split(
            &*letters.jobs,
            &mut letters.wanted_fields,
            &mut vec![(); threads],
            1,
            |(), _, letters| {
                for l in letters {
                    let [skew, stroke] = [l.key.2, l.key.3].map(f32::from_bits);
                    (l.field, l.em) = crate::text::sized_field(&l.outline, skew, stroke, l.em);
                }
            },
        );
        #[cfg(test)]
        {
            letters.fields_ahead += letters.wanted_fields.len();
        }
        for FieldLetter { key, em, field: f, .. } in letters.wanted_fields.drain(..) {
            #[cfg(test)]
            {
                letters.field_texels += f.w as usize * f.h as usize;
            }
            self.field_bytes += f.rgba.len();
            let (x, y) = (f.x, f.y);
            let image = Image::from_premultiplied_rgba8(f.w, f.h, f.rgba).ok().map(Arc::new);
            let drawn = self.field_frame;
            self.fields.insert(key, FieldImage { image, x, y, em, drawn });
        }
        letters.wanted_keys.clear();
        letters.texels = 0.0;
    }

    /// Lets go of the fields that aren't being drawn once there are too many: those drawn in neither this frame nor the
    /// two before (a frame that can't be patched is counted as it's tried and as it's built). What's being drawn stays
    /// however much it is, or it'd be made again and again; it's all in the image atlas, so that's no more than fits it.
    pub(crate) fn leave_fields(&mut self) {
        if self.field_bytes <= self.field_room.max(self.field_full) {
            return;
        }
        let now = self.field_frame;
        self.keep_fields(|f| now.wrapping_sub(f.drawn) <= 2);
        // Looked for again only once there may be enough of them to be worth it.
        self.field_full = self.field_bytes + self.field_room;
    }

    /// Lets go of the fields `keep` doesn't want.
    pub(crate) fn keep_fields(&mut self, keep: impl Fn(&FieldImage) -> bool) {
        let bytes = |f: &FieldImage| {
            f.image
                .as_ref()
                .map_or(0, |i| i.width() as usize * i.height() as usize * 4)
        };
        let mut left = 0;
        self.fields.retain(|_, f| {
            let kept = keep(f);
            left += if kept { bytes(f) } else { 0 };
            kept
        });
        self.field_bytes = left;
    }

    /// Draws the letters of `glyphs`, a run's from one it has no mask of on, that it has none of, where they may be many
    /// and none wait to be come to (which these may be among).
    pub(crate) fn letters_of(&mut self, engine: &mut dyn GlyphSource, run: RunStyle, glyphs: &[GlyphPos]) {
        if glyphs.len() < 2 * A_THREAD || !self.letters.drawn.is_empty() {
            return;
        }
        self.look_afresh();
        self.want(engine, run, glyphs);
        self.letters.new += self.letters.wanted.len();
        self.letters.draw();
    }

    /// Whether a build at command `at` should look for the letters after it ([`Atlas::letters_after`]).
    #[inline]
    pub(crate) fn looks_ahead(&self, at: usize) -> bool {
        self.letters.new >= FEW && at >= self.letters.from
    }

    /// Draws the letters it has no masks or fields of in `list` from command `at` on, which is in no transform. Those in one are
    /// left for when they're come to: how big they are, and whether they're drawn from masks at all, is up to it.
    pub(crate) fn letters_after(&mut self, engine: &mut dyn GlyphSource, list: &DisplayList, at: usize) {
        self.look_afresh();
        self.letters.from = usize::MAX;
        let mut inside = 0usize;
        for (i, cmd) in list.cmds.iter().enumerate().skip(at) {
            match cmd {
                Cmd::PushTransform(_) | Cmd::PushProjection(_) => inside += 1,
                Cmd::PopTransform | Cmd::PopProjection => inside = inside.saturating_sub(1),
                Cmd::Glyphs {
                    font,
                    size,
                    skew,
                    blur,
                    stroke,
                    mask,
                    glyphs,
                    ..
                } if inside == 0 => {
                    let glyphs = &list.glyphs[glyphs.range()];
                    let fields = list.in_world || list.text_fields.draw(*size, Shown::Still, 0.0);
                    if !*mask && *blur == 0.0 && fields {
                        // One in colors of its own is drawn in them.
                        if !engine.has_color(*font) {
                            let (stroke, _) = crate::text::stroke_from(*stroke / *size, self.field_em());
                            self.want_fields(engine, *font, glyphs, [*skew, stroke]);
                        }
                    } else {
                        self.want(engine, (*font, *size, [*skew, *blur, *stroke]), glyphs);
                    }
                    if self.letters.texels > TEXELS {
                        self.letters.from = i + 1;
                        break;
                    }
                }
                _ => {}
            }
        }
        self.letters.draw();
        self.make_fields();
    }

    fn look_afresh(&mut self) {
        self.letters.seen.iter_mut().for_each(Vec::clear);
    }

    /// Adds to those wanted the letters of `glyphs` it has no masks of. Not a stroke's, nor those in colors of their
    /// own, which are few and need the engine.
    fn want(&mut self, engine: &mut dyn GlyphSource, (font, size, style): RunStyle, glyphs: &[GlyphPos]) {
        #[cfg(test)]
        if self.letters.off {
            return;
        }
        let [_, blur, stroke] = style;
        if stroke > 0.0 || engine.has_color(font) {
            return;
        }
        let face = self.face(font, size, style);
        if self.letters.seen.len() <= face {
            self.letters.seen.resize_with(face + 1, Vec::new);
        }
        let reach = match blur > 0.0 {
            true => blur_reach(blur) as f32,
            false => 0.0,
        };
        for g in glyphs {
            if self.letters.texels > TEXELS {
                break;
            }
            let (_, sub) = snap_glyph_x(g.x);
            if g.glyph as usize >= PAGES * DENSE {
                continue;
            }
            let at = g.glyph as usize * 4 + usize::from(sub & 3);
            let seen = &mut self.letters.seen[face];
            if seen.len() <= at / 64 {
                seen.resize(at / 64 + 1, 0);
            }
            let bit = 1 << (at % 64);
            if seen[at / 64] & bit != 0 {
                continue;
            }
            seen[at / 64] |= bit;
            if self.known_glyph(face, g.glyph, sub).is_some() {
                continue;
            }
            let key = glyph_mask_key(font, g.glyph, size, style, sub);
            if self.slots.contains_key(&key) || self.letters.drawn.contains_key(&key) {
                continue;
            }
            let outline = engine.outline(font, g.glyph);
            // A space's is nothing to draw.
            if outline.is_empty() {
                continue;
            }
            self.letters.texels += (size + 2.0 * reach).powi(2);
            self.letters.wanted.push(Letter {
                key,
                outline,
                mask: GlyphMask::default(),
            });
        }
    }
}
