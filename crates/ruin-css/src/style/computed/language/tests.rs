
use super::*;

#[test]
fn tags_are_kept_as_far_as_they_fit() {
    for (tag, kept) in [
        ("ur", "ur"),
        (" UR-PK ", "ur-pk"),
        ("zh-Hant", "zh-hant"),
        ("zh-Hant-TW", "zh-hant"),
        ("zh-Hant-HK", "zh-hk"),
        ("sr-Latn-RS", "sr-latn"),
        ("ca-valencia", "ca"),
        ("", ""),
        ("not a tag", ""),
        ("abcdefghi", ""),
        ("en--US", "en"),
    ] {
        assert_eq!(Language::new(tag).as_str(), kept, "{tag:?}");
    }
    assert_eq!(Language::new("ur-PK").primary(), "ur");
    assert!(Language::new("ja-JP").chinese_or_japanese() && !Language::new("jam").chinese_or_japanese());
}
