//! Which characters are emoji, and the font each is drawn in: one with color glyphs, before the plain fonts that
//! have the character too.
//!
//! What's an emoji is Unicode's emoji presentation (UTS #51): a character that is one unless said otherwise, one
//! that U+FE0F says is, and what joins onto either, as flags, keycaps, skin tones and families do. Each is laid out
//! as a span of its own font, so the sequence is shaped whole. One that U+FE0E says is text is drawn in a plain font.
//! `font-variant-emoji` adds these two characters to the text where it has neither ([`said`]).

use super::glyphs::has_color;
use super::*;
use crate::style::computed::FontVariantEmoji;

/// The installed fonts emoji are drawn in, in order.
const PLATFORM: &[&str] = if cfg!(windows) {
    &["segoe ui emoji"]
} else if cfg!(target_vendor = "apple") {
    &["apple color emoji"]
} else if cfg!(target_env = "ohos") {
    &["hmos color emoji"]
} else {
    &[
        "noto color emoji",
        "twemoji",
        "twitter color emoji",
        "joypixels",
        "emoji one",
    ]
};

/// How far under where the font puts them iOS draws its own emoji, in em: their middle is 0.35 em over the baseline
/// at every size, not the font's 0.5 (measured on iOS 26.2).
const IOS_LOWERED: f64 = 0.15;

/// How far down, in em, the pictures of a font are drawn: the platform's own emoji go where the platform puts them.
pub(super) fn lowered(family: &str, system: bool) -> f64 {
    let ios = cfg!(target_os = "ios") && system && family == "apple color emoji";
    if ios { IOS_LOWERED } else { 0.0 }
}

const VS15: char = '\u{fe0e}';
const VS16: char = '\u{fe0f}';
const ZWJ: char = '\u{200d}';
const KEYCAP: char = '\u{20e3}';

/// Whether `c` is an emoji where nothing says it's text (`Emoji_Presentation`).
fn is_emoji(c: char) -> bool {
    let c = c as u32;
    // Before the table for the text of most scripts.
    if c < 0x231a || (0x2b56..0x1f004).contains(&c) {
        return false;
    }
    let i = PRESENTED.partition_point(|&(_, end)| end < c);
    PRESENTED.get(i).is_some_and(|&(start, _)| start <= c)
}

/// Whether `c` is text where nothing says it's an emoji, and can be said to be one: a digit, a heart, an arrow.
fn may_be_emoji(c: char) -> bool {
    let c = c as u32;
    let i = SAID.partition_point(|&(_, end)| end < c);
    SAID.get(i).is_some_and(|&(start, _)| start <= c)
}

/// What to add after `text`, whose last character is `style`'s with `rest` after it, so that it's drawn as `style` says:
/// U+FE0F for an emoji, U+FE0E for text, and nothing where it says itself which it is, is part of a longer emoji, or can
/// only be one of them.
pub(crate) fn said(text: &str, rest: &str, style: FontVariantEmoji) -> Option<char> {
    if style == FontVariantEmoji::default() {
        return None;
    }
    let mut before = text.chars().rev();
    let c = before.next()?;
    let (shows, may) = (is_emoji(c), may_be_emoji(c));
    if !(shows || may) || is_regional(c) || before.next() == Some(ZWJ) {
        return None;
    }
    let as_emoji = match style {
        FontVariantEmoji::EMOJI => true,
        FontVariantEmoji::TEXT => false,
        _ => shows,
    };
    match rest.chars().next() {
        Some(VS15 | VS16 | ZWJ) => None,
        Some(n) if is_skin_tone(n) && as_emoji => None,
        Some(KEYCAP) if !as_emoji => None,
        _ if as_emoji => Some(VS16),
        _ => Some(VS15),
    }
}

/// How a character that could be an emoji is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Drawn {
    Emoji,
    Text,
}

/// Half of a flag.
fn is_regional(c: char) -> bool {
    ('\u{1f1e6}'..='\u{1f1ff}').contains(&c)
}

fn is_skin_tone(c: char) -> bool {
    ('\u{1f3fb}'..='\u{1f3ff}').contains(&c)
}

/// How many bytes of the start of `t` are one emoji; `None` when it doesn't start with one.
fn emoji_at(t: &str) -> Option<usize> {
    let mut chars = t.chars().peekable();
    let c = chars.next()?;
    let mut len = c.len_utf8();
    let next = chars.peek().copied();
    if is_regional(c) {
        return next.filter(|&n| is_regional(n)).map(|n| len + n.len_utf8());
    }
    if matches!(c, '0'..='9' | '#' | '*') {
        let rest = t[1..].strip_prefix(VS16)?;
        let ring = if rest.starts_with(KEYCAP) { KEYCAP.len_utf8() } else { 0 };
        return Some(1 + VS16.len_utf8() + ring);
    }
    let after = {
        let mut it = chars.clone();
        it.next();
        it.next()
    };
    let starts = match next {
        Some(VS15) => false,
        Some(VS16) => !c.is_ascii(),
        Some(ZWJ) => is_emoji(c) || (c >= '\u{2000}' && after.is_some_and(is_emoji)),
        Some(n) if is_skin_tone(n) => c >= '\u{2000}',
        _ => is_emoji(c),
    };
    if !starts {
        return None;
    }
    while let Some(&n) = chars.peek() {
        let joins = n == VS16 || n == KEYCAP || is_skin_tone(n) || ('\u{e0020}'..='\u{e007f}').contains(&n);
        if joins {
            len += n.len_utf8();
            chars.next();
            continue;
        }
        if n != ZWJ {
            break;
        }
        // It joins another picture: an emoji, or a symbol that's text by itself.
        chars.next();
        match chars.next() {
            Some(m) if m >= '\u{2000}' && !is_regional(m) => len += n.len_utf8() + m.len_utf8(),
            _ => break,
        }
    }
    Some(len)
}

/// How many bytes of the start of `t` are a character that could be an emoji and that U+FE0E says is text; `None` when it
/// doesn't start with one.
fn text_at(t: &str) -> Option<usize> {
    let mut chars = t.chars();
    let c = chars.next()?;
    let text = chars.next() == Some(VS15) && (may_be_emoji(c) || is_emoji(c));
    text.then_some(c.len_utf8() + VS15.len_utf8())
}

/// The emoji in `text`, each as its byte range, and the characters that could be and are said to be text.
pub(super) fn emoji(text: &str) -> impl Iterator<Item = (Range<usize>, Drawn)> + '_ {
    // Every emoji has a byte from here up: the lead byte of U+2000 and past it.
    let any = text.bytes().any(|b| b >= 0xe2);
    let mut at = if any { 0 } else { text.len() };
    std::iter::from_fn(move || {
        while let Some(c) = text[at..].chars().next() {
            if let Some(len) = emoji_at(&text[at..]) {
                at += len;
                return Some((at - len..at, Drawn::Emoji));
            }
            if let Some(len) = text_at(&text[at..]) {
                at += len;
                return Some((at - len..at, Drawn::Text));
            }
            at += c.len_utf8();
        }
        None
    })
}

impl TextEngine {
    /// Splits `spans` of `text` so each emoji is one of its own, in the font it's drawn in, added to the fonts
    /// `ids` lists; those no font has in color stay in their spans. What's said to be text is split from a font of
    /// pictures likewise, where a plain one has it.
    pub(crate) fn split_emoji(&mut self, text: &str, ids: &mut Vec<FontId>, spans: &mut Vec<Span>) {
        let mut found = emoji(text).peekable();
        if found.peek().is_none() {
            return;
        }
        let whole = std::mem::take(spans);
        for span in whole {
            while found.peek().is_some_and(|(e, _)| e.start < span.range.start) {
                found.next();
            }
            let first = spans.len();
            let mut from = span.range.start;
            let mut piece = |range: Range<usize>, fonts: usize| {
                spans.push(Span {
                    range,
                    fonts,
                    edges: [0.0; 2],
                    ..span.clone()
                });
            };
            while let Some((e, drawn)) = found.next_if(|(e, _)| e.end <= span.range.end) {
                if span.inline_box.is_some() {
                    continue;
                }
                let (of, shown) = (ids[span.fonts], &text[e.clone()]);
                let font = match drawn {
                    Drawn::Emoji => self.emoji_font(of, shown),
                    Drawn::Text => shown.chars().next().and_then(|c| self.plain_font(of, c)),
                };
                let Some(font) = font else { continue };
                let k = ids.iter().position(|&f| f == font).unwrap_or_else(|| {
                    ids.push(font);
                    ids.len() - 1
                });
                if k == span.fonts {
                    continue;
                }
                if from < e.start {
                    piece(from..e.start, span.fonts);
                }
                from = e.end;
                piece(e, k);
            }
            if from < span.range.end || spans.len() == first {
                spans.push(Span {
                    range: from..span.range.end,
                    edges: [0.0; 2],
                    ..span.clone()
                });
            }
            spans[first].edges[0] = span.edges[0];
            spans.last_mut().expect("a span").edges[1] = span.edges[1];
        }
    }

    /// The font `emoji`, in text in `font`, is drawn in; `None` when none has it in color, or when `font` is one
    /// the page brought that has it its own way.
    fn emoji_font(&mut self, font: FontId, emoji: &str) -> Option<FontId> {
        let draws = |e: &TextEngine, f: FontId| {
            emoji
                .chars()
                .all(|c| matches!(c, VS16 | ZWJ | '\u{e0020}'..='\u{e007f}') || e.draws(f, c))
        };
        let own = std::iter::once(font).chain(self.segments_of(font).iter().copied());
        for f in own {
            let (face, _) = self.instance_of[f.0 as usize];
            let brought = face != self.builtin && !self.faces[face].system;
            if (self.glyphs.has_color(f) || brought && !emoji.contains(VS16)) && draws(self, f) {
                return self.glyphs.has_color(f).then_some(f);
            }
        }
        let fonts = match self.emoji_fonts.take() {
            Some(fonts) => fonts,
            None => self.find_emoji_fonts(),
        };
        let found = fonts.iter().copied().find(|&f| draws(self, f));
        self.emoji_fonts = Some(fonts);
        found.map(|f| self.adjusted_like(font, f))
    }

    /// The font `c`, in text in `font` and said to be text, is drawn in where that would be a color picture: `None` when it
    /// wouldn't, or no other font has the character.
    fn plain_font(&mut self, font: FontId, c: char) -> Option<FontId> {
        let builtin = self.instance(self.builtin, 400);
        let own = std::iter::once(font).chain(self.segments_of(font).iter().copied());
        let own: Vec<FontId> = own.chain([builtin]).filter(|&f| self.draws(f, c)).collect();
        if own.first().is_some_and(|&f| !self.glyphs.has_color(f)) {
            return None;
        }
        let plain = |e: &TextEngine, f: FontId| !e.glyphs.has_color(f) && e.draws(f, c);
        if let Some(&f) = own.iter().find(|&&f| plain(self, f)) {
            return Some(f);
        }
        let known = self.added_fallbacks.iter().chain(&self.fallback_fonts).copied();
        let mut found = known.into_iter().find(|&f| plain(self, f));
        while found.is_none() && self.system_fonts {
            found = Some(self.next_fallback()?).filter(|&f| plain(self, f));
        }
        found.map(|f| self.adjusted_like(font, f))
    }

    /// The fonts with color glyphs: those added for families, newest first, then those added as fallbacks, then
    /// the platform's when installed fonts are used.
    fn find_emoji_fonts(&mut self) -> Vec<FontId> {
        let named = (0..self.faces.len()).rev().filter(|&i| {
            let f = &self.faces[i];
            i != self.builtin && !f.system && !f.family.is_empty()
        });
        let mut faces: Vec<usize> = named.collect();
        faces.extend(self.added_fallbacks.iter().map(|f| self.instance_of[f.0 as usize].0));
        if self.system_fonts {
            for name in PLATFORM {
                if self.load_system(name) {
                    faces.extend(self.registered_face(name, tuned::Wanted::REGULAR));
                }
            }
        }
        let mut fonts = Vec::new();
        for i in faces {
            if has_color(&self.faces[i].data, self.faces[i].index) {
                fonts.push(self.tuned(i, tuned::Wanted::REGULAR, &FontDetails::default(), None).0);
            }
        }
        fonts
    }
}

/// The characters that are emoji by themselves (`Emoji_Presentation` in Unicode 16's emoji-data.txt).
#[rustfmt::skip]
const PRESENTED: &[(u32, u32)] = &[
    (0x231a, 0x231b), (0x23e9, 0x23ec), (0x23f0, 0x23f0), (0x23f3, 0x23f3), (0x25fd, 0x25fe), (0x2614, 0x2615),
    (0x2648, 0x2653), (0x267f, 0x267f), (0x2693, 0x2693), (0x26a1, 0x26a1), (0x26aa, 0x26ab), (0x26bd, 0x26be),
    (0x26c4, 0x26c5), (0x26ce, 0x26ce), (0x26d4, 0x26d4), (0x26ea, 0x26ea), (0x26f2, 0x26f3), (0x26f5, 0x26f5),
    (0x26fa, 0x26fa), (0x26fd, 0x26fd), (0x2705, 0x2705), (0x270a, 0x270b), (0x2728, 0x2728), (0x274c, 0x274c),
    (0x274e, 0x274e), (0x2753, 0x2755), (0x2757, 0x2757), (0x2795, 0x2797), (0x27b0, 0x27b0), (0x27bf, 0x27bf),
    (0x2b1b, 0x2b1c), (0x2b50, 0x2b50), (0x2b55, 0x2b55), (0x1f004, 0x1f004), (0x1f0cf, 0x1f0cf), (0x1f18e, 0x1f18e),
    (0x1f191, 0x1f19a), (0x1f1e6, 0x1f1ff), (0x1f201, 0x1f201), (0x1f21a, 0x1f21a), (0x1f22f, 0x1f22f),
    (0x1f232, 0x1f236), (0x1f238, 0x1f23a), (0x1f250, 0x1f251), (0x1f300, 0x1f320), (0x1f32d, 0x1f335),
    (0x1f337, 0x1f37c), (0x1f37e, 0x1f393), (0x1f3a0, 0x1f3ca), (0x1f3cf, 0x1f3d3), (0x1f3e0, 0x1f3f0),
    (0x1f3f4, 0x1f3f4), (0x1f3f8, 0x1f43e), (0x1f440, 0x1f440), (0x1f442, 0x1f4fc), (0x1f4ff, 0x1f53d),
    (0x1f54b, 0x1f54e), (0x1f550, 0x1f567), (0x1f57a, 0x1f57a), (0x1f595, 0x1f596), (0x1f5a4, 0x1f5a4),
    (0x1f5fb, 0x1f64f), (0x1f680, 0x1f6c5), (0x1f6cc, 0x1f6cc), (0x1f6d0, 0x1f6d2), (0x1f6d5, 0x1f6d7),
    (0x1f6dc, 0x1f6df), (0x1f6eb, 0x1f6ec), (0x1f6f4, 0x1f6fc), (0x1f7e0, 0x1f7eb), (0x1f7f0, 0x1f7f0),
    (0x1f90c, 0x1f93a), (0x1f93c, 0x1f945), (0x1f947, 0x1f9ff), (0x1fa70, 0x1fa7c), (0x1fa80, 0x1fa89),
    (0x1fa8f, 0x1fac6), (0x1face, 0x1fadc), (0x1fadf, 0x1fae9), (0x1faf0, 0x1faf8),
];

/// The characters that are emoji only where they're said to be (`Emoji` without `Emoji_Presentation`).
#[rustfmt::skip]
const SAID: &[(u32, u32)] = &[
    (0x23, 0x23), (0x2a, 0x2a), (0x30, 0x39), (0xa9, 0xa9), (0xae, 0xae), (0x203c, 0x203c), (0x2049, 0x2049),
    (0x2122, 0x2122), (0x2139, 0x2139), (0x2194, 0x2199), (0x21a9, 0x21aa), (0x2328, 0x2328), (0x23cf, 0x23cf),
    (0x23ed, 0x23ef), (0x23f1, 0x23f2), (0x23f8, 0x23fa), (0x24c2, 0x24c2), (0x25aa, 0x25ab), (0x25b6, 0x25b6),
    (0x25c0, 0x25c0), (0x25fb, 0x25fc), (0x2600, 0x2604), (0x260e, 0x260e), (0x2611, 0x2611), (0x2618, 0x2618),
    (0x261d, 0x261d), (0x2620, 0x2620), (0x2622, 0x2623), (0x2626, 0x2626), (0x262a, 0x262a), (0x262e, 0x262f),
    (0x2638, 0x263a), (0x2640, 0x2640), (0x2642, 0x2642), (0x265f, 0x2660), (0x2663, 0x2663), (0x2665, 0x2666),
    (0x2668, 0x2668), (0x267b, 0x267b), (0x267e, 0x267e), (0x2692, 0x2692), (0x2694, 0x2697), (0x2699, 0x2699),
    (0x269b, 0x269c), (0x26a0, 0x26a0), (0x26a7, 0x26a7), (0x26b0, 0x26b1), (0x26c8, 0x26c8), (0x26cf, 0x26cf),
    (0x26d1, 0x26d1), (0x26d3, 0x26d3), (0x26e9, 0x26e9), (0x26f0, 0x26f1), (0x26f4, 0x26f4), (0x26f7, 0x26f9),
    (0x2702, 0x2702), (0x2708, 0x2709), (0x270c, 0x270d), (0x270f, 0x270f), (0x2712, 0x2712), (0x2714, 0x2714),
    (0x2716, 0x2716), (0x271d, 0x271d), (0x2721, 0x2721), (0x2733, 0x2734), (0x2744, 0x2744), (0x2747, 0x2747),
    (0x2763, 0x2764), (0x27a1, 0x27a1), (0x2934, 0x2935), (0x2b05, 0x2b07), (0x3030, 0x3030), (0x303d, 0x303d),
    (0x3297, 0x3297), (0x3299, 0x3299), (0x1f170, 0x1f171), (0x1f17e, 0x1f17f), (0x1f202, 0x1f202),
    (0x1f237, 0x1f237), (0x1f321, 0x1f321), (0x1f324, 0x1f32c), (0x1f336, 0x1f336), (0x1f37d, 0x1f37d),
    (0x1f396, 0x1f397), (0x1f399, 0x1f39b), (0x1f39e, 0x1f39f), (0x1f3cb, 0x1f3ce), (0x1f3d4, 0x1f3df),
    (0x1f3f3, 0x1f3f3), (0x1f3f5, 0x1f3f5), (0x1f3f7, 0x1f3f7), (0x1f43f, 0x1f43f), (0x1f441, 0x1f441),
    (0x1f4fd, 0x1f4fd), (0x1f549, 0x1f54a), (0x1f56f, 0x1f570), (0x1f573, 0x1f579), (0x1f587, 0x1f587),
    (0x1f58a, 0x1f58d), (0x1f590, 0x1f590), (0x1f5a5, 0x1f5a5), (0x1f5a8, 0x1f5a8), (0x1f5b1, 0x1f5b2),
    (0x1f5bc, 0x1f5bc), (0x1f5c2, 0x1f5c4), (0x1f5d1, 0x1f5d3), (0x1f5dc, 0x1f5de), (0x1f5e1, 0x1f5e1),
    (0x1f5e3, 0x1f5e3), (0x1f5e8, 0x1f5e8), (0x1f5ef, 0x1f5ef), (0x1f5f3, 0x1f5f3), (0x1f5fa, 0x1f5fa),
    (0x1f6cb, 0x1f6cb), (0x1f6cd, 0x1f6cf), (0x1f6e0, 0x1f6e5), (0x1f6e9, 0x1f6e9), (0x1f6f0, 0x1f6f0),
    (0x1f6f3, 0x1f6f3),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::computed::FontStyle;

    const EMOJI: &[u8] = include_bytes!("../../../ruin/fonts/emoji/Emoji.ttf");
    const FAMILY: &str = "\u{1f469}\u{200d}\u{1f680}";
    const FLAG: &str = "\u{1f1eb}\u{1f1f7}";
    const KEYCAP_ONE: &str = "1\u{fe0f}\u{20e3}";
    const TONED: &str = "\u{1f44d}\u{1f3fd}";

    fn found(text: &str) -> Vec<&str> {
        let emoji = emoji(text).filter(|(_, drawn)| *drawn == Drawn::Emoji);
        emoji.map(|(r, _)| &text[r]).collect()
    }

    /// `text` with what `style` adds to it, `E` for U+FE0F and `T` for U+FE0E.
    fn says(text: &str, style: FontVariantEmoji) -> String {
        let mut out = String::new();
        let mut chars = text.chars();
        while let Some(c) = chars.next() {
            out.push(c);
            out.extend(said(&out, chars.as_str(), style));
        }
        out.replace(VS16, "E").replace(VS15, "T")
    }

    #[test]
    fn a_style_says_what_the_text_does_not() {
        use FontVariantEmoji as S;
        let text = "1 \u{2764} \u{a9} \u{1f600} a\u{2713}";
        assert_eq!(says(text, S::default()), text);
        assert_eq!(says(text, S::EMOJI), "1E \u{2764}E \u{a9}E \u{1f600}E a\u{2713}");
        assert_eq!(says(text, S::TEXT), "1T \u{2764}T \u{a9}T \u{1f600}T a\u{2713}");
        assert_eq!(says(text, S::UNICODE), "1T \u{2764}T \u{a9}T \u{1f600}E a\u{2713}");
        // What says so itself, and emoji of several characters.
        for whole in ["\u{2764}\u{fe0e}", "\u{2764}\u{fe0f}", FAMILY, FLAG, KEYCAP_ONE] {
            for style in [S::EMOJI, S::TEXT, S::UNICODE] {
                assert_eq!(says(whole, style), says(whole, S::default()), "{style:?}");
            }
        }
        assert_eq!(says("1\u{20e3}", S::EMOJI), "1E\u{20e3}");
        // Said after the skin tone, as a font without the emoji may have its first character.
        assert_eq!(says(TONED, S::EMOJI), format!("{TONED}E"));
        assert_eq!(says(TONED, S::UNICODE), format!("{TONED}E"));
        assert_eq!(found("1\u{fe0f}2"), ["1\u{fe0f}"]);
    }

    #[test]
    fn finds_emoji_whole_and_leaves_text_alone() {
        assert_eq!(found("no emoji: 1 # \u{e9} \u{4e2d}\u{6587} \u{2713} \u{a9}"), [""; 0]);
        let text = format!("a\u{1f600}b {FAMILY}{FLAG}{FLAG} {KEYCAP_ONE}1 {TONED}");
        assert_eq!(found(&text), ["\u{1f600}", FAMILY, FLAG, FLAG, KEYCAP_ONE, TONED]);
        // A heart is text unless it's said to be an emoji, a smile an emoji unless it's said to be text.
        assert_eq!(found("\u{2764} \u{2764}\u{fe0e} \u{1f600}\u{fe0e}"), [""; 0]);
        assert_eq!(found("\u{2764}\u{fe0f}"), ["\u{2764}\u{fe0f}"]);
        // A heart on fire, with and without the character that says it's one.
        assert_eq!(found("\u{2764}\u{fe0f}\u{200d}\u{1f525}").len(), 1);
        assert_eq!(found("\u{2764}\u{200d}\u{1f525}").len(), 1);
        // A symbol joined on, Scotland's flag, and what's cut off.
        assert_eq!(found("\u{1f9d1}\u{200d}\u{2695}\u{fe0f}!").len(), 1);
        let scotland = "\u{1f3f4}\u{e0067}\u{e0062}\u{e0073}\u{e0063}\u{e0074}\u{e007f}";
        assert_eq!(found(scotland), [scotland]);
        assert_eq!(found("\u{1f1eb} \u{fe0f}\u{200d}"), [""; 0]);
        assert_eq!(found("\u{1f469}\u{200d}"), ["\u{1f469}"]);
        assert_eq!(found("\u{1f469}\u{200d}a"), ["\u{1f469}"]);
    }

    /// `text` laid out in one run of `family`, with inline edges.
    fn lay(e: &mut TextEngine, text: &str, family: &str) -> (Paragraph, FontId) {
        let font = e.choose(&[Arc::from(family)], 400, FontStyle::Normal).font;
        let mut runs = crate::text::tests::run(e, text, 10.0);
        (runs[0].font, runs[0].edges) = (font, [3.0, 4.0]);
        (e.layout(text, &runs, &crate::text::tests::unwrapped()), font)
    }

    #[test]
    fn emoji_take_a_color_font_and_are_shaped_whole() {
        let mut e = TextEngine::new();
        let text = format!("1a{FAMILY}{FLAG}{KEYCAP_ONE}{TONED}\u{1f600}b");
        lay(&mut e, &text, "inter");
        assert!(e.add_fallback_face(&FallbackFont::new(EMOJI.to_vec())));
        let (p, inter) = lay(&mut e, &text, "inter");
        let shown: Vec<_> = p.glyphs.iter().filter(|g| g.advance > 0.0).collect();
        assert_eq!(shown.len(), 8, "{shown:?}");
        let emoji = shown[2].font;
        assert_ne!(emoji, inter);
        assert!(e.has_color(emoji) && !e.has_color(inter));
        for (i, g) in shown.iter().enumerate() {
            assert_eq!(g.font, if (2..7).contains(&i) { emoji } else { inter }, "glyph {i}");
            assert!(e.color_art(g.font, g.glyph, [0; 4]).is_some() == (g.font == emoji));
        }
        // The run's edges are at its ends alone.
        assert!((shown[0].x - 3.0).abs() < 1e-3);
        assert!((p.lines[0].width - (shown[7].x + shown[7].advance + 4.0)).abs() < 1e-3);
    }

    #[test]
    fn only_the_phones_own_emoji_are_lowered() {
        let own = lowered("apple color emoji", true);
        assert_eq!(own, if cfg!(target_os = "ios") { IOS_LOWERED } else { 0.0 });
        assert_eq!(lowered("apple color emoji", false), 0.0, "one the page brought");
        assert_eq!(lowered("noto color emoji", true), 0.0);
    }

    #[test]
    fn a_font_the_page_chose_keeps_its_emoji() {
        let mut e = TextEngine::new();
        e.add_face("mine", EMOJI.to_vec(), FaceInfo::default()).unwrap();
        // It draws what it has, digits too, and a page that chose another font finds its emoji all the same.
        let (p, mine) = lay(&mut e, "1\u{1f600}", "mine");
        assert!(p.glyphs.iter().all(|g| g.font == mine));
        let (p, inter) = lay(&mut e, "1\u{1f600}", "inter");
        assert_eq!((p.glyphs[0].font, p.glyphs[1].font), (inter, mine));
        // A heart that says it's an emoji is one.
        let text = "\u{2764}\u{2764}\u{fe0f}";
        let (p, _) = lay(&mut e, text, "inter");
        assert_eq!(p.glyphs.last().unwrap().font, mine);
        // With no color font, text is as it was.
        let (p, inter) = lay(&mut TextEngine::new(), "a\u{1f600}", "inter");
        assert!(p.glyphs.iter().all(|g| g.font == inter));
    }
}
