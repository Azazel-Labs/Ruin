//! What the text spacing properties make of a leaf: how its lines are aligned and justified, how its words and
//! tabs are spaced and where it hyphenates (its runs' [`crate::text::RunSpacing`]), and its first line's indent.

use super::*;
use crate::style::computed::WritingMode;
use crate::style::computed::{
    Hyphens, TabSize, TextAlignLast, TextCombine, TextJustify, TextOrientation, TextWrapStyle,
};
use crate::text::{Justify, JustifyBy, LineAlign};

/// How a block with `style` aligns its lines (`text-align`, `text-align-last` and `text-justify`), its sides
/// resolved by its direction.
pub(crate) fn line_align(style: &ComputedStyle, rtl: bool) -> crate::text::TextAlign {
    let (start, end) = if rtl {
        (LineAlign::Right, LineAlign::Left)
    } else {
        (LineAlign::Left, LineAlign::Right)
    };
    let spacing = style.text_spacing();
    let mut lines = match style.text_align {
        TextAlign::Left | TextAlign::LegacyLeft => LineAlign::Left,
        TextAlign::Right | TextAlign::LegacyRight => LineAlign::Right,
        TextAlign::Center | TextAlign::LegacyCenter => LineAlign::Center,
        TextAlign::Start => start,
        TextAlign::End => end,
        TextAlign::Justify => LineAlign::Justify,
    };
    let mut last = match spacing.align_last {
        TextAlignLast::Auto if lines == LineAlign::Justify => start,
        TextAlignLast::Auto => lines,
        TextAlignLast::Start => start,
        TextAlignLast::End => end,
        TextAlignLast::Left => LineAlign::Left,
        TextAlignLast::Right => LineAlign::Right,
        TextAlignLast::Center => LineAlign::Center,
        TextAlignLast::Justify => LineAlign::Justify,
    };
    // Justification turned off sets lines to justify at their start.
    if spacing.justify == TextJustify::None {
        for a in [&mut lines, &mut last] {
            if *a == LineAlign::Justify {
                *a = start;
            }
        }
    }
    match (lines, last) {
        (LineAlign::Left, LineAlign::Left) => crate::text::TextAlign::Left,
        (LineAlign::Right, LineAlign::Right) => crate::text::TextAlign::Right,
        (LineAlign::Center, LineAlign::Center) => crate::text::TextAlign::Center,
        _ => crate::text::TextAlign::Justify(Justify {
            lines,
            last,
            start,
            by: match spacing.justify {
                TextJustify::InterWord => JustifyBy::Words,
                TextJustify::InterCharacter => JustifyBy::Characters,
                TextJustify::Auto | TextJustify::None => JustifyBy::Auto,
            },
        }),
    }
}

/// How a block with `style` balances its wrapped lines.
pub(crate) fn wrap_style(style: &ComputedStyle) -> crate::text::WrapStyle {
    match style.text_spacing().wrap_style {
        TextWrapStyle::Balance => crate::text::WrapStyle::Balance,
        TextWrapStyle::Pretty => crate::text::WrapStyle::Pretty,
        TextWrapStyle::Auto | TextWrapStyle::Stable => crate::text::WrapStyle::Auto,
    }
}

/// How the text of an element with `style` is spaced and hyphenated: its tab size is kept for the runs of its
/// tabs (see [`InlineBuilder::finish_into`]).
pub(crate) fn run_spacing(style: &ComputedStyle) -> crate::text::RunSpacing {
    use crate::text::{LineBreaking, Strictness, WordBreaking};
    let spacing = style.text_spacing();
    crate::text::RunSpacing {
        breaking: crate::text::Breaking::from(LineBreaking {
            strictness: match spacing.line_break {
                LineBreak::Loose => Strictness::Loose,
                LineBreak::Normal => Strictness::Normal,
                // `anywhere` breaks words, too (see [`Words`]).
                LineBreak::Auto | LineBreak::Strict | LineBreak::Anywhere => Strictness::Strict,
            },
            words: match style.word_break {
                WordBreak::Normal | WordBreak::BreakWord | WordBreak::Manual => WordBreaking::Normal,
                WordBreak::KeepAll => WordBreaking::KeepAll,
                WordBreak::BreakAll => WordBreaking::BreakAll,
            },
            // Only where it's asked for, so that text in any language is shaped once.
            chinese_or_japanese: spacing.language.chinese_or_japanese()
                && matches!(spacing.line_break, LineBreak::Loose | LineBreak::Normal),
        })
        .manual(
            matches!(style.word_break, WordBreak::Manual | WordBreak::KeepAll)
                && spacing.line_break != LineBreak::Anywhere,
        )
        .anywhere(spacing.line_break == LineBreak::Anywhere),
        word: spacing.word_spacing,
        tab: Some(match spacing.tab_size {
            TabSize::Spaces(n) => crate::text::TabSize::Spaces(n),
            TabSize::Px(px) => crate::text::TabSize::Px(px),
        }),
        nowrap: !style.white_space.wrap,
        ends_at_break: false,
        hyphen: match spacing.hyphens {
            Hyphens::None => None,
            // Without dictionaries, `auto` breaks only where `manual` does.
            Hyphens::Manual | Hyphens::Auto => Some(spacing.hyphenate_character.unwrap_or('\u{2010}')),
        },
        standing: Default::default(),
    }
}

/// How the characters of an element with `style` stand, in a block whose writing mode is `mode`: an inline element's
/// lines are its block's.
pub(crate) fn standing(style: &ComputedStyle, mode: WritingMode) -> crate::text::Standing {
    use crate::text::Standing;
    if !mode.is_vertical() || mode.is_sideways() {
        return Standing::Along;
    }
    match (style.text_combine, style.text_orientation) {
        (TextCombine::All, _) => Standing::Combined,
        (_, TextOrientation::Mixed) => Standing::Mixed,
        (_, TextOrientation::Upright) => Standing::Upright,
        (_, TextOrientation::Sideways) => Standing::Along,
    }
}

/// Indents the first line of `runs` (a leaf's, of `text`) `by` its block's `text-indent`, if it's the block's `first`
/// line, and with `each` (`each-line`) each line after a forced break too: as a start edge of the run there, which lines
/// break around as they do an inline element's padding.
pub(crate) fn indent(runs: &mut Few<TextRun>, text: &str, by: f32, first: bool, each: bool) {
    if by == 0.0 {
        return;
    }
    if first && let Some(r) = runs.first_mut() {
        r.edges[0] += by;
    }
    if !each || !text.contains('\n') {
        return;
    }
    let mut split: Vec<TextRun> = Vec::with_capacity(runs.len() + 1);
    for r in runs.iter() {
        let mut r = r.clone();
        let base = r.range.start;
        for (i, _) in text[r.range.clone()].match_indices('\n') {
            let at = base + i + 1;
            if at >= r.range.end {
                break;
            }
            let mut head = r.clone();
            head.range.end = at;
            head.edges[1] = 0.0;
            split.push(head);
            r.range.start = at;
            r.edges[0] = 0.0;
        }
        split.push(r);
    }
    for r in &mut split {
        if r.range.start > 0 && text[..r.range.start].ends_with('\n') {
            r.edges[0] += by;
        }
    }
    runs.clear();
    runs.extend(split);
}
