//! Small capitals for a font with none of its own (CSS `font-variant-caps`): its capitals, smaller, as browsers make
//! them.

use super::*;

/// How a run's letters are small capitals (CSS `font-variant-caps`). [`TextRun::features`] asks for those its font has;
/// this makes them of its capitals where it has none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SmallCaps {
    #[default]
    None,
    /// Lower case letters as small capitals.
    Small,
    /// And upper case ones, with everything else as small.
    AllSmall,
    /// As [`SmallCaps::Small`], in petite capitals, or small ones in a font without.
    Petite,
    AllPetite,
    /// Upper case letters as small capitals, among lower case ones.
    Unicase,
}

/// How big a made small capital is, of its font's size: what browsers use.
const SCALE: f32 = 0.7;

const SMCP: [u8; 4] = *b"smcp";
const C2SC: [u8; 4] = *b"c2sc";
const PCAP: [u8; 4] = *b"pcap";
const C2PC: [u8; 4] = *b"c2pc";
const UNIC: [u8; 4] = *b"unic";

impl SmallCaps {
    /// The features a font has them by.
    fn tags(self) -> &'static [[u8; 4]] {
        match self {
            SmallCaps::None => &[],
            SmallCaps::Small => &[SMCP],
            SmallCaps::AllSmall => &[SMCP, C2SC],
            SmallCaps::Petite => &[PCAP],
            SmallCaps::AllPetite => &[PCAP, C2PC],
            SmallCaps::Unicase => &[UNIC],
        }
    }

    /// Whether character `c` is drawn small.
    fn shrinks(self, c: char) -> bool {
        match self {
            SmallCaps::None => false,
            SmallCaps::Small | SmallCaps::Petite => capital(c).is_some(),
            SmallCaps::AllSmall | SmallCaps::AllPetite => true,
            SmallCaps::Unicase => c.is_uppercase(),
        }
    }
}

/// The capital of lower case `c`, when it's one character as long: text drawn in capitals keeps its places. (A sharp s
/// isn't, and is drawn as it is.)
fn capital(c: char) -> Option<char> {
    let mut upper = c.to_uppercase();
    match (upper.next(), upper.next()) {
        (Some(u), None) if u != c && u.len_utf8() == c.len_utf8() => Some(u),
        _ => None,
    }
}

impl TextEngine {
    /// Makes the small capitals of run `r` that its font has none of: splits its spans, those from `first` on, where
    /// letters are drawn small, and puts their capitals in `text`.
    pub(crate) fn make_small_caps(
        &mut self,
        spans: &mut Vec<Span>,
        first: usize,
        text: &mut Cow<'_, str>,
        r: &TextRun,
    ) {
        let mut caps = r.spacing.caps;
        let has = |e: &mut TextEngine, caps: SmallCaps| caps.tags().iter().all(|&t| e.has_feature(r.font, t));
        if caps == SmallCaps::None || r.inline_box.is_some() || r.spacing.tab.is_some() || has(self, caps) {
            return;
        }
        // Petite capitals are the font's small ones where it has those alone.
        let small = match caps {
            SmallCaps::Petite => SmallCaps::Small,
            SmallCaps::AllPetite => SmallCaps::AllSmall,
            _ => caps,
        };
        if small != caps && has(self, small) {
            FontFeatures::new(small.tags().iter().map(|&t| (t, 1))).append_to(&mut self.shaper, r.range.clone());
            return;
        }
        caps = small;
        let Some(t) = text.get(r.range.clone()) else {
            return;
        };
        // Whole characters, with the marks on them.
        let at = r.range.start;
        let mut cuts: Vec<(usize, bool)> = Vec::new();
        let mut from = 0;
        for end in ruin_css::grapheme::all(t).map(|g| g.len()).scan(0, |n, len| {
            *n += len;
            Some(*n)
        }) {
            let shrinks = t[from..].chars().next().is_some_and(|c| caps.shrinks(c));
            if cuts.last().is_none_or(|c| c.1 != shrinks) {
                cuts.push((at + from, shrinks));
            }
            from = end;
        }
        if !cuts.iter().any(|c| c.1) {
            return;
        }
        for span in spans.split_off(first) {
            let (range, edges) = (span.range.clone(), span.edges);
            let start = spans.len();
            for (i, &(from, shrinks)) in cuts.iter().enumerate() {
                let to = cuts.get(i + 1).map_or(r.range.end, |c| c.0);
                let piece = from.max(range.start)..to.min(range.end);
                if piece.start < piece.end {
                    spans.push(Span {
                        range: piece,
                        size: if shrinks { span.size * SCALE } else { span.size },
                        edges: [0.0; 2],
                        ..span.clone()
                    });
                }
            }
            if let [first, ..] = &mut spans[start..] {
                first.edges[0] = edges[0];
            }
            if let [.., last] = &mut spans[start..] {
                last.edges[1] = edges[1];
            }
        }
        if caps != SmallCaps::Unicase {
            let capitals: String = t.chars().map(|c| capital(c).unwrap_or(c)).collect();
            text.to_mut().replace_range(r.range.clone(), &capitals);
        }
    }
}
