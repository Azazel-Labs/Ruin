
use super::*;

#[test]
fn gaps_filter_subpixel_widths_many_copies_and_shared_edges() {
    let mut tile = Tile {
        origin: [0.0; 2],
        size: [3.0, 10.0],
        repeat: [true, false],
        gap: [0.25, 0.0],
    };
    let shape = Rect::new(0.0, 0.0, 100.0, 10.0);
    let cov = tile.gap_coverage(shape, [3.125, 5.0], [1.0; 2]);
    assert!((cov - 0.75).abs() < 1e-6, "{cov}");
    assert_eq!(
        tile.gap_coverage(shape, [0.0, 5.0], [1.0; 2]),
        1.0,
        "the shape alone antialiases the first edge"
    );
    tile.size[0] = 0.001;
    tile.gap[0] = 0.001;
    let cov = tile.gap_coverage(shape, [50.0, 5.0], [100.0, 1.0]);
    assert!((cov - 0.5).abs() < 1e-5, "{cov}");
    tile.origin[0] = -10.0;
    let cov = tile.gap_coverage(shape, [0.0, 5.0], [1.0; 2]);
    assert!((cov - 0.5).abs() < 0.001, "negative phase: {cov}");
}

#[test]
fn gaps_choose_the_nearest_copy_and_move_and_scale_with_it() {
    let tile = Tile {
        origin: [4.0, 5.0],
        size: [10.0, 8.0],
        repeat: [true, true],
        gap: [4.0, 2.0],
    };
    assert_eq!(tile.place([15.0, 14.5]), [15.0, 4.5]);
    assert_eq!(tile.place([17.0, 16.0]), [3.0, 6.0]);
    let list = crate::paint::DisplayList {
        cmds: vec![crate::paint::Cmd::Fill {
            joins: [false; 4],
            shape: crate::paint::RRect::new(Rect::new(0.0, 0.0, 100.0, 100.0), [0.0; 4]),
            paint: crate::paint::Paint::Linear {
                start: [0.0; 2],
                end: [10.0, 0.0],
                stops: vec![].into(),
                repeat: false,
                tile: Some(std::sync::Arc::new(tile)),
            },
        }],
        ..Default::default()
    };
    let scaled = list.scaled(2.0);
    let crate::paint::Cmd::Fill {
        paint: crate::paint::Paint::Linear { tile: Some(t), .. },
        ..
    } = &scaled.cmds[0]
    else {
        panic!("tile")
    };
    assert_eq!(t.gap, [8.0, 4.0]);
    assert_eq!(t.origin, [8.0, 10.0]);
}
