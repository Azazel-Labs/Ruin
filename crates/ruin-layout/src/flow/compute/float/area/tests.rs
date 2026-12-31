
use super::*;

fn close(a: Option<(f32, f32)>, b: (f32, f32)) {
    let a = a.unwrap();
    assert!(
        (a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01,
        "{a:?} is not {b:?}"
    );
}

/// However many rows a stretch is beside, it's as wide as the widest of them.
#[test]
fn rows_reach_as_far_together_as_one_by_one() {
    for count in [0, 1, 7, 8, 9, 63, 64, 65, 100, 513, 1000] {
        // Some with nothing in them.
        let rows: Vec<Option<Pair>> = (0..count)
            .map(|k| (k % 5 != 0).then(|| [(k * 37 % 101) as f32, (150 + k * 53 % 97) as f32]))
            .collect();
        let groups = grouped(&rows);
        for from in (0..=count).step_by(1 + count / 40) {
            for to in (from..=count).step_by(1 + count / 50) {
                let one_by_one = rows[from..to].iter().copied().flatten().reduce(join);
                assert_eq!(
                    grouped_reach(&rows, &groups, from, to),
                    one_by_one,
                    "{from}..{to} of {count}"
                );
            }
        }
    }
}

#[test]
fn a_circle_is_as_wide_as_it_is_at_its_widest_between_two_heights() {
    let circle = FloatArea::new(
        100.0,
        100.0,
        AreaShape::rounded([0.0, 0.0, 100.0, 100.0], [[50.0; 2]; 4], 0.0),
    );
    close(circle.reach(0.0, 20.0), (10.0, 90.0));
    close(circle.reach(40.0, 60.0), (0.0, 100.0));
    close(circle.reach(80.0, 100.0), (10.0, 90.0));
    assert_eq!(circle.reach(100.0, 120.0), None);
    assert_eq!(circle.reach(-20.0, 0.0), None);
    // A margin past the margin box is cut by it.
    let grown = AreaShape::rounded([25.0, 25.0, 75.0, 75.0], [[25.0; 2]; 4], 30.0);
    close(FloatArea::new(100.0, 100.0, grown).reach(45.0, 55.0), (0.0, 100.0));
}

#[test]
fn an_outline_s_margin_is_round_at_its_points() {
    let triangle = vec![vec![[50.0, 20.0], [80.0, 80.0], [20.0, 80.0]]];
    let area = |margin| {
        let outlines = triangle.clone();
        FloatArea::new(100.0, 100.0, AreaShape::Outlines { outlines, margin })
    };
    assert_eq!(area(0.0).reach(0.0, 20.0), None);
    close(area(0.0).reach(20.0, 40.0), (40.0, 60.0));
    assert_eq!(area(0.0).reach(80.0, 100.0), None);
    close(area(10.0).reach(0.0, 14.0), (42.0, 58.0));
    close(area(10.0).reach(80.0, 90.0), (10.0, 90.0));
    close(area(10.0).reach(86.0, 90.0), (12.0, 88.0));
}

#[test]
fn rows_grow_by_their_margin_all_around() {
    let mut rows = vec![None; 10];
    rows[5] = Some([4.0, 6.0]);
    let area = |tall, margin| {
        let rows = rows.clone();
        FloatArea::new(
            100.0,
            100.0,
            AreaShape::Rows {
                top: 20.0,
                tall,
                rows,
                inset: 0.5,
                margin,
            },
        )
    };
    assert_eq!(area(1.0, 0.0).reach(20.0, 25.0), None);
    close(area(1.0, 0.0).reach(24.5, 25.5), (4.0, 6.0));
    assert_eq!(area(1.0, 0.0).reach(26.0, 27.0), None);
    close(area(1.0, 3.0).reach(25.0, 26.0), (1.0, 9.0));
    // Two pixels and a half from the row's middle.
    let across = (9f32 - 6.25).sqrt();
    close(area(1.0, 3.0).reach(22.0, 23.0), (4.0 - across, 6.0 + across));
    assert_eq!(area(1.0, 3.0).reach(20.0, 22.0), None);
    assert_eq!(area(1.0, 3.0).reach(29.0, 40.0), None);
    // Rows four pixels tall, the sixth from 40 to 44.
    assert_eq!(area(4.0, 0.0).reach(30.0, 40.0), None);
    close(area(4.0, 0.0).reach(43.0, 50.0), (4.0, 6.0));
    close(area(4.0, 3.0).reach(46.0, 50.0), (4.0 - across, 6.0 + across));
    // However far a margin goes, it's worked out as it's asked for.
    for margin in [1e9, f32::INFINITY] {
        close(area(1.0, margin).reach(0.0, 1.0), (0.0, 100.0));
    }
}

#[test]
fn an_outline_of_many_points_is_kept_in_rows() {
    // A circle of 20,000 points, and one of few.
    let circle = |n: usize| {
        let at = |k: usize| (k as f32 / n as f32 * std::f32::consts::TAU).sin_cos();
        let outline = (0..n).map(at).map(|(s, c)| [50.0 + 40.0 * c, 50.0 + 40.0 * s]);
        AreaShape::Outlines {
            outlines: vec![outline.collect()],
            margin: 5.0,
        }
    };
    let many = FloatArea::new(100.0, 100.0, circle(20_000));
    assert!(matches!(&many.shape, AreaShape::Rows { rows, .. } if rows.len() == 90));
    let AreaShape::Outlines { outlines, margin } = circle(500) else {
        unreachable!()
    };
    let exact = |top: f32, bottom: f32| outline_reach(&outlines[0], margin, top, bottom).map(|r| (r[0], r[1]));
    // No narrower than it is, and no wider than it is up to a row away.
    let holds = |a: Option<(f32, f32)>, b: Option<(f32, f32)>| {
        b.is_none_or(|b| a.is_some_and(|a| a.0 <= b.0 + 0.01 && a.1 >= b.1 - 0.01))
    };
    for y in 0..100 {
        let y = y as f32;
        let kept = many.reach(y, y + 1.0);
        assert!(holds(kept, exact(y, y + 1.0)), "{y}: {kept:?}");
        assert!(holds(exact(y - 1.0, y + 2.0), kept), "{y}: {kept:?}");
    }
    // As tall as a style likes, it's no more rows.
    for scale in [1e9, f32::INFINITY, 0.0] {
        let AreaShape::Outlines { mut outlines, margin } = circle(20_000) else {
            unreachable!()
        };
        for p in outlines.iter_mut().flatten() {
            p[1] *= scale;
        }
        let tall = FloatArea::new(100.0, 100.0 * scale, AreaShape::Outlines { outlines, margin });
        assert!(matches!(&tall.shape, AreaShape::Rows { rows, .. } if rows.len() <= 1024));
        tall.reach(0.0, 20.0);
    }
}

#[test]
fn an_outline_that_goes_up_and_down_is_kept_in_fewer_rows() {
    let zigzag = |points: usize| {
        let at = |k: usize| [k as f32 / points as f32 * 100.0, (k % 2) as f32 * 900.0];
        let shape = AreaShape::Outlines {
            outlines: vec![(0..points).map(at).collect()],
            margin: 0.0,
        };
        FloatArea::new(100.0, 900.0, shape)
    };
    let area = zigzag(10_000);
    assert!(matches!(&area.shape, AreaShape::Rows { rows, .. } if rows.len() == 7));
    close(area.reach(400.0, 420.0), (0.0, 99.99));
    // One that goes around as a drawing does is in rows of a pixel, however many points it has.
    let around = |k: usize| match k < 5000 {
        true => [80.0 + (k % 2) as f32, k as f32 * 0.18],
        false => [20.0 - (k % 2) as f32, (10_000 - k) as f32 * 0.18],
    };
    let outlines = vec![(0..10_000).map(around).collect()];
    let area = FloatArea::new(100.0, 900.0, AreaShape::Outlines { outlines, margin: 0.0 });
    assert!(matches!(&area.shape, AreaShape::Rows { rows, .. } if rows.len() == 900));
}

#[test]
fn stretches_kept_as_floats_are_placed_are_those_asked_for_anew() {
    use crate::flow::{Clear, FloatContext, FloatDirection, FloatInsets, KeptBands, Size};
    let mut context = FloatContext::default();
    context.set_width(400.0);
    let (mut kept, mut out, mut anew) = (KeptBands::default(), Vec::new(), Vec::new());
    let [mut with, mut without] = [0; 2];
    for id in 0..200u64 {
        let size = Size {
            width: 10.0 + (id % 7) as f32,
            height: 30.0 + (id % 11) as f32 * 40.0,
        };
        let slope = AreaShape::Outlines {
            outlines: vec![vec![[0.0, 0.0], [size.width, 0.0], [0.0, size.height]]],
            margin: 0.0,
        };
        let direction = match id % 3 {
            0 => FloatDirection::Right,
            _ => FloatDirection::Left,
        };
        // Some have no shape, and lines are another height once.
        let area = (id % 5 > 0).then(|| std::sync::Arc::new(FloatArea::new(size.width, size.height, slope)));
        let none = FloatInsets::new(0.0, 0.0);
        context.place_floated_box(id, size, 0.0, none, direction, Clear::None, area);
        let line = if id < 150 { 20.0 } else { 23.5 };
        let before = REACHES.get();
        context.bands(15.0, none, line, Some(&mut kept), &mut out);
        let between = REACHES.get();
        context.bands(15.0, none, line, None, &mut anew);
        assert_eq!(out, anew, "{id}");
        with += between - before;
        without += REACHES.get() - between;
    }
    assert!(with * 5 < without, "{with} {without}");
}

#[test]
fn a_block_s_lines_have_only_so_many_stretches_beside_shapes() {
    use crate::flow::{Clear, FloatBand, FloatContext, FloatDirection, FloatInsets, Size};
    // As many floats as `floats`, each `height` tall with a slope down it, and the stretches beside 20 pixel lines.
    let bands = |floats: usize, height: f32| -> Vec<FloatBand> {
        let mut context = FloatContext::default();
        context.set_width(1e6);
        for id in 0..floats {
            let slope = AreaShape::Outlines {
                outlines: vec![vec![[0.0, 0.0], [10.0, 0.0], [0.0, height]]],
                margin: 0.0,
            };
            context.place_floated_box(
                id as u64,
                Size { width: 10.0, height },
                0.0,
                FloatInsets::new(0.0, 0.0),
                FloatDirection::Left,
                Clear::None,
                Some(std::sync::Arc::new(FloatArea::new(10.0, height, slope))),
            );
        }
        let mut out = Vec::new();
        context.bands(0.0, FloatInsets::new(0.0, 0.0), 20.0, None, &mut out);
        out
    };
    let height = |b: &FloatBand| (b.bottom - b.top).round();
    // A pixel each for one that isn't too tall, a line each for one that is, and more past that.
    let short = bands(1, 900.0);
    assert!(
        short.len() == 900 && short.iter().all(|b| height(b) == 1.0),
        "{}",
        short.len()
    );
    let tall = bands(1, 10_000.0);
    assert!(
        tall.len() == 500 && tall.iter().all(|b| height(b) == 20.0),
        "{}",
        tall.len()
    );
    for (height, most) in [(1e6, 1024), (1e12, 1024)] {
        let n = bands(1, height).len();
        assert!((most / 4..=most).contains(&n), "{height}: {n}");
    }
    // The last of floats alike is furthest in all the way down.
    assert!(bands(30, 5000.0).len() <= 40);
    assert_eq!(bands(3000, 5000.0).len(), 1);
}

#[test]
fn floats_left_out_narrow_no_line() {
    use crate::flow::{Clear, FloatContext, FloatDirection, FloatInsets, KeptBands, Size, float::PlacedFloatedBox};
    let mut seed = 1u32;
    let mut random = move |n: u32| {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 16) % n
    };
    let none = FloatInsets::new(0.0, 0.0);
    let (mut left_out, mut all) = (0, 0);
    for _ in 0..200 {
        let mut context = FloatContext::default();
        context.set_width(500.0);
        let (mut kept, mut out, mut anew) = (KeptBands::default(), Vec::new(), Vec::new());
        for id in 0..1 + random(30) {
            let size = Size {
                width: 5.0 + random(20) as f32,
                height: [20.0, 90.0, 90.0, 300.0][random(4) as usize],
            };
            let shape = match random(5) {
                0 => None,
                1 => Some(AreaShape::rounded(
                    [0.0, 0.0, size.width, size.height],
                    [[size.width.min(size.height) / 2.0; 2]; 4],
                    0.0,
                )),
                // Two stretches of rows with nothing between them.
                2 => Some(AreaShape::Rows {
                    top: 0.0,
                    tall: 1.0,
                    rows: (0..size.height as usize)
                        .map(|k| (k % 40 < 20).then_some([0.0, 4.0]))
                        .collect(),
                    inset: 0.5,
                    margin: random(3) as f32,
                }),
                _ => Some(AreaShape::Outlines {
                    outlines: vec![
                        (0..3 + random(40))
                            .map(|_| [random(20) as f32, random(size.height as u32) as f32])
                            .collect(),
                    ],
                    margin: random(3) as f32,
                }),
            };
            let area = shape.map(|s| std::sync::Arc::new(FloatArea::new(size.width, size.height, s)));
            let direction = [FloatDirection::Left, FloatDirection::Right][random(3) as usize / 2];
            context.place_floated_box(id.into(), size, random(60) as f32, none, direction, Clear::None, area);
            context.bands(15.0, none, 20.0, Some(&mut kept), &mut out);
        }
        context.bands(15.0, none, 20.0, None, &mut anew);
        assert_eq!(out, anew);
        // Those of every float, each on its own.
        let mut every = Vec::new();
        for (floats, direction) in [
            (context.left_floats(), FloatDirection::Left),
            (context.right_floats(), FloatDirection::Right),
        ] {
            for f in floats {
                let shaped = context.left_floats().iter().chain(context.right_floats());
                let shaped = shaped.filter(|p| p.area.is_some() && p.y + p.height > 15.0).count();
                let step = f.stretch_height(15.0, 20.0, (1024.0 / shaped.max(1) as f32).max(1.0));
                let whole = [(f.y - 15.0).max(0.0), f.y + f.height - 15.0];
                FloatContext::area_bands(f, direction, 15.0, 0.0, step, whole, &mut every);
            }
        }
        left_out += every.len() - out.len();
        all += every.len();
        let room = |bands: &[crate::flow::FloatBand], top: f32| {
            bands
                .iter()
                .filter(|b| b.top < top + 20.0 && b.bottom > top)
                .fold([0.0f32; 2], |[l, r], b| [l.max(b.left), r.max(b.right)])
        };
        // How far the floats reach beside a line.
        let reach = |floats: &[PlacedFloatedBox], from: f32| {
            let beside = floats.iter().filter_map(|f| {
                let (top, bottom) = (from + 15.0 - f.y, from + 35.0 - f.y);
                let whole = (top < f.height && bottom > 0.0).then_some((0.0, f.width));
                let (left, right) = f.area.as_ref().map_or(whole, |a| a.reach(top, bottom))?;
                Some([f.x_inset + right, f.x_inset + f.width - left])
            });
            beside.fold([0.0f32; 2], |[l, r], b| [l.max(b[0]), r.max(b[1])])
        };
        for k in 0..80 {
            // A line of the height it's for, that many lines down.
            let top = k as f32 * 20.0;
            assert_eq!(room(&out, top), room(&every, top), "{top}");
            // One lower for a word that didn't fit is beside no less of the floats, and no more than it was.
            let top = k as f32 * 7.0;
            let exact = [
                reach(context.left_floats(), top)[0],
                reach(context.right_floats(), top)[1],
            ];
            let (out, every) = (room(&out, top), room(&every, top));
            for side in 0..2 {
                assert!(exact[side] <= out[side] + 0.01, "{top}: {exact:?} {out:?}");
                assert!(out[side] <= every[side], "{top}: {out:?} {every:?}");
            }
        }
    }
    assert!(left_out * 4 > all, "{left_out} of {all}");
}
