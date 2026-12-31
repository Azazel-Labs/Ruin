
use super::*;

#[test]
fn shorter_lists_pad_with_function_identities_in_order() {
    let none: Arc<[FilterValue]> = Arc::from([]);
    let filters: Arc<[FilterValue]> = Arc::from([
        FilterValue::Blur(8.0),
        FilterValue::Brightness(3.0),
        FilterValue::Grayscale(1.0),
        FilterValue::Opacity(0.0),
        FilterValue::HueRotate(720.0),
        FilterValue::DropShadow {
            offset: [8.0, -4.0],
            sigma: 6.0,
            color: Color::rgba(1.0, 0.0, 0.0, 1.0),
        },
    ]);
    assert_eq!(
        &*mix(&none, &filters, 0.5),
        &[
            FilterValue::Blur(4.0),
            FilterValue::Brightness(2.0),
            FilterValue::Grayscale(0.5),
            FilterValue::Opacity(0.5),
            FilterValue::HueRotate(360.0),
            FilterValue::DropShadow {
                offset: [4.0, -2.0],
                sigma: 3.0,
                color: Color::rgba(1.0, 0.0, 0.0, 0.5)
            },
        ]
    );
    assert_eq!(scaled(&filters, 2.0)[0], FilterValue::Blur(16.0));
    assert_eq!(scaled(&filters, 2.0)[4], FilterValue::HueRotate(720.0));
    assert_eq!(mix(&none, &filters, -0.5)[0], FilterValue::Blur(0.0));
    assert_eq!(mix(&none, &filters, 1.5)[2], FilterValue::Grayscale(1.0));
}

#[test]
fn function_mismatch_makes_every_function_discrete() {
    let a: Arc<[FilterValue]> = Arc::from([FilterValue::Blur(0.0), FilterValue::Contrast(1.0)]);
    let b: Arc<[FilterValue]> = Arc::from([FilterValue::Blur(10.0), FilterValue::Brightness(3.0)]);
    assert!(!compatible(&a, &b));
    assert_eq!(mix(&a, &b, 0.49), a);
    assert_eq!(mix(&a, &b, 0.5), b);
}
