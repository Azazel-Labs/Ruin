use super::*;

/// Paths snap as floor and round would have them, at every quarter, at the edges of each, and far out.
#[test]
fn paths_snap_as_floor_and_round_would() {
    let reference = |v: f32| {
        let o = v.floor();
        let sub = ((v - o) * 4.0).round() as u8;
        if sub == 4 { (o + 1.0, 0) } else { (o, sub) }
    };
    let mut values = vec![
        0.0,
        -0.0,
        0.125 - 2f32.powi(-27),
        1e7,
        -1e7,
        8_388_607.5,
        -8_388_607.5,
        1e9,
        -1e9,
    ];
    for whole in [-70_000i32, -3, -1, 0, 1, 2, 999, 70_000] {
        for eighth in 0..8 {
            let v = whole as f32 + eighth as f32 / 8.0;
            values.extend([v, v.next_up(), v.next_down()]);
        }
    }
    let mut x = 0x9e37_79b9u32;
    for _ in 0..100_000 {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        values.push(f32::from_bits(x));
    }
    for v in values.into_iter().filter(|v| v.is_finite()) {
        let (ox, oy, sub) = snap_path(&[1.0, 0.0, 0.0, 1.0, v, -v]);
        let (rx, sx) = reference(v);
        let (ry, sy) = reference(-v);
        assert_eq!((ox, oy, sub), (rx, ry, [sx, sy]), "{v}");
    }
}

#[test]
fn glyphs_snap_to_the_nearest_quarter_pixel() {
    // As whole pixels and the quarter past them, rounded up past an eighth short of the next pixel.
    let old = |x: f32| {
        let ox = x.floor();
        let sub = ((x - ox) * 4.0 + 0.5).floor() as u8;
        if sub == 4 { (ox + 1.0, 0) } else { (ox, sub) }
    };
    for i in -40_000..40_000 {
        for x in [i as f32 * 0.0625, i as f32 * 0.37 + 0.001, i as f32 * 25.123] {
            let (sx, sy, sub) = snap_glyph(x, x);
            assert_eq!((sx, sub), old(x), "{x}");
            assert_eq!(sy, (x + 0.5).floor(), "{x}");
        }
    }
    assert_eq!(snap_glyph(2.874, 0.0), (2.0, 0.0, 3));
    assert_eq!(snap_glyph(2.876, 0.0), (3.0, 0.0, 0));
    assert_eq!(snap_glyph(-0.1, -0.5), (0.0, 0.0, 0));
    assert_eq!(snap_glyph(-0.3, 0.0), (-1.0, 0.0, 3));
}

#[test]
fn floor_i32_is_floor_px_converted() {
    let mut xs = vec![
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        0.0,
        -0.0,
        2_147_483_648.0,
        -2_147_483_648.0,
        -2_147_483_904.0,
        2_147_483_520.0,
        -2_147_483_520.0,
        1e10,
        -1e10,
        0.99999994,
        -0.99999994,
    ];
    // Every quarter of an eighth of a pixel across a page, and the floats either side of each.
    for k in -(1 << 21)..(1 << 21) {
        let x = k as f32 / 32.0;
        xs.extend([x, x.next_up(), x.next_down()]);
    }
    for x in xs {
        assert_eq!(floor_i32(x), floor_px(x) as i32, "{x}");
    }
}

/// An opaque pixel's channel in RGBA8 is its value clamped, as `to8` makes it, for every float: here, all that
/// round near each of the 256 steps, and a spread of every other kind.
#[test]
fn opaque8_is_to8_clamped() {
    let reference = |c: f32| (c.clamp(0.0, 1.0) * 255.0 + 0.5) as i32 as u8;
    let mut cs = vec![
        f32::NAN,
        -f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        0.0,
        -0.0,
        1.0,
        f32::MAX,
        f32::MIN,
    ];
    for k in 0..=256 {
        let mut c = (k as f32 - 0.5) / 255.0;
        for _ in 0..64 {
            cs.extend([c, c.next_down()]);
            c = c.next_up();
        }
    }
    cs.extend((0..=u32::MAX).step_by(65_537).map(f32::from_bits));
    for c in cs {
        assert_eq!(opaque8(c), reference(c), "{c} ({:#x})", c.to_bits());
    }
}

#[test]
fn round_px_rounds_to_the_nearest_and_halves_up() {
    let mut xs = vec![
        0.0,
        -0.0,
        0.5,
        -0.5,
        1.5,
        -1.5,
        2.5,
        0.49999997,
        -0.49999997,
        8_388_607.5,
        -8_388_607.5,
        8_388_608.0,
        1e10,
        -1e10,
        f32::MAX,
        f32::MIN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::MIN_POSITIVE,
    ];
    xs.extend((-40_000..40_000).map(|i| i as f32 * 0.0137));
    xs.extend((0..2000).map(|i| f32::from_bits(0x4AFF_FF00 + i)));
    for x in xs {
        let nearest = if x.fract() == -0.5 { x.ceil() } else { x.round() };
        assert_eq!(round_px(x).to_bits(), nearest.to_bits(), "{x}");
        assert!(
            x.abs() > 1000.0 || x.fract().abs() != 0.5 || round_px(x) + 8.0 == round_px(x + 8.0),
            "{x}"
        );
    }
    assert!(round_px(f32::NAN).is_nan());
}

/// A straight edge's coverage is the area of the pixel's square inside it, at any angle and distance, to
/// within what 256 × 256 samples of the square can tell; along an axis it's `0.5 - d`, as before.
#[test]
fn edge_coverage_is_the_area_inside_a_straight_edge() {
    let n = 256;
    for k in 0..24 {
        let angle = k as f32 * std::f32::consts::TAU / 24.0 + 0.1;
        let normal = [angle.cos(), angle.sin()];
        for step in -10..=10 {
            let d = step as f32 * 0.09;
            let mut inside = 0;
            for i in 0..n {
                for j in 0..n {
                    let (x, y) = ((i as f32 + 0.5) / n as f32 - 0.5, (j as f32 + 0.5) / n as f32 - 0.5);
                    // A point is inside when it's on the inner side of the edge: its distance along the
                    // normal is less than the center's distance to the edge says.
                    if x * normal[0] + y * normal[1] + d < 0.0 {
                        inside += 1;
                    }
                }
            }
            let area = inside as f32 / (n * n) as f32;
            let cov = edge_coverage(d, normal);
            assert!((cov - area).abs() < 0.01, "angle {angle}, d {d}: {cov} against {area}");
        }
    }
    for d in [-0.7, -0.5, -0.2, 0.0, 0.3, 0.5, 0.9] {
        for n in [[1.0, 0.0], [0.0, -1.0]] {
            assert_eq!(edge_coverage(d, n), (0.5 - d).clamp(0.0, 1.0), "{d} {n:?}");
        }
    }
}

/// Under a transform that scales by `s`, an edge `D` device pixels from a pixel's center (`D / s` local units) is
/// covered as an untransformed edge `D` pixels away is: the ramp stays one device pixel wide, whatever the scale,
/// turn or skew. Dots of a dotted border too.
#[test]
fn transformed_edges_ramp_over_one_device_pixel() {
    // A box from local x = 0 rightward, big enough that only its left edge is near; device pixel 50's center sits
    // D device pixels right of where that edge lands.
    let shape = RRect::new(crate::paint::Rect::new(0.0, -500.0, 1000.0, 1000.0), [0.0; 4]);
    let shape_rounded = RRect::new(shape.rect, [40.0; 4]);
    for s in [0.5, 1.5, 2.0, 4.0] {
        for (degrees, skew) in [(0.0, 0.0), (30.0, 0.0), (0.0, 0.4)] {
            let (sin, cos) = (degrees as f32).to_radians().sin_cos();
            // Turned and scaled, then skewed along y.
            let m = [s * cos, s * sin + skew * s * cos, -s * sin, s * cos - skew * s * sin];
            for step in -8..=8 {
                let d = step as f32 * 0.1;
                // Where the edge must land in device pixels for pixel 50's center to be d pixels outside it, along
                // the edge's device normal.
                let n = [m[3], -m[2]];
                let ln = (n[0] * n[0] + n[1] * n[1]).sqrt();
                let n = [n[0] / ln, n[1] / ln];
                let at = [50.5 + d * n[0], 20.5 + d * n[1]];
                let xf = Xf::new([m[0], m[1], m[2], m[3], at[0], at[1]]);
                let expected = edge_coverage(d, [-n[0], -n[1]]);
                for (what, shape) in [("box", &shape), ("rounded box", &shape_rounded)] {
                    let cov = coverage(shape, &xf, 50, 20);
                    assert!(
                        (cov - expected).abs() < 1e-3,
                        "{what} scale {s}, turn {degrees}, skew {skew}, {d} px out: {cov}, not {expected}"
                    );
                }
            }
        }
    }
    // A dot 8 local units wide, its edge 0.25 device pixels from a pixel's center either way: 0.25 local units
    // untransformed, 0.125 local units at scale 2.
    for (scale, outside) in [(1.0, 0.25), (2.0, 0.125), (0.5, 0.5)] {
        let cov = dot_coverage(4.0, 8.0 + outside, 8.0, 8.0, scale);
        assert!((cov - 0.25).abs() < 1e-5, "dot at scale {scale}: {cov}");
    }
}

#[test]
fn image_export_clears_rgb_when_alpha_rounds_to_zero() {
    let mut engine = crate::text::TextEngine::new();
    for (alpha, expected) in [(0.25 / 255.0, [0, 0, 0, 0]), (0.75 / 255.0, [255, 0, 0, 1])] {
        let list = DisplayList {
            size: (1.0, 1.0),
            canvas: Color::rgba(1.0, 0.0, 0.0, alpha),
            ..DisplayList::default()
        };
        assert_eq!(render(&list, &mut engine).pixel(0, 0), expected);
    }
}

/// Rows of pixels in runs of a color, among others, are stored as each pixel is on its own: runs of four the same
/// as the four before are what those made.
#[test]
fn rows_in_runs_store_as_each_pixel() {
    let mut x = 0x2545_f491u32;
    let mut next = move || {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        x
    };
    let colors = [
        [0.25, 0.5, 0.75, 1.0],
        [0.1, 0.2, 0.3, 0.5],
        [0.0, 0.0, 0.0, 0.0],
        [-0.0, 0.0, -0.0, 1.0],
        [0.5, 0.5, 0.5, 0.003],
        [1.5, -0.25, f32::NAN, 1.0],
    ];
    for round in 0..2000 {
        let len = (next() % 70) as usize;
        let mut row: Vec<[f32; 4]> = Vec::with_capacity(len);
        while row.len() < len {
            let run = 1 + (next() % 13) as usize;
            let c = match next() % 4 {
                0 => std::array::from_fn(|_| (next() % 1000) as f32 / 999.0),
                _ => colors[(next() % colors.len() as u32) as usize],
            };
            row.extend(std::iter::repeat_n(c, run.min(len - row.len())));
        }
        let mut stored = vec![0; len * 4];
        store_row(Blend::Srgb, &row, &mut stored);
        for (i, p) in row.iter().enumerate() {
            assert_eq!(
                stored[i * 4..i * 4 + 4],
                straight8(p),
                "round {round}, pixel {i} of {row:?}"
            );
        }
    }
}

/// A band is as tall as fits the pixels of the places beside one another in a row: narrow places side by side
/// make tall bands, and many, or a whole page, as wide as the image.
#[test]
fn bands_are_as_tall_as_their_places_are_narrow() {
    let at = |x0, y0, x1, y1| Region { x0, y0, x1, y1 };
    let two = [at(10, 0, 160, 30), at(170, 0, 320, 30), at(10, 40, 160, 70)];
    assert_eq!(band::widest(&two, 1280), 300);
    assert_eq!(band::widest(&[at(0, 0, 1280, 720)], 1280), 1280);
    assert_eq!(band::widest(&[], 1280), 1);
    assert_eq!(band::widest(&[at(0, 0, 2000, 5)], 1280), 1280);
    let many: Vec<_> = (0..65).map(|k| at(k, k, k + 1, k + 1)).collect();
    assert_eq!(band::widest(&many, 640), 640);
}

/// What a clip covers whole is kept for the drawing and the transform it was opened in alone: another drawing's,
/// or the same command's opened through another transform, is worked out again.
#[test]
fn clips_kept_whole_are_for_their_drawing_and_transform() {
    let mut wholes = band::Wholes::default();
    let (xf, moved) = (Xf::IDENTITY, Xf::new([1.0, 0.0, 0.0, 1.0, 0.5, 0.0]));
    let at = Region {
        x0: 3,
        y0: 4,
        x1: 20,
        y1: 9,
    };
    assert!(wholes.get(2, 1, &xf).is_none(), "nothing kept");
    wholes.keep((2, 5), 1, xf, Whole::Rect(at));
    assert!(matches!(wholes.get(2, 1, &xf), Some(Whole::Rect(r)) if r == at));
    assert!(wholes.get(2, 2, &xf).is_none(), "another drawing's");
    assert!(wholes.get(2, 1, &moved).is_none(), "through another transform");
    assert!(wholes.get(1, 1, &xf).is_none(), "another command's");
    assert!(wholes.get(7, 1, &xf).is_none(), "past the commands");
    wholes.keep((2, 5), 2, moved, Whole::Rows);
    assert!(matches!(wholes.get(2, 2, &moved), Some(Whole::Rows)));
    assert!(wholes.get(2, 1, &xf).is_none(), "kept again for the next drawing");
}

/// A row of a mask blended where the clips cover whole makes what blending each pixel on its own ([`Raster::put`])
/// does, bit for bit (but a negative zero's sign): masks covering nothing (or NaN), in part, whole and past it, at any
/// opacity, over any pixels, with clips around them or none.
#[test]
fn mask_rows_blend_as_each_pixel() {
    let mut x = 0x9e37_79b9u32;
    let mut next = move || {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        x
    };
    let mut unit = move || (next() % 1001) as f32 / 1000.0;
    let (w, h) = (40, 3);
    let (mut fast, mut each) = (Raster::default(), Raster::default());
    for round in 0..3000 {
        let canvas = Color::rgba(unit(), unit(), unit(), [1.0, 0.0, unit()][round % 3]);
        let c = premul(Color::rgba(unit(), unit(), unit(), [1.0, unit()][round % 2]));
        let alpha = [1.0, unit(), 0.0][round % 3];
        let clip = match round % 4 {
            0 => Some(RRect::new(crate::paint::Rect::new(3.5, 0.0, 30.0, 3.0), [0.0; 4])),
            _ => None,
        };
        for r in [&mut fast, &mut each] {
            r.start(w, h, canvas, Region::all(w, h));
            r.alpha = alpha;
            if let Some(clip) = clip {
                r.push_clip(ClipShape::Rect(clip), [clip.rect.x, 0.0, clip.rect.right(), 3.0]);
            }
        }
        let len = (next() % 38) as usize;
        let x0 = (next() % (w - len) as u32) as usize;
        let mut cov = Vec::with_capacity(len);
        while cov.len() < len {
            let run = 1 + (next() % 9) as usize;
            let v = match next() % 7 {
                0 | 1 => 0.0,
                2 => 1.0,
                3 => -unit(),
                4 => 1.0 + unit(),
                5 => f32::NAN,
                _ => unit(),
            };
            cov.extend(std::iter::repeat_n(v, run.min(len - cov.len())));
        }
        let whole = fast.clip_interior(1, Region::all(w, h));
        fast.put_mask_row(1, x0, &cov, c, whole);
        for (k, &v) in cov.iter().enumerate() {
            if v > 0.0 {
                each.put(x0 + k, 1, c, v);
            }
        }
        for (k, (a, b)) in fast.layers[0].px.iter().zip(&each.layers[0].px).enumerate() {
            let same = |a: f32, b: f32| a.to_bits() == b.to_bits() || (a == 0.0 && b == 0.0);
            assert!(
                (0..4).all(|i| same(a[i], b[i])),
                "round {round}, pixel {k}: {a:?} for {b:?}, of {cov:?} from {x0} at {alpha}"
            );
        }
    }
}

/// The commands near a band found among those near all the places to draw are those found among all: random
/// lists of boxes, some drawing nowhere, in clips and fades opened and closed, some never closed.
#[test]
fn commands_near_a_band_are_found_among_those_near_all() {
    let mut x = 0x1b87_3593u32;
    let mut next = move |n: u32| {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        x % n
    };
    let at = |next: &mut dyn FnMut(u32) -> u32| {
        let (x0, y0) = (next(200) as usize, next(200) as usize);
        Region {
            x0,
            y0,
            x1: x0 + next(80) as usize,
            y1: y0 + next(80) as usize,
        }
    };
    let shape = RRect::new(crate::paint::Rect::new(0.0, 0.0, 1.0, 1.0), [0.0; 4]);
    let (mut groups, mut open) = (Vec::new(), Vec::new());
    let (mut all, mut found, mut among) = (band::Near::default(), band::Near::default(), band::Near::default());
    let mut skipped = 0;
    for round in 0..2000 {
        let (mut cmds, mut bounds, mut closes) = (Vec::new(), Vec::new(), Vec::new());
        for _ in 0..next(60) {
            let (cmd, b) = match next(6) {
                0 => {
                    closes.push(Cmd::PopClip);
                    (Cmd::PushClip(shape), None)
                }
                1 => {
                    closes.push(Cmd::PopOpacity);
                    (Cmd::PushOpacity { opacity: 0.5 }, None)
                }
                2 => match closes.pop() {
                    Some(close) => (close, None),
                    None => continue,
                },
                k => {
                    let fill = Cmd::Fill {
                        shape,
                        paint: Paint::Solid(Color::WHITE),
                        joins: [false; 4],
                    };
                    (fill, (k > 3).then(|| at(&mut next)))
                }
            };
            cmds.push(cmd);
            bounds.push(b);
        }
        let list = DisplayList {
            cmds,
            ..DisplayList::default()
        };
        band::group(&list, &bounds, &mut groups, &mut open);
        let union = at(&mut next);
        all.find(&list, (&bounds, &groups), union);
        for _ in 0..4 {
            let r = at(&mut next);
            let area = Region {
                x0: r.x0.clamp(union.x0, union.x1),
                y0: r.y0.clamp(union.y0, union.y1),
                x1: r.x1.clamp(union.x0, union.x1),
                y1: r.y1.clamp(union.y0, union.y1),
            };
            found.find(&list, (&bounds, &groups), area);
            among.find_in(&all, &list, (&bounds, &groups), area);
            assert_eq!(among, found, "round {round}, {area:?} in {union:?} of {:?}", list.cmds);
            skipped += list.cmds.len() - all.cmds.len();
        }
    }
    assert!(skipped > 10_000, "{skipped} passed over");
}

/// A piece's bare pixels are where the last box of one opaque color over each pixel shows, nothing after it
/// drawing there (a border drawing around its hole), each run of them as wide as is worth it, all of them while few
/// enough: checked pixel by pixel against random boxes, borders and see-through boxes.
#[test]
fn bare_pixels_are_where_a_box_shows_that_nothing_draws_over() {
    use super::bare::{BARE, Bares, Holes, WIDE};
    let mut x = 0x2545_f491u32;
    let mut next = move |n: u32| {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        x % n
    };
    let fill = |a: f32| Cmd::Fill {
        shape: RRect::new(crate::paint::Rect::new(0.0, 0.0, 1.0, 1.0), [0.0; 4]),
        paint: Paint::Solid(Color::rgba(0.25, 0.5, 0.75, a)),
        joins: [false; 4],
    };
    let border = Cmd::Border {
        outer: RRect::new(crate::paint::Rect::new(0.0, 0.0, 1.0, 1.0), [0.0; 4]),
        widths: [1.0; 4],
        colors: [Rgba8::pack(Color::BLACK); 4],
        dash: [Dash::Solid; 4],
        light: None,
    };
    fn rect(next: &mut impl FnMut(u32) -> u32, w: u32, h: u32) -> Region {
        let (x0, y0) = (next(380) as usize, next(380) as usize);
        Region {
            x0,
            y0,
            x1: x0 + 1 + next(w) as usize,
            y1: y0 + 1 + next(h) as usize,
        }
    }
    let (mut near, mut bares, mut holes) = (band::Near::default(), Bares::default(), Holes::default());
    let (mut groups, mut open) = (Vec::new(), Vec::new());
    let (mut found, mut boxes) = (0, 0);
    for round in 0..3000 {
        let (mut cmds, mut bounds, mut covers) = (vec![fill(1.0)], vec![Some(Region::all(400, 400))], vec![None]);
        holes.clear();
        let first = Some(Region::all(400, 400));
        for _ in 0..next(7) {
            let b = rect(&mut next, 200, 120);
            // An inside, apart from the edges, for a box's cover or a border's hole.
            let inside = |by: usize| {
                Some(Region {
                    x0: b.x0 + by,
                    y0: b.y0 + by,
                    x1: b.x1.saturating_sub(by),
                    y1: b.y1.saturating_sub(by),
                })
                .filter(|r| r.x0 < r.x1 && r.y0 < r.y1)
            };
            match next(6) {
                0 => {
                    cmds.push(Cmd::PushOpacity { opacity: 0.5 });
                    bounds.push(None);
                    covers.push(None);
                    cmds.push(fill(1.0));
                    bounds.push(Some(b));
                    covers.push(None);
                    cmds.push(Cmd::PopOpacity);
                    bounds.push(None);
                    covers.push(None);
                }
                1 => {
                    cmds.push(fill(0.5));
                    bounds.push(Some(b));
                    covers.push(None);
                }
                2 => {
                    holes.set(cmds.len(), inside(1 + next(4) as usize));
                    cmds.push(border.clone());
                    bounds.push(Some(b));
                    covers.push(None);
                }
                _ => {
                    cmds.push(fill(1.0));
                    bounds.push(Some(b));
                    covers.push(inside(next(3) as usize));
                }
            }
        }
        let list = DisplayList {
            cmds,
            ..DisplayList::default()
        };
        let piece = rect(&mut next, 300, 10);
        band::group(&list, &bounds, &mut groups, &mut open);
        near.find(&list, (&bounds, &groups), piece);
        bares.find(
            &list,
            (&bounds, &covers, &holes),
            &near.cmds,
            piece,
            (first, Blend::Srgb),
        );
        let all = &bares.found;
        // What's found is bare: in its box's cover and nothing after it draws there.
        let drawn = |i: usize, x: usize, y: usize| {
            let at = Region {
                x0: x,
                y0: y,
                x1: x + 1,
                y1: y + 1,
            };
            bounds[i].is_some_and(|b| b.holds(at)) && !holes.get(i).is_some_and(|h| h.holds(at))
        };
        let cover = |i: usize| if i == 0 { first } else { covers[i] };
        for (k, b) in all.iter().enumerate() {
            let i = b.cmd as usize;
            assert!(b.at.x1 - b.at.x0 >= BARE, "round {round}: {b:?} narrow");
            assert!(
                piece.holds(b.at) && cover(i).is_some_and(|c| c.holds(b.at)),
                "round {round}: {b:?}"
            );
            for o in &all[k + 1..] {
                assert!(o.at.meet(b.at).is_none(), "round {round}: {b:?} meets {o:?}");
            }
            for y in b.at.y0..b.at.y1 {
                for x in b.at.x0..b.at.x1 {
                    assert!(
                        !(i + 1..list.cmds.len()).any(|j| drawn(j, x, y)),
                        "round {round}: ({x}, {y}) of {b:?}"
                    );
                }
            }
        }
        // All of it is found, row by row, while there are few boxes and rectangles.
        if all.len() >= 64 || near.cmds.len() > 9 || piece.x1 - piece.x0 < WIDE {
            continue;
        }
        for y in piece.y0..piece.y1 {
            let mut want = Vec::new();
            // The box that shows at a pixel, if what's drawn last there is one, covering it.
            let top = |x: usize| {
                let i = (0..list.cmds.len()).rev().find(|&i| drawn(i, x, y))?;
                cover(i)
                    .is_some_and(|c| c.x0 <= x && x < c.x1 && c.y0 <= y && y < c.y1)
                    .then_some(i)
            };
            let mut x = piece.x0;
            while x < piece.x1 {
                let at = top(x);
                let start = x;
                while x < piece.x1 && top(x) == at {
                    x += 1;
                }
                if let Some(i) = at
                    && x - start >= BARE
                {
                    want.push((start, x, i));
                }
            }
            let mut got: Vec<_> = all
                .iter()
                .filter(|b| b.at.y0 <= y && y < b.at.y1)
                .map(|b| (b.at.x0, b.at.x1, b.cmd as usize))
                .collect();
            got.sort_unstable();
            // Rectangles side by side, of one box, are one run.
            got.dedup_by(|b, a| {
                let joined = a.1 == b.0 && a.2 == b.2;
                if joined {
                    a.1 = b.1;
                }
                joined
            });
            assert_eq!(got, want, "round {round}, row {y} of {piece:?}: {bounds:?}, {covers:?}");
            boxes += got.iter().filter(|g| g.2 > 0).count();
        }
        found += all.len();
    }
    assert!(found > 1000, "{found} bare rectangles found");
    assert!(boxes > 300, "{boxes} runs of boxes but the first");
}

/// A shadow's samples, taken along its box's longer side, share one crossing along its straight sides, those whose
/// blur reaches less than that side take fixed weights, and the rest's weights go by a recurrence; that comes to
/// what crossing and weighing each sample would: around boxes square and long, wide and tall, sharp and round,
/// blurred little and much.
#[test]
fn shadow_samples_along_straight_sides_share_their_crossing() {
    use super::coverage::{gaussian, rounded_box_shadow, rounded_box_shadow_x};
    let each = |lower: [f32; 2], upper: [f32; 2], point: [f32; 2], sigma: f32, corner: f32| {
        let center = [(lower[0] + upper[0]) / 2.0, (lower[1] + upper[1]) / 2.0];
        let mut half = [(upper[0] - lower[0]) / 2.0, (upper[1] - lower[1]) / 2.0];
        let mut p = [point[0] - center[0], point[1] - center[1]];
        if half[0] > half[1] {
            half.swap(0, 1);
            p.swap(0, 1);
        }
        let start = (-3.0 * sigma).clamp(p[1] - half[1], p[1] + half[1]);
        let end = (3.0 * sigma).clamp(p[1] - half[1], p[1] + half[1]);
        let step = (end - start) / 4.0;
        let mut y = start + step * 0.5;
        let mut value = 0.0;
        for _ in 0..4 {
            value +=
                rounded_box_shadow_x(p[0], p[1] - y, sigma, [corner, corner, 1.0], half) * gaussian(y, sigma) * step;
            y += step;
        }
        value
    };
    let (mut shared, mut fixed) = (0, 0);
    for (w, h) in [
        (40.0f32, 40.0f32),
        (300.0, 60.0),
        (24.0, 180.0),
        (180.0, 24.0),
        (3.0, 3.0),
    ] {
        for corner in [0.0f32, 4.0, 12.0, 90.0] {
            let corner = corner.min(w.min(h) / 2.0);
            for sigma in [0.5f32, 2.0, 6.0, 20.0] {
                let reach = 3.0 * sigma + 2.0;
                let mut y = -reach;
                while y < h + reach {
                    let mut x = -reach;
                    while x < w + reach {
                        let want = each([0.0, 0.0], [w, h], [x, y], sigma, corner);
                        let got = rounded_box_shadow([0.0, 0.0], [w, h], [x, y], sigma, [corner; 2]);
                        assert!(
                            (got - want).abs() < 1e-5,
                            "{w}x{h} r{corner} s{sigma} at ({x}, {y}): {got} != {want}"
                        );
                        let along = if w > h { x.min(w - x) } else { y.min(h - y) };
                        shared += usize::from(along > corner + 3.0 * sigma);
                        fixed += usize::from(along > 3.0 * sigma);
                        x += 1.37;
                    }
                    y += 1.13;
                }
            }
        }
    }
    assert!(shared > 1000, "{shared} points beside a box");
    assert!(fixed > shared, "{fixed} points with fixed weights");
}

/// A wide box's shadow is its tall twin's turned on its side, and sampling it along its longer side comes closer to
/// the blur worked out finely than sampling it down its shorter one did.
#[test]
fn shadows_sample_along_their_longer_side() {
    use super::coverage::{gaussian, rounded_box_shadow, rounded_box_shadow_x};
    // Down y in n samples over five blurs either way.
    let down = |half: [f32; 2], p: [f32; 2], sigma: f32, corner: f32, n: usize, reach: f32| {
        let start = (-reach * sigma).clamp(p[1] - half[1], p[1] + half[1]);
        let end = (reach * sigma).clamp(p[1] - half[1], p[1] + half[1]);
        let step = (end - start) / n as f32;
        let mut y = start + step * 0.5;
        let mut value = 0.0;
        for _ in 0..n {
            value +=
                rounded_box_shadow_x(p[0], p[1] - y, sigma, [corner, corner, 1.0], half) * gaussian(y, sigma) * step;
            y += step;
        }
        value
    };
    let (w, h) = (300.0f32, 60.0f32);
    let half = [w / 2.0, h / 2.0];
    let (mut along, mut across) = (0.0f32, 0.0f32);
    for corner in [0.0f32, 8.0, 24.0] {
        for sigma in [2.0f32, 6.0, 12.0] {
            let reach = 3.0 * sigma + 2.0;
            let mut y = -reach;
            while y < h + reach {
                let mut x = -reach;
                while x < w + reach {
                    let wide = rounded_box_shadow([0.0, 0.0], [w, h], [x, y], sigma, [corner; 2]);
                    let tall = rounded_box_shadow([0.0, 0.0], [h, w], [y, x], sigma, [corner; 2]);
                    assert!(
                        (wide - tall).abs() < 1e-6,
                        "r{corner} s{sigma} at ({x}, {y}): {wide} != {tall}"
                    );
                    let p = [x - half[0], y - half[1]];
                    let fine = down(half, p, sigma, corner, 400, 5.0);
                    along += (wide - fine).abs();
                    across += (down(half, p, sigma, corner, 4, 3.0) - fine).abs();
                    x += 2.3;
                }
                y += 1.7;
            }
        }
    }
    assert!(
        along < across * 0.8,
        "off by {along} along its longer side, {across} down its shorter"
    );
}
