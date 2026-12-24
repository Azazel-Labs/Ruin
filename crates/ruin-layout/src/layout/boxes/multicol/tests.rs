//! Columns counted, filled and balanced, with nothing laid out.

use super::*;

fn pieces(heights: &[f32]) -> Vec<Piece> {
    let mut y = 0.0;
    heights
        .iter()
        .map(|&h| {
            let p = Piece {
                top: y,
                bottom: y + h,
                class: Class::Allow,
            };
            y += h;
            p
        })
        .collect()
}

fn spec(count: Option<u32>, width: Option<f32>) -> Spec {
    Spec {
        count,
        width,
        fill_auto: false,
    }
}

#[test]
fn columns_are_counted_and_sized_as_the_spec_has_it() {
    // A count alone splits the room, less the gaps.
    assert_eq!(used_columns(spec(Some(3), None), 330.0, 30.0), (3, 90.0));
    // A width alone fits as many as it can, then they grow to fill it: (350 + 20) / 120 is 3.
    let (n, w) = used_columns(spec(None, Some(100.0)), 350.0, 20.0);
    assert_eq!(n, 3);
    assert!((w - (370.0 / 3.0 - 20.0)).abs() < 1e-3, "{w}");
    // Both: the count is the most there are.
    assert_eq!(used_columns(spec(Some(2), Some(100.0)), 350.0, 20.0), (2, 165.0));
    // Narrower than one column: one, as wide as the room.
    assert_eq!(used_columns(spec(None, Some(500.0)), 350.0, 20.0), (1, 350.0));
}

#[test]
fn balancing_finds_the_shortest_columns_that_hold_the_content() {
    let p = pieces(&[20.0; 6]);
    let (runs, h) = balance(&p, 0.0, 3, None, false);
    assert_eq!(h, 40.0);
    assert_eq!(
        runs.iter().map(|r| (r.from, r.to)).collect::<Vec<_>>(),
        [(0, 2), (2, 4), (4, 6)]
    );
    // Five lines in two columns: three in the first.
    let (runs, h) = balance(&pieces(&[20.0; 5]), 0.0, 2, None, false);
    assert_eq!((runs.len(), h), (2, 60.0));
    assert_eq!(runs[1].top, 60.0);
}

#[test]
fn breaks_to_avoid_are_taken_only_when_nothing_else_balances() {
    let mut p = pieces(&[20.0; 6]);
    // Breaking before the third or fourth line is to be avoided: the first column holds four.
    p[2].class = Class::Avoid;
    p[3].class = Class::Avoid;
    let (runs, h) = balance(&p, 0.0, 2, None, false);
    assert_eq!(h, 80.0);
    assert_eq!(runs[0].to, 4);
    // Avoided everywhere: all in one.
    for q in &mut p[1..] {
        q.class = Class::Avoid;
    }
    let (runs, h) = balance(&p, 0.0, 2, None, false);
    assert_eq!((runs.len(), h), (1, 120.0));
}

#[test]
fn forced_breaks_start_columns_and_may_add_some() {
    let mut p = pieces(&[20.0; 4]);
    p[1].class = Class::Force;
    p[2].class = Class::Force;
    p[3].class = Class::Force;
    let (runs, h) = balance(&p, 0.0, 2, None, false);
    assert_eq!((runs.len(), h), (4, 20.0));
}

#[test]
fn filling_fills_each_column_to_the_height_then_overflows() {
    let p = pieces(&[20.0; 5]);
    let (runs, h) = balance(&p, 0.0, 2, Some(50.0), true);
    assert_eq!(h, 50.0);
    assert_eq!(
        runs.iter().map(|r| (r.from, r.to)).collect::<Vec<_>>(),
        [(0, 2), (2, 4), (4, 5)]
    );
    // Balanced but held to a height: as tall as it may be, and the rest overflows.
    let (runs, h) = balance(&p, 0.0, 2, Some(30.0), false);
    assert_eq!((runs.len(), h), (5, 30.0));
    // A piece taller than the column has one of its own.
    let p = pieces(&[20.0, 90.0, 20.0]);
    let (runs, _) = balance(&p, 0.0, 3, Some(50.0), true);
    assert_eq!(
        runs.iter().map(|r| (r.from, r.to)).collect::<Vec<_>>(),
        [(0, 1), (1, 2), (2, 3)]
    );
}
