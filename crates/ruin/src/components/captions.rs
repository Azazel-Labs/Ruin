//! Captions: what's said and heard, written over the page's bottom, for who can't hear it.

use std::sync::atomic::Ordering;

use crate::Change;
use crate::atomic::AtomicU64;
#[cfg(any(feature = "im", feature = "widgets"))]
use crate::components::countdown::Countdown;
#[cfg(any(feature = "im", feature = "widgets"))]
use crate::document::{Document, NodeId};

/// A line that's said, or a sound: see [`Captions`].
#[derive(Clone, Debug, PartialEq)]
pub struct Caption {
    text: String,
    speaker: Option<String>,
    /// Infinite for one that stays until it's dismissed.
    seconds: f64,
}

impl Caption {
    /// A caption of `text`, with nobody's name, for as long as it takes to read ([`Caption::reading_seconds`]). A sound
    /// is written in brackets: `[a door creaks]`.
    pub fn new(text: impl Into<String>) -> Caption {
        let text = text.into();
        Caption {
            seconds: Caption::reading_seconds(&text),
            speaker: None,
            text,
        }
    }

    /// Who says it: the name before the line, which the player may turn off ([`Captions::set_speakers`]).
    pub fn speaker(mut self, name: impl Into<String>) -> Caption {
        self.speaker = Some(name.into()).filter(|n| !n.is_empty());
        self
    }

    /// Shows it this long: as long as the recording of it, when that's longer than it takes to read.
    pub fn seconds(mut self, seconds: f64) -> Caption {
        if !seconds.is_nan() {
            self.seconds = seconds;
        }
        self
    }

    /// Shows it until [`Captions::dismiss`] takes it away: for a game that knows when the voice stops.
    pub fn stays(self) -> Caption {
        self.seconds(f64::INFINITY)
    }

    /// How long `text` takes to read, in seconds: 15 letters a second, 5 for the characters of Chinese, Japanese and
    /// Korean, which say more each, and at least 2 seconds.
    ///
    /// ```
    /// # use ruin::components::Caption;
    /// assert_eq!(Caption::reading_seconds("Run!"), 2.0);
    /// assert_eq!(Caption::reading_seconds("The bridge is out. We'll have to go round."), 2.8);
    /// ```
    pub fn reading_seconds(text: &str) -> f64 {
        // In fifteenths of a second.
        let of = |c: char| match c {
            '\u{1100}'..='\u{11FF}' | '\u{2E80}'..='\u{D7FF}' | '\u{F900}'..='\u{FAFF}' | '\u{20000}'..='\u{3FFFF}' => {
                3
            }
            _ => 1,
        };
        let all: u32 = text.chars().map(of).sum();
        (f64::from(all) / 15.0).max(2.0)
    }
}

impl<T: Into<String>> From<T> for Caption {
    fn from(text: T) -> Caption {
        Caption::new(text)
    }
}

/// Which caption one is, to dismiss it by: no two have the same number, which is never 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CaptionId(pub u64);

/// How big captions are: a setting for the player. Each grows with the view, and with the size the player set their
/// system's text to.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CaptionSize {
    /// Three quarters of [`CaptionSize::Medium`].
    Small,
    /// A 28th of the view's height, and at least 16 pixels.
    #[default]
    Medium,
    /// Half as big again as [`CaptionSize::Medium`].
    Large,
    /// Twice [`CaptionSize::Medium`].
    ExtraLarge,
}

impl CaptionSize {
    pub const ALL: [CaptionSize; 4] = [
        CaptionSize::Small,
        CaptionSize::Medium,
        CaptionSize::Large,
        CaptionSize::ExtraLarge,
    ];

    /// The class of captions this size.
    pub const fn class(self) -> &'static str {
        match self {
            CaptionSize::Small => "small",
            CaptionSize::Medium => "medium",
            CaptionSize::Large => "large",
            CaptionSize::ExtraLarge => "extra-large",
        }
    }
}

/// The captions an app shows, and how the player wants them: it keeps the list and adds to it as things are said, and
/// the front end that draws it takes away those whose time is up.
///
/// A screen reader isn't told of each as it comes, as who uses one hears the voice itself.
///
/// ```
/// use ruin::components::{Caption, CaptionSize, Captions};
///
/// let mut captions = Captions::new();
/// captions.set_size(CaptionSize::Large);
/// captions.show(Caption::new("The bridge is out.").speaker("Mara"));
/// let wind = captions.show(Caption::new("[wind howls]").stays());
/// captions.dismiss(wind);
/// assert_eq!(captions.len(), 1);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Captions {
    pub(crate) list: Vec<(CaptionId, Caption)>,
    paused: bool,
    wants: Wants,
}

/// How the player wants captions.
#[derive(Clone, Debug, PartialEq)]
struct Wants {
    size: CaptionSize,
    background: f32,
    speakers: bool,
    signs: Option<String>,
}

impl Default for Captions {
    fn default() -> Captions {
        Captions::new()
    }
}

impl Captions {
    /// None yet, at [`CaptionSize::Medium`], with speakers' names, on black that lets a quarter of the game through.
    pub fn new() -> Captions {
        Captions {
            list: Vec::new(),
            paused: false,
            wants: Wants {
                size: CaptionSize::default(),
                background: 0.75,
                speakers: true,
                signs: None,
            },
        }
    }

    /// Shows `caption` (a [`Caption`], or its text) under the others.
    pub fn show(&mut self, caption: impl Into<Caption>) -> CaptionId {
        // Not counted by list: an app may start a new one where another was drawn.
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let id = CaptionId(NEXT.fetch_add(1, Ordering::Relaxed));
        self.list.push((id, caption.into()));
        id
    }

    /// Takes a caption away before its time. Returns whether it was still there.
    pub fn dismiss(&mut self, id: CaptionId) -> bool {
        let before = self.list.len();
        self.list.retain(|(i, _)| *i != id);
        self.list.len() != before
    }

    /// Takes them all away.
    pub fn clear(&mut self) {
        self.list.clear();
    }

    /// How many there are.
    pub fn len(&self) -> usize {
        self.list.len()
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    /// The captions there are, the oldest first.
    pub fn iter(&self) -> impl Iterator<Item = (CaptionId, &Caption)> {
        self.list.iter().map(|(id, c)| (*id, c))
    }

    /// How big they are.
    pub fn size(&self) -> CaptionSize {
        self.wants.size
    }

    /// Makes them this big.
    pub fn set_size(&mut self, size: CaptionSize) -> Change {
        Change::when(std::mem::replace(&mut self.wants.size, size) != size)
    }

    /// How much the black behind them hides: from 0, nothing, to 1, all.
    pub fn background(&self) -> f32 {
        self.wants.background
    }

    /// Has the black behind them hide this much of the game: from 0, nothing, to 1, all. It's kept between them, and
    /// a number that isn't one changes nothing. Letters have a dark edge at any.
    pub fn set_background(&mut self, background: f32) -> Change {
        if background.is_nan() {
            return Change::Unchanged;
        }
        let background = background.clamp(0.0, 1.0);
        Change::when(std::mem::replace(&mut self.wants.background, background) != background)
    }

    /// Whether each says who speaks.
    pub fn speakers(&self) -> bool {
        self.wants.speakers
    }

    /// Shows who speaks, or only what they say.
    pub fn set_speakers(&mut self, shown: bool) -> Change {
        Change::when(std::mem::replace(&mut self.wants.speakers, shown) != shown)
    }

    /// The image shown beside them: see [`Captions::set_signs`].
    pub fn signs(&self) -> Option<&str> {
        self.wants.signs.as_deref()
    }

    /// Shows the image `name` beside the captions, for a video of someone who signs what's said, or nothing. The app
    /// draws the video's frames into that image, as it does into any other
    /// ([`Document::set_image`](crate::document::Document::set_image)).
    pub fn set_signs(&mut self, name: Option<&str>) -> Change {
        let name = name.filter(|n| !n.is_empty());
        if self.wants.signs.as_deref() == name {
            return Change::Unchanged;
        }
        self.wants.signs = name.map(str::to_owned);
        Change::Changed
    }

    /// Whether their time stands still.
    pub fn paused(&self) -> bool {
        self.paused
    }

    /// Stops the time of all of them while the game is paused, and its voices with it, or lets it go on.
    pub fn set_paused(&mut self, paused: bool) -> Change {
        Change::when(std::mem::replace(&mut self.paused, paused) != paused)
    }
}

/// Puts who says `caption` and what on `node`, its element, whose texts are `speaker` and `label`.
#[cfg(any(feature = "im", feature = "widgets"))]
pub(crate) fn write_caption(doc: &mut Document, node: NodeId, speaker: NodeId, label: NodeId, caption: &Caption) {
    let name = caption.speaker.as_deref();
    doc.set_text(speaker, name.unwrap_or_default());
    doc.set_class(node, "unnamed", name.is_none());
    doc.set_text(label, &caption.text);
}

/// What a front end keeps of the captions it draws in one place: how long each has left, and how the player wanted them.
#[cfg(any(feature = "im", feature = "widgets"))]
#[derive(Debug, Default)]
pub(crate) struct CaptionsDrawn {
    countdown: Countdown,
    wants: Option<(NodeId, Wants)>,
}

#[cfg(any(feature = "im", feature = "widgets"))]
impl CaptionsDrawn {
    /// Puts how the player wants `captions` on `node`, the element they're in, whose image is `signs`, and returns
    /// those whose time is up.
    pub(crate) fn step(
        &mut self,
        doc: &mut Document,
        node: NodeId,
        signs: NodeId,
        captions: &Captions,
    ) -> Vec<CaptionId> {
        let wants = &captions.wants;
        if self.wants.as_ref().is_none_or(|(n, w)| *n != node || w != wants) {
            for size in CaptionSize::ALL {
                doc.set_class(node, size.class(), size == wants.size);
            }
            doc.set_class(node, "no-speakers", !wants.speakers);
            doc.set_style(node, "--ru-caption-background", Some(&wants.background.to_string()));
            doc.set_attr(signs, "src", wants.signs.as_deref());
            doc.set_attr(signs, "hidden", wants.signs.is_none().then_some(""));
            self.wants = Some((node, wants.clone()));
        }
        let times = captions.list.iter().map(|(id, c)| (id.0, c.seconds));
        let up = self.countdown.step(doc, captions.paused, times);
        up.into_iter().map(CaptionId).collect()
    }
}
