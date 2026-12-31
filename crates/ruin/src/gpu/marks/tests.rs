
#[test]
fn every_kind_is_listed() {
    use crate::render::PassKind;
    for k in super::KINDS {
        assert!(!k.name().is_empty());
    }
    assert_eq!(super::KINDS.iter().filter(|&&k| k == PassKind::Root).count(), 1);
}
