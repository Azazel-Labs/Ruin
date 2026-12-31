
use super::*;

fn place(property: &str, element: u64) -> Place {
    Place {
        property: hash(property),
        element,
        index: 0,
    }
}

fn base(key: &str, property: &str, element: u64) -> f64 {
    Key::parse(&tokenize(key)).unwrap().base(place(property, element))
}

#[test]
fn keys_say_what_shares_a_number() {
    assert_eq!(base("--a", "width", 1), base("--a", "height", 2));
    assert_ne!(base("--a", "width", 1), base("--b", "width", 1));
    assert_eq!(base("element-scoped", "width", 1), base("element-scoped", "height", 1));
    assert_ne!(base("element-scoped", "width", 1), base("element-scoped", "width", 2));
    assert_eq!(base("property-scoped", "width", 1), base("property-scoped", "width", 2));
    assert_ne!(
        base("property-scoped", "width", 1),
        base("property-scoped", "height", 1)
    );
    assert_ne!(base("auto", "width", 1), base("auto", "width", 2));
    assert_ne!(base("auto", "width", 1), base("auto", "height", 1));
    assert_eq!(base("ua-a", "width", 1), base("ua-a", "height", 2));
    assert_ne!(base("ua-a", "width", 1), base("ua-b", "width", 1));
    assert_eq!(base("fixed 0.25", "width", 1), 0.25);
    assert!(base("fixed 1", "width", 1) < 1.0);
    for wrong in [
        "fixed",
        "fixed 2",
        "fixed 0.5 --a",
        "auto --a",
        "--a --b",
        "ua-a ua-b",
        "ua-a property-scoped",
        "element-scoped 1",
    ] {
        assert_eq!(Key::parse(&tokenize(wrong)), None, "{wrong}");
    }
}

/// Elements one after another get numbers spread evenly, with no pattern from one to the next.
#[test]
fn numbers_are_spread_evenly() {
    let numbers: Vec<f64> = (0..10_000).map(|n| base("auto", "width", n)).collect();
    let mut tenths = [0; 10];
    for n in &numbers {
        tenths[(n * 10.0) as usize] += 1;
    }
    assert!(tenths.iter().all(|n| (900..1100).contains(n)), "{tenths:?}");
    let mean = 0.5;
    let together: f64 = numbers.windows(2).map(|p| (p[0] - mean) * (p[1] - mean)).sum::<f64>() / 10_000.0;
    assert!(together.abs() < 0.005, "{together}");
}
