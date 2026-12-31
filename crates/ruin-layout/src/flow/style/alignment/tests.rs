
use super::*;
use core::mem::size_of;

// Size budget — struct = 1B keyword + 1B safety, no niche packing.
// Pre-refactor each was a single-byte enum; spec §V13 caps regression at +2B.
#[test]
fn align_types_within_size_budget() {
    assert!(
        size_of::<AlignItems>() <= 2,
        "AlignItems grew to {}",
        size_of::<AlignItems>()
    );
    assert!(
        size_of::<AlignContent>() <= 2,
        "AlignContent grew to {}",
        size_of::<AlignContent>()
    );
    assert!(size_of::<Option<AlignItems>>() <= 3);
}

#[test]
fn align_items_is_safe() {
    assert!(AlignItems::SAFE_START.is_safe());
    assert!(AlignItems::SAFE_END.is_safe());
    assert!(AlignItems::SAFE_FLEX_START.is_safe());
    assert!(AlignItems::SAFE_FLEX_END.is_safe());
    assert!(AlignItems::SAFE_CENTER.is_safe());
    assert!(!AlignItems::START.is_safe());
    assert!(!AlignItems::END.is_safe());
    assert!(!AlignItems::FLEX_START.is_safe());
    assert!(!AlignItems::FLEX_END.is_safe());
    assert!(!AlignItems::CENTER.is_safe());
    assert!(!AlignItems::BASELINE.is_safe());
    assert!(!AlignItems::STRETCH.is_safe());
    assert!(AlignItems::SAFE_SELF_START.is_safe());
    assert!(AlignItems::SAFE_SELF_END.is_safe());
    assert!(!AlignItems::SELF_START.is_safe());
    assert!(!AlignItems::SELF_END.is_safe());
    assert!(!AlignItems::NORMAL.is_safe());
}

#[test]
fn align_items_keyword_strips_safe() {
    assert_eq!(AlignItems::SAFE_START.keyword(), AlignItemsKeyword::Start);
    assert_eq!(AlignItems::SAFE_END.keyword(), AlignItemsKeyword::End);
    assert_eq!(AlignItems::SAFE_FLEX_START.keyword(), AlignItemsKeyword::FlexStart);
    assert_eq!(AlignItems::SAFE_FLEX_END.keyword(), AlignItemsKeyword::FlexEnd);
    assert_eq!(AlignItems::SAFE_CENTER.keyword(), AlignItemsKeyword::Center);
    assert_eq!(AlignItems::SAFE_SELF_START.keyword(), AlignItemsKeyword::SelfStart);
    assert_eq!(AlignItems::SAFE_SELF_END.keyword(), AlignItemsKeyword::SelfEnd);
}

#[test]
fn align_items_keyword_passthrough() {
    assert_eq!(AlignItems::START.keyword(), AlignItemsKeyword::Start);
    assert_eq!(AlignItems::STRETCH.keyword(), AlignItemsKeyword::Stretch);
    assert_eq!(AlignItems::BASELINE.keyword(), AlignItemsKeyword::Baseline);
    assert_eq!(AlignItems::FLEX_START.keyword(), AlignItemsKeyword::FlexStart);
    assert_eq!(AlignItems::NORMAL.keyword(), AlignItemsKeyword::Normal);
}

#[test]
fn align_items_default_is_normal() {
    assert_eq!(AlignItems::default(), AlignItems::NORMAL);
    assert_eq!(AlignItemsKeyword::default(), AlignItemsKeyword::Normal);
    assert_eq!(AlignmentSafety::default(), AlignmentSafety::Default);
}

#[test]
fn resolve_self_relative_inline_axis() {
    use Direction::{Ltr, Rtl};
    // Same direction: self-start == start, self-end == end
    assert_eq!(
        AlignItems::SELF_START.resolve_self_relative(Ltr, Ltr, true),
        AlignItems::START
    );
    assert_eq!(
        AlignItems::SELF_END.resolve_self_relative(Ltr, Ltr, true),
        AlignItems::END
    );
    assert_eq!(
        AlignItems::SELF_START.resolve_self_relative(Rtl, Rtl, true),
        AlignItems::START
    );
    assert_eq!(
        AlignItems::SELF_END.resolve_self_relative(Rtl, Rtl, true),
        AlignItems::END
    );
    // Opposite direction: self-start == end, self-end == start
    assert_eq!(
        AlignItems::SELF_START.resolve_self_relative(Ltr, Rtl, true),
        AlignItems::END
    );
    assert_eq!(
        AlignItems::SELF_END.resolve_self_relative(Ltr, Rtl, true),
        AlignItems::START
    );
    assert_eq!(
        AlignItems::SELF_START.resolve_self_relative(Rtl, Ltr, true),
        AlignItems::END
    );
    assert_eq!(
        AlignItems::SELF_END.resolve_self_relative(Rtl, Ltr, true),
        AlignItems::START
    );
    // Safety modifier is preserved
    assert_eq!(
        AlignItems::SAFE_SELF_START.resolve_self_relative(Ltr, Rtl, true),
        AlignItems::SAFE_END
    );
    // Other keywords are unchanged
    assert_eq!(
        AlignItems::START.resolve_self_relative(Ltr, Rtl, true),
        AlignItems::START
    );
    assert_eq!(
        AlignItems::FLEX_END.resolve_self_relative(Ltr, Rtl, true),
        AlignItems::FLEX_END
    );
    assert_eq!(
        AlignItems::NORMAL.resolve_self_relative(Ltr, Rtl, true),
        AlignItems::NORMAL
    );
}

#[test]
fn resolve_self_relative_block_axis() {
    use Direction::{Ltr, Rtl};
    // In the block axis (horizontal-tb only) direction never flips self-start/self-end
    assert_eq!(
        AlignItems::SELF_START.resolve_self_relative(Ltr, Rtl, false),
        AlignItems::START
    );
    assert_eq!(
        AlignItems::SELF_END.resolve_self_relative(Rtl, Ltr, false),
        AlignItems::END
    );
}

#[test]
fn align_content_is_safe() {
    assert!(AlignContent::SAFE_START.is_safe());
    assert!(AlignContent::SAFE_CENTER.is_safe());
    assert!(!AlignContent::SPACE_BETWEEN.is_safe());
    assert!(!AlignContent::STRETCH.is_safe());
    assert!(!AlignContent::NORMAL.is_safe());
}

#[test]
fn align_content_keyword_strips_safe() {
    assert_eq!(AlignContent::SAFE_START.keyword(), AlignContentKeyword::Start);
    assert_eq!(AlignContent::SAFE_FLEX_END.keyword(), AlignContentKeyword::FlexEnd);
    assert_eq!(AlignContent::SAFE_CENTER.keyword(), AlignContentKeyword::Center);
    assert_eq!(AlignContent::SPACE_BETWEEN.keyword(), AlignContentKeyword::SpaceBetween);
    assert_eq!(AlignContent::NORMAL.keyword(), AlignContentKeyword::Normal);
    assert_eq!(JustifyContent::NORMAL, AlignContent::NORMAL);
}

#[test]
fn align_content_keyword_reversed_swaps_start_end() {
    assert_eq!(AlignContentKeyword::Start.reversed(), AlignContentKeyword::End);
    assert_eq!(AlignContentKeyword::End.reversed(), AlignContentKeyword::Start);
    assert_eq!(AlignContentKeyword::FlexStart.reversed(), AlignContentKeyword::FlexEnd);
    assert_eq!(AlignContentKeyword::FlexEnd.reversed(), AlignContentKeyword::FlexStart);
    // Stretch reverses to End — preserves pre-refactor behaviour.
    assert_eq!(AlignContentKeyword::Stretch.reversed(), AlignContentKeyword::End);
    assert_eq!(AlignContentKeyword::Normal.reversed(), AlignContentKeyword::Normal);
    assert_eq!(AlignContentKeyword::Center.reversed(), AlignContentKeyword::Center);
    assert_eq!(
        AlignContentKeyword::SpaceBetween.reversed(),
        AlignContentKeyword::SpaceBetween
    );
    assert_eq!(
        AlignContentKeyword::SpaceEvenly.reversed(),
        AlignContentKeyword::SpaceEvenly
    );
    assert_eq!(
        AlignContentKeyword::SpaceAround.reversed(),
        AlignContentKeyword::SpaceAround
    );
}

#[test]
fn align_content_default_is_normal() {
    assert_eq!(AlignContent::default(), AlignContent::NORMAL);
    assert_eq!(JustifyContent::default(), JustifyContent::NORMAL);
}
