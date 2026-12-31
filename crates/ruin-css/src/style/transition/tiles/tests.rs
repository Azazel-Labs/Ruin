
use super::*;
use crate::style::transition::clip::unitless;

fn places(list: &[Length]) -> Arc<[ClipLength]> {
    list.iter().map(|&l| ClipLength::of(l, &unitless())).collect()
}

fn sizes_of(list: &[BgSize]) -> Arc<[TileSize]> {
    sizes(&Some(list.into()), &unitless())
}

#[test]
fn places_mix_layer_by_layer() {
    let (a, b) = (
        places(&[Length::Px(10.0), Length::Percent(50.0)]),
        places(&[Length::Percent(100.0)]),
    );
    let at = |v: &[ClipLength]| v.iter().map(|l| l.resolve(200.0)).collect::<Vec<_>>();
    assert_eq!(at(&mix_positions(&a, &b, 0.5)), [105.0, 150.0]);
    // Two and three come to six.
    let c = places(&[0.0, 10.0, 20.0].map(Length::Px));
    assert_eq!(mix_positions(&a, &c, 0.5).len(), 6);
    assert_eq!(at(&add_positions(&a, &b)), [210.0, 300.0]);
    assert!(positions_interpolate(&a, &c));
}

#[test]
fn sizes_mix_when_each_side_has_a_length() {
    let px = |w: f32, h: f32| BgSize::Size(Some(Length::Px(w)), Some(Length::Px(h)));
    let half = BgSize::Size(Some(Length::Percent(50.0)), None);
    let whole = BgSize::Size(Some(Length::Percent(100.0)), None);
    let mid = |a, b, e| mix_sizes(&sizes_of(&[a]), &sizes_of(&[b]), e)[0].resolve((80.0, 60.0));
    assert_eq!(mid(px(10.0, 20.0), px(30.0, 0.0), 0.5), px(20.0, 10.0));
    assert_eq!(mid(half, whole, 0.5), BgSize::Size(Some(Length::Px(60.0)), None));
    // Never less than nothing.
    assert_eq!(mid(px(10.0, 20.0), px(30.0, 0.0), 1.5), px(40.0, 0.0));
    for (a, b) in [(BgSize::Cover, half), (BgSize::AUTO, half), (px(1.0, 1.0), half)] {
        assert!(!sizes_interpolate(&sizes_of(&[a]), &sizes_of(&[b])));
        assert_eq!(mix_sizes(&sizes_of(&[a]), &sizes_of(&[b]), 0.4), sizes_of(&[a]));
        assert_eq!(mix_sizes(&sizes_of(&[a]), &sizes_of(&[b]), 0.5), sizes_of(&[b]));
    }
    assert!(sizes_interpolate(
        &sizes_of(&[BgSize::Cover]),
        &sizes_of(&[BgSize::Cover])
    ));
}
