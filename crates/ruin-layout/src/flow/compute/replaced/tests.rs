
use super::*;

/// Each row of CSS 2's table of what a minimum and a maximum make of a picture's size, for one 200 by 100.
#[test]
fn a_picture_keeps_its_shape_between_its_limits() {
    let natural = Size {
        width: 200.0,
        height: 100.0,
    };
    let size = |w: f32, h: f32| Size {
        width: (w > 0.0).then_some(w),
        height: (h > 0.0).then_some(h),
    };
    for (min, max, used) in [
        ((0.0, 0.0), (0.0, 0.0), (200.0, 100.0)),
        ((0.0, 0.0), (100.0, 0.0), (100.0, 50.0)),
        ((0.0, 80.0), (100.0, 0.0), (100.0, 80.0)),
        ((300.0, 0.0), (0.0, 0.0), (300.0, 150.0)),
        ((300.0, 0.0), (0.0, 120.0), (300.0, 120.0)),
        ((0.0, 0.0), (0.0, 50.0), (100.0, 50.0)),
        ((150.0, 0.0), (0.0, 50.0), (150.0, 50.0)),
        ((0.0, 200.0), (0.0, 0.0), (400.0, 200.0)),
        ((0.0, 200.0), (250.0, 0.0), (250.0, 200.0)),
        ((0.0, 0.0), (100.0, 40.0), (80.0, 40.0)),
        ((0.0, 0.0), (60.0, 40.0), (60.0, 30.0)),
        ((300.0, 120.0), (0.0, 0.0), (300.0, 150.0)),
        ((250.0, 200.0), (0.0, 0.0), (400.0, 200.0)),
        ((300.0, 0.0), (0.0, 50.0), (300.0, 50.0)),
        ((0.0, 300.0), (50.0, 0.0), (50.0, 300.0)),
        // The minimum over the maximum.
        ((300.0, 0.0), (100.0, 0.0), (300.0, 150.0)),
    ] {
        let got = used_size(Size::NONE, size(min.0, min.1), size(max.0, max.1), natural, Some(2.0));
        assert_eq!((got.width, got.height), used, "{min:?} {max:?}");
    }
    let used = |s, max, ratio| used_size(s, Size::NONE, max, natural, ratio);
    assert_eq!(used(size(160.0, 0.0), size(80.0, 0.0), Some(2.0)).height, 40.0);
    assert_eq!(used(size(0.0, 160.0), size(0.0, 80.0), Some(2.0)).width, 160.0);
    // At its own size it's exactly that.
    let odd = Size {
        width: 13.0,
        height: 11.0,
    };
    let whole = used_size(Size::NONE, Size::NONE, Size::NONE, odd, Some(13.0 / 11.0));
    assert_eq!((whole.width, whole.height), (13.0, 11.0));
    // Without proportions each side is on its own.
    assert_eq!(used(size(160.0, 0.0), size(80.0, 0.0), None).height, 100.0);
}
