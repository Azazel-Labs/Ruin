
use super::*;

fn underlay(child: RRect, pad: RRect, bound: RRect, clips: bool) -> Option<RRect> {
    Some(
        SeamUnderlay {
            child: grown_child(child, pad, clips)?,
            bound,
            hole: pad.outset(-1.0),
            color: Color::BLACK,
        }
        .shape(),
    )
}

/// A track 3px thick around a padding box rounded by 7: the border box is rounded by 10, a pixel in by 9.
fn track() -> (RRect, RRect) {
    let shape = RRect::new(Rect::new(0.0, 0.0, 106.0, 26.0), [10.0; 4]);
    (shape.inset([3.0; 4]), shape.outset(-1.0))
}

#[test]
fn a_fill_on_the_left_grows_on_the_sides_it_touches() {
    let (pad, bound) = track();
    let fill = RRect::new(Rect::new(3.0, 3.0, 52.0, 20.0), [7.0, 0.0, 0.0, 7.0]);
    let u = underlay(fill, pad, bound, false).unwrap();
    assert_eq!(u.rect, Rect::new(2.0, 2.0, 53.0, 22.0));
    assert_eq!(u.radii, [8.0, 0.0, 0.0, 8.0]);
}

#[test]
fn a_square_child_in_a_rounded_box_rounds_to_stay_inside_its_border() {
    let (pad, bound) = track();
    let fill = RRect::new(Rect::new(3.0, 3.0, 52.0, 20.0), [0.0; 4]);
    let u = underlay(fill, pad, bound, false).unwrap();
    let r = 9.0 - (2.0 + 2.0f32.sqrt());
    assert_eq!(u.radii, [r, 0.0, 0.0, r]);
}

#[test]
fn a_child_inside_gets_none() {
    let (pad, bound) = track();
    let fill = RRect::new(Rect::new(10.0, 8.0, 20.0, 5.0), [0.0; 4]);
    assert_eq!(underlay(fill, pad, bound, false), None);
}

#[test]
fn a_child_cut_by_the_overflow_is_held_a_pixel_out() {
    let (pad, bound) = track();
    let fill = RRect::new(Rect::new(-10.0, 3.0, 40.0, 30.0), [0.0; 4]);
    let free = underlay(fill, pad, bound, false).unwrap();
    let cut = underlay(fill, pad, bound, true).unwrap();
    assert_eq!(free.rect, Rect::new(2.0, 2.0, 28.0, 22.0));
    assert_eq!(cut.rect, free.rect);
    // Its corner at the box's is rounded however it got there.
    assert_eq!(free.radii[0], cut.radii[0]);
    assert!(cut.radii[3] > 0.0 && free.radii[3] > 0.0);
}
