use super::SpinSpec;

#[test]
fn spin_specs_reject_invalid_configurations_and_keep_finite_results() {
    for (step, min, max, decimals) in [
        (0.0, 0.0, 1.0, 2),
        (-1.0, 0.0, 1.0, 2),
        (f64::NAN, 0.0, 1.0, 2),
        (f64::INFINITY, 0.0, 1.0, 2),
        (1.0, 2.0, 1.0, 2),
        (1.0, f64::NAN, 1.0, 2),
        (1.0, 0.0, f64::NAN, 2),
        (1.0, f64::INFINITY, f64::INFINITY, 2),
        (1.0, f64::NEG_INFINITY, f64::NEG_INFINITY, 2),
        (1.0, 0.0, 1.0, 10),
    ] {
        assert!(SpinSpec::new(step, min, max, decimals).is_none());
    }
    let spec = SpinSpec::new(0.1, -2.0, 2.0, 2).unwrap();
    assert_eq!(spec.advance(0.2, 1), 0.3);
    assert_eq!(spec.advance(1.9, 10), 2.0);
    assert_eq!(spec.advance(-1.9, -10), -2.0);
    assert_eq!(spec.parse(" 1.235e0 "), Some(1.24));
    assert_eq!(spec.parse("3"), Some(2.0));
    for invalid in ["", "-", "NaN", "inf", "1e999", "12px"] {
        assert!(spec.parse(invalid).is_none());
    }
    let huge = SpinSpec::new(f64::MAX, f64::NEG_INFINITY, f64::INFINITY, 9).unwrap();
    assert_eq!(huge.advance(f64::MAX, 10), f64::MAX);
    assert_eq!(huge.advance(-f64::MAX, -10), -f64::MAX);
}
