//! What joining a pattern's tiles may take, however little its svg is.
use super::*;
use crate::paint::vector::Dash;

const SIZE: f32 = 100.0;

/// What `paths` come to when a tile of them is joined with the one to its right, and how many edges that took.
fn joined(paths: &[(Path, PathStyle)], spent: &mut usize) -> Option<Vec<Cmd>> {
    let cmds: Vec<Cmd> = (paths.iter().cloned())
        .map(|(path, style)| Cmd::Path {
            path: path.into(),
            transform: IDENTITY,
            style,
            brush: Brush::Solid(Color::BLACK),
        })
        .collect();
    let source = Source {
        tile: Rect::new(0.0, 0.0, SIZE, SIZE),
        map: IDENTITY,
        drawn: IDENTITY,
        at: [0, 0],
    };
    let tiles = Tiles {
        first: 0,
        rows: std::iter::once(0..2).collect(),
    };
    join(&cmds, &source, &tiles, spent)
}

fn polygon<const N: usize>(points: &[Point; N]) -> impl Iterator<Item = Seg> + use<N> {
    let lines = (*points).into_iter().skip(1).map(Seg::Line);
    std::iter::once(Seg::Move(points[0])).chain(lines).chain([Seg::Close])
}

const FILL: PathStyle = PathStyle::Fill(FillRule::NonZero);

/// Each of these lines is a few letters, and has tens of thousands of dashes: in the tile, or outside it.
#[test]
fn many_dashes_are_not_joined() {
    for y in [0.0, -500.0] {
        let stroke = Stroke {
            dash: Dash::new(&[0.005], 0.0).map(Into::into),
            ..Stroke::default()
        };
        let line = Path::from_segs(vec![Seg::Move([0.0, y]), Seg::Line([SIZE, y])]);
        let lines = vec![(line, PathStyle::Stroke(stroke)); 400];
        let mut spent = 0;
        for _ in 0..20 {
            assert!(joined(&lines, &mut spent).is_none());
        }
        // Every time takes some, until the svg has none left.
        assert!(spent <= MOST_IN_ALL + 2 * MOST_EDGES, "{spent}");
        let square = Path::from_segs(polygon(&[[0.0, 0.0], [SIZE, 0.0], [SIZE, 9.0], [0.0, 9.0]]).collect());
        assert!(joined(&[(square.clone(), FILL)], &mut spent).is_none());
        assert!(joined(&[(square, FILL)], &mut 0).is_some());
    }
}

/// A path that says the same again and again, or has all its corners in one place, is joined as well.
#[test]
fn what_lies_on_itself_is_joined() {
    let square = [[0.0, 0.0], [SIZE, 0.0], [SIZE, 50.0], [0.0, 50.0]];
    let same = Path::from_segs((0..20_000).flat_map(|_| polygon(&square)).collect());
    let fan = |i: u32| {
        let x = i as f32 / 1000.0;
        [[50.0, 90.0], [x, 0.0], [x + 0.0005, 0.0]]
    };
    let fan = Path::from_segs((0..20_000).flat_map(|i| polygon(&fan(i))).collect());
    let one = joined(&[(Path::from_segs(polygon(&square).collect()), FILL)], &mut 0).unwrap();
    let many = joined(&[(same, FILL)], &mut 0).unwrap();
    joined(&[(fan, FILL)], &mut 0).unwrap();
    let segs = |cmds: &[Cmd]| match &cmds[0] {
        Cmd::Path { path, .. } => path.segs().len(),
        _ => 0,
    };
    assert!(segs(&one) > 0 && segs(&many) % segs(&one) == 0);
}

/// Long edges along a tile's side are cut wherever another comes to it: many of both is their product.
#[test]
fn edges_that_cut_each_other_are_counted() {
    let long = (0..2000).flat_map(|_| polygon(&[[0.0, 0.0], [SIZE, 0.0], [SIZE, 9.0], [0.0, 9.0]]));
    let short = (0..2000).flat_map(|i| {
        let x = i as f32 * 0.05;
        polygon(&[[x, 0.0], [x + 0.02, 0.0], [x, 5.0]])
    });
    let path = Path::from_segs(long.chain(short).collect());
    let mut spent = 0;
    assert!(joined(&[(path, FILL)], &mut spent).is_none());
    assert!(spent <= 2 * MOST_EDGES, "{spent}");
}
