
use super::*;

fn path(d: &str) -> Path {
    vector::parse_path_data(d).0
}

fn degrees_of(v: &[Vertex]) -> Vec<f32> {
    v.iter().map(|v| v.angle().to_degrees().round()).collect()
}

#[test]
fn markers_turn_halfway_between_how_the_path_comes_and_goes() {
    let v = vertices(&path("M0 0 L10 0 L10 10"));
    assert_eq!(
        v.iter().map(|v| v.at).collect::<Vec<_>>(),
        [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]]
    );
    assert_eq!(degrees_of(&v), [0.0, 45.0, 90.0]);
    // A closed subpath's start and end join the closing segment: a square's corners all turn by 45.
    let v = vertices(&path("M0 0 H10 V10 H0 Z"));
    assert_eq!(v.len(), 5);
    assert_eq!(degrees_of(&v), [-45.0, 45.0, 135.0, -135.0, -45.0]);
    // A curve leaves toward its first control point and arrives from its last.
    let v = vertices(&path("M0 0 C0 10 10 10 10 0"));
    assert_eq!(degrees_of(&v), [90.0, -90.0]);
}

#[test]
fn orient_takes_angles_in_any_unit() {
    assert_eq!(degrees("30"), Some(30.0));
    assert_eq!(degrees("0.25turn"), Some(90.0));
    assert_eq!(degrees("100grad"), Some(90.0));
    assert!((degrees("3.14159rad").unwrap() - 180.0).abs() < 0.01);
    assert_eq!(degrees("sideways"), None);
}
