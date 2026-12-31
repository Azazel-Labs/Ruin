
use super::*;

#[test]
fn a_ray_meets_a_ball_and_a_rod_where_their_surfaces_are() {
    let d = [0.0, 0.0, 1.0];
    assert!(ball_hit(d, [0.0, 0.0, 5.0], 1.0).is_some());
    assert!(ball_hit(d, [0.9, 0.0, 5.0], 1.0).is_some());
    assert!(ball_hit(d, [1.1, 0.0, 5.0], 1.0).is_none());
    assert!(ball_hit(d, [0.0, 0.0, -5.0], 1.0).is_none(), "behind the eye");
    assert!(rod_hit(d, [-3.0, 0.0, 5.0], [3.0, 0.0, 5.0], 0.5).is_some());
    assert!(
        rod_hit(d, [0.3, 0.0, 5.0], [3.0, 0.0, 5.0], 0.5).is_some(),
        "its rounded end"
    );
    assert!(rod_hit(d, [0.6, 0.0, 5.0], [3.0, 0.0, 5.0], 0.5).is_none());
}
