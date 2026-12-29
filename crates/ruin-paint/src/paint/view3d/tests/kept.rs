//! What a view keeps from one frame to the next: its shapes' pieces, and the room of its lists.

use super::*;

/// A ball of each radius, with a ring round it.
fn balls(radii: &[f32]) -> Vec<Shape3d> {
    let view = record(front(), |d| {
        for &r in radii {
            d.fill(Color::WHITE).sphere([r, 0.0, 0.0], World(r));
            d.no_fill().stroke(Stroke::px(1.0)).ring([r, 0.0, 0.0], World(r));
        }
    });
    view.into_shapes()
}

#[test]
fn pieces_made_from_the_last_ones_are_those_made_anew() {
    let mut last = piece::Pieces::new(balls(&[1.0, 2.0, 3.0, 4.0]).iter(), None);
    let frames: [&[f32]; 8] = [
        &[1.0, 2.5, 3.0, 4.0],
        &[1.0, 3.0, 4.0],
        &[0.5, 1.0, 3.0, 6.0, 4.0],
        &[4.0, 6.0, 3.0, 1.0, 0.5],
        &[4.0, 4.0, 1.0, 4.0],
        &[],
        &[2.0, 1.0],
        &[2.0, 1.0],
    ];
    for radii in frames {
        let shapes = balls(radii);
        let kept = piece::Pieces::new(shapes.iter(), Some(&last));
        let anew = piece::Pieces::new(shapes.iter(), None);
        assert_eq!(kept.list.len(), anew.list.len(), "{radii:?}");
        assert_eq!((kept.bounds, kept.px), (anew.bounds, anew.px), "{radii:?}");
        for (k, a) in kept.list.iter().zip(&anew.list) {
            assert_eq!(k.hash, a.hash, "{radii:?}");
            let was = last.list.iter().any(|s| s.hash == k.hash);
            let same = last.list.iter().any(|s| Arc::ptr_eq(s, k));
            assert_eq!(was, same, "{radii:?}: a shape that was there keeps its piece");
        }
        last = kept;
    }
}

#[test]
fn a_view_drawn_again_each_frame_records_into_the_room_it_has() {
    let mut view = View3d::new(front());
    let radii: Vec<f32> = (1..100).map(|i| i as f32).collect();
    assert!(view.set_shapes(balls(&radii)).changed());
    assert!(view.set_shapes(balls(&radii[1..])).changed());
    let room = view.room();
    assert!(room.is_empty() && room.capacity() >= 2 * radii.len());
    // Shapes that are as they were give their room back too.
    let mut same = room;
    same.extend(balls(&radii[1..]));
    assert!(!view.set_shapes(same).changed());
    assert!(view.room().capacity() >= 2 * radii.len());
    // A view that draws little now doesn't hold on to what it once took.
    view.set_shapes(balls(&[1.0]));
    assert_eq!(view.room().capacity(), 0);
}

#[test]
fn a_line_leaves_out_points_that_repeat_or_are_nowhere() {
    let chunk = |points: &[Vec3], closed| {
        let view = record(front(), |d| {
            d.stroke(Stroke::px(2.0));
            match closed {
                true => d.polygon(points),
                false => d.polyline(points),
            };
        });
        flat::chunk(&view.shapes()[0])
    };
    let (a, b, c) = ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]);
    let nowhere = [f32::NAN, 0.0, 0.0];
    for (given, closed, clean) in [
        (vec![a, a, b, c, c], false, vec![a, b, c]),
        (vec![a, b, nowhere, b, c], false, vec![a, b, c]),
        (vec![a, b, c, a], true, vec![a, b, c]),
        (vec![a, b, b, c, a, a], true, vec![a, b, c]),
    ] {
        let (got, want) = (chunk(&given, closed), chunk(&clean, closed));
        assert_eq!(got.index, want.index, "{given:?}");
        // The shape's middle, in the last words but one, is taken from every point it was given.
        let words = |c: &flat::Chunk| c.verts.iter().map(|v| v[..28].to_vec()).collect::<Vec<_>>();
        assert_eq!(words(&got), words(&want), "{given:?}");
    }
}
