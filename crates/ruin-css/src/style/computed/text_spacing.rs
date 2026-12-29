//! How white space is kept and lines wrap (`white-space-collapse` and `text-wrap-mode`, which `white-space` sets),
//! where words break (`overflow-wrap` and `word-break`), and the rarer text spacing, justification and
//! hyphenation properties, kept together behind a pointer.

use super::{ComputedStyle, FontVariantEmoji, Language};
use std::sync::{Arc, LazyLock};

/// Where a word too wide for its line may break (CSS `overflow-wrap`): only between words (`Normal`), anywhere in it
/// when it overflows (`BreakWord`), or that too and its clusters count for min-content sizing (`Anywhere`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverflowWrap {
    Normal,
    BreakWord,
    Anywhere,
}

/// Where words break (CSS `word-break`): between them (`Normal`), at any cluster to fill each line (`BreakAll`), or
/// as `overflow-wrap: anywhere` has it (`BreakWord`). `KeepAll` keeps runs of Chinese, Japanese and Korean whole too,
/// so that Korean breaks at its spaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WordBreak {
    Normal,
    BreakAll,
    BreakWord,
    KeepAll,
}

/// `white-space`, as its longhands `white-space-collapse` and `text-wrap-mode` set it (both inherited).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WhiteSpace {
    pub collapse: WhiteSpaceCollapse,
    /// `text-wrap-mode: wrap`: lines wrap at soft wrap opportunities.
    pub wrap: bool,
}

impl WhiteSpace {
    pub const NORMAL: WhiteSpace = WhiteSpace::of(WhiteSpaceCollapse::Collapse, true);
    pub const NOWRAP: WhiteSpace = WhiteSpace::of(WhiteSpaceCollapse::Collapse, false);
    pub const PRE: WhiteSpace = WhiteSpace::of(WhiteSpaceCollapse::Preserve, false);
    pub const PRE_WRAP: WhiteSpace = WhiteSpace::of(WhiteSpaceCollapse::Preserve, true);
    pub const PRE_LINE: WhiteSpace = WhiteSpace::of(WhiteSpaceCollapse::PreserveBreaks, true);
    pub const BREAK_SPACES: WhiteSpace = WhiteSpace::of(WhiteSpaceCollapse::BreakSpaces, true);

    const fn of(collapse: WhiteSpaceCollapse, wrap: bool) -> WhiteSpace {
        WhiteSpace { collapse, wrap }
    }

    /// Whether spaces and tabs are kept as they are, not collapsed.
    pub fn keeps_spaces(self) -> bool {
        matches!(
            self.collapse,
            WhiteSpaceCollapse::Preserve | WhiteSpaceCollapse::BreakSpaces | WhiteSpaceCollapse::PreserveSpaces
        )
    }
}

/// `white-space-collapse`: which white space is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WhiteSpaceCollapse {
    /// Runs of spaces, tabs and newlines collapse to a space.
    Collapse,
    /// All of it is removed.
    Discard,
    Preserve,
    /// Newlines are kept; other white space collapses.
    PreserveBreaks,
    /// Spaces and tabs are kept; newlines are spaces.
    PreserveSpaces,
    /// Kept, and spaces at the end of a line wrap rather than hang.
    BreakSpaces,
}

/// `text-align-last`: how a block's last line, and each before a forced break, is aligned.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextAlignLast {
    /// As `text-align` has the other lines, unless that's `justify`: then at the start.
    #[default]
    Auto,
    Start,
    End,
    Left,
    Right,
    Center,
    Justify,
}

/// `text-justify`: where justified text may be spaced apart.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextJustify {
    #[default]
    Auto,
    /// Not at all: justified lines are set at their start.
    None,
    InterWord,
    InterCharacter,
}

/// `text-wrap-style`: how wrapped lines are chosen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextWrapStyle {
    #[default]
    Auto,
    Balance,
    Pretty,
    /// As `auto` (editing doesn't move earlier lines' breaks, which `auto` already doesn't).
    Stable,
}

/// `hyphens`: where words break with a hyphen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Hyphens {
    /// Never, soft hyphens too.
    None,
    /// At soft hyphens (U+00AD, `&shy;`).
    #[default]
    Manual,
    /// As `manual`: Ruin has no hyphenation dictionaries.
    Auto,
}

/// `line-break`: how strictly lines break around Chinese and Japanese punctuation, small kana and the like.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LineBreak {
    /// As `strict`.
    #[default]
    Auto,
    /// For short lines, as in newspapers: a line may start with a small kana, an iteration mark or an ellipsis, and in
    /// Chinese and Japanese with `！`, `？`, `・` and others.
    Loose,
    /// In Chinese and Japanese a line may start with a wave dash or a double hyphen, too.
    Normal,
    /// By Unicode's rules.
    Strict,
    /// Between any two characters, which counts for min-content sizing.
    Anywhere,
}

/// How far apart tab stops are (`tab-size`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TabSize {
    /// That many spaces' advance.
    Spaces(f32),
    Px(f32),
}

/// The text spacing properties; [`ComputedStyle::text_spacing`] has them, initial where unset. All are inherited.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TextSpacing {
    /// `word-spacing` in pixels; `normal` is 0.
    pub word_spacing: f32,
    pub tab_size: TabSize,
    /// `text-indent` in pixels, and whether it's `each-line` (after each forced break too).
    pub indent: f32,
    pub indent_each_line: bool,
    pub align_last: TextAlignLast,
    pub justify: TextJustify,
    pub wrap_style: TextWrapStyle,
    pub hyphens: Hyphens,
    /// `hyphenate-character`: `None` is `auto`, a hyphen (U+2010).
    pub hyphenate_character: Option<char>,
    /// `hyphenate-limit-chars`: the least characters in a word hyphenated, before its hyphen and after (`None`
    /// for `auto`). Only automatic hyphenation heeds it, which Ruin doesn't do.
    pub hyphenate_limit_chars: [Option<u16>; 3],
    pub line_break: LineBreak,
    /// The text's language, by the nearest `lang`: not a property, but fonts and `line-break` ask.
    pub language: Language,
    /// `font-language-override`: the OpenType language system fonts draw the text in, whatever its language.
    pub language_override: Option<[u8; 4]>,
    /// `font-variant-emoji`: how characters that are both text and emoji are drawn where the text doesn't say.
    pub emoji: FontVariantEmoji,
}

impl Default for TextSpacing {
    fn default() -> TextSpacing {
        TextSpacing {
            word_spacing: 0.0,
            tab_size: TabSize::Spaces(8.0),
            indent: 0.0,
            indent_each_line: false,
            align_last: TextAlignLast::Auto,
            justify: TextJustify::Auto,
            wrap_style: TextWrapStyle::Auto,
            hyphens: Hyphens::Manual,
            hyphenate_character: None,
            hyphenate_limit_chars: [None; 3],
            line_break: LineBreak::Auto,
            language: Language::UNKNOWN,
            language_override: None,
            emoji: FontVariantEmoji::default(),
        }
    }
}

impl ComputedStyle {
    /// The text spacing properties' values.
    pub fn text_spacing(&self) -> &TextSpacing {
        static INITIAL: LazyLock<TextSpacing> = LazyLock::new(TextSpacing::default);
        self.spacing.as_deref().unwrap_or(&INITIAL)
    }

    pub(crate) fn set_text_spacing(&mut self, change: impl FnOnce(&mut TextSpacing)) {
        let mut s = self.spacing.as_deref().cloned().unwrap_or_default();
        change(&mut s);
        self.spacing = (s != TextSpacing::default()).then(|| Arc::new(s));
    }
}
