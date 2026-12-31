
use super::{CalcHandle, CompactLength, CompactLengthInner};

impl CompactLength {
    fn from_raw_tag(tag: usize) -> Self {
        Self(CompactLengthInner::from_tag(tag))
    }
}

const NON_PERCENTAGE_TAGS: &[usize] = &[
    CompactLength::LENGTH_TAG,
    CompactLength::AUTO_TAG,
    CompactLength::FR_TAG,
    CompactLength::MIN_CONTENT_TAG,
    CompactLength::MAX_CONTENT_TAG,
    CompactLength::FIT_CONTENT_PX_TAG,
    CompactLength::FIT_CONTENT_KEYWORD_TAG,
    CompactLength::STRETCH_TAG,
    CompactLength::CONTENT_TAG,
];
const PERCENTAGE_TAGS: &[usize] = &[CompactLength::PERCENT_TAG, CompactLength::FIT_CONTENT_PERCENT_TAG];

#[test]
fn tags_are_unique_and_fit_in_a_byte() {
    let mut all: Vec<usize> = NON_PERCENTAGE_TAGS.iter().chain(PERCENTAGE_TAGS).copied().collect();
    all.push(CompactLength::CALC_TAG);
    all.push(CompactLength::FIT_CONTENT_CALC_TAG);
    assert!(all.iter().all(|tag| *tag <= 0xFF));
    all.sort_unstable();
    all.dedup();
    assert_eq!(
        all.len(),
        NON_PERCENTAGE_TAGS.len() + PERCENTAGE_TAGS.len() + 2 * true as usize
    );
}

#[test]
fn non_pointer_tags_have_non_pointer_bit_set() {
    for tag in NON_PERCENTAGE_TAGS.iter().chain(PERCENTAGE_TAGS) {
        assert_ne!(tag & CompactLength::NON_POINTER_BIT, 0, "tag {tag:#010b}");
    }
    assert_eq!(CompactLength::CALC_TAG & CompactLength::NON_POINTER_BIT, 0);
}

#[test]
fn keyword_bits_match_predicates() {
    let all = NON_PERCENTAGE_TAGS
        .iter()
        .chain(PERCENTAGE_TAGS)
        .map(|tag| CompactLength::from_raw_tag(*tag));
    for value in all {
        let tag = value.tag();
        let is_plain = matches!(tag, CompactLength::LENGTH_TAG | CompactLength::PERCENT_TAG);
        assert_eq!(tag & CompactLength::KEYWORD_BIT == 0, is_plain, "tag {tag:#010b}");
        assert_eq!(value.is_length_or_percentage(), is_plain, "tag {tag:#010b}");
        let is_sizing_keyword = matches!(
            tag,
            CompactLength::MIN_CONTENT_TAG
                | CompactLength::MAX_CONTENT_TAG
                | CompactLength::FIT_CONTENT_KEYWORD_TAG
                | CompactLength::FIT_CONTENT_PX_TAG
                | CompactLength::FIT_CONTENT_PERCENT_TAG
                | CompactLength::STRETCH_TAG
        );
        assert_eq!(value.is_sizing_keyword(), is_sizing_keyword, "tag {tag:#010b}");
    }
    {
        assert_eq!(CompactLength::CALC_TAG & CompactLength::KEYWORD_BIT, 0);
        assert_ne!(CompactLength::FIT_CONTENT_CALC_TAG & CompactLength::KEYWORD_BIT, 0);
        assert_eq!(CompactLength::FIT_CONTENT_CALC_TAG & CompactLength::NON_POINTER_BIT, 0);
        assert_ne!(CompactLength::FIT_CONTENT_CALC_TAG & CompactLength::PERCENTAGE_BIT, 0);
    }
}

#[test]
fn percentage_bit_matches_uses_percentage() {
    for tag in NON_PERCENTAGE_TAGS {
        assert_eq!(tag & CompactLength::PERCENTAGE_BIT, 0, "tag {tag:#010b}");
    }
    for tag in PERCENTAGE_TAGS {
        assert_ne!(tag & CompactLength::PERCENTAGE_BIT, 0, "tag {tag:#010b}");
    }
    assert_ne!(CompactLength::CALC_TAG & CompactLength::PERCENTAGE_BIT, 0);

    assert!(!CompactLength::length(10.0).uses_percentage());
    assert!(!CompactLength::auto().uses_percentage());
    assert!(!CompactLength::fr(1.0).uses_percentage());
    assert!(!CompactLength::min_content().uses_percentage());
    assert!(!CompactLength::max_content().uses_percentage());
    assert!(!CompactLength::fit_content_px(10.0).uses_percentage());
    assert!(!CompactLength::fit_content_keyword().uses_percentage());
    assert!(!CompactLength::stretch().uses_percentage());
    assert!(!CompactLength::content().uses_percentage());
    assert!(CompactLength::percent(0.5).uses_percentage());
    assert!(CompactLength::fit_content_percent(0.5).uses_percentage());
}

#[test]
fn fit_content_calc_round_trips_handle() {
    let handle = CalcHandle::from_bits(0x1000);
    let value = CompactLength::fit_content_calc(handle);
    assert!(value.is_fit_content_calc());
    assert!(value.has_calc());
    assert!(!value.is_plain_calc());
    assert!(value.is_fit_content());
    assert!(value.is_sizing_keyword());
    assert!(value.is_intrinsic());
    assert!(value.is_max_or_fit_content());
    assert!(value.is_max_content_alike());
    assert!(value.uses_percentage());
    assert!(!value.is_length_or_percentage());
    assert_eq!(value.calc_value(), handle);

    let calc = CompactLength::calc(handle);
    assert!(calc.is_plain_calc());
    assert!(calc.has_calc());
    assert!(!calc.is_fit_content_calc());
    assert!(!calc.is_fit_content());
    assert!(!calc.is_sizing_keyword());
    assert!(calc.uses_percentage());
    assert!(!calc.is_length_or_percentage());
    assert!(!calc.is_auto());
    assert!(!calc.is_intrinsic());
}

#[test]
fn calc_round_trips_64_bit_integer_handle() {
    let bits = (0xDEAD_BEEF_u64 << 32) | (0x1234_5678 << 3);
    let handle = CalcHandle::from_bits(bits);
    assert_eq!(handle.to_bits(), bits);

    let value = CompactLength::calc(handle);
    assert!(value.is_plain_calc());
    assert_eq!(value.calc_value(), handle);
    assert_eq!(value.calc_value().to_bits(), bits);

    let value = CompactLength::fit_content_calc(handle);
    assert!(value.is_fit_content_calc());
    assert_eq!(value.calc_value().to_bits(), bits);
}

#[test]
fn size_and_alignment() {
    assert_eq!(size_of::<CompactLength>(), 8);
    assert_eq!(size_of::<CalcHandle>(), 8);
}
