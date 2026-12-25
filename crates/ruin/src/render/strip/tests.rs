use super::*;

/// The stop loop, in `f32` as paint.wgsl's `sample` runs it.
fn loop_color(stops: &[StopRecord], t: f32) -> [f32; 4] {
    let pm = |c: u32| {
        let ch = |k: u32| ((c >> (8 * k)) & 0xff) as f32 / 255.0;
        let a = ch(3);
        [ch(0) * a, ch(1) * a, ch(2) * a, a]
    };
    let Some(first) = stops.first() else { return [0.0; 4] };
    if t <= first.offset {
        return pm(first.color);
    }
    for w in stops.windows(2) {
        if t <= w[1].offset {
            let span = w[1].offset - w[0].offset;
            let f = if span > 0.0 { (t - w[0].offset) / span } else { 1.0 };
            let (a, b) = (pm(w[0].color), pm(w[1].color));
            return std::array::from_fn(|k| a[k] + (b[k] - a[k]) * f);
        }
    }
    pm(stops[stops.len() - 1].color)
}

/// paint.wgsl's `ramp`, in `f32`, for the gradient whose stops start `records`.
fn ramp(records: &[StopRecord], count: usize, header: usize, t: f32) -> [f32; 4] {
    let stops = &records[..count];
    if header == 0 {
        return loop_color(stops, t);
    }
    let clear = records[header];
    if t < clear.offset || t > f32::from_bits(clear.color) {
        return [0.0; 4];
    }
    let head = records[header + 1];
    let scale = f32::from_bits(head.color);
    if scale == 0.0 {
        return loop_color(stops, t);
    }
    let n = records[header + 2].offset;
    let u = (t - head.offset) * scale;
    let (mut k, mut f) = (n + 1.0, 0.0);
    if u < n {
        let i = u.floor().max(-1.0);
        k = i + 1.0;
        f = if i >= 0.0 { u - i } else { 0.0 };
    }
    let at = header + 3 + 2 * k as usize;
    if records[at].offset != 0.0 {
        return loop_color(stops, t);
    }
    let unpack = |a: u32, b: u32| [a & 0xffff, a >> 16, b & 0xffff, b >> 16].map(|v| v as f32 / 65535.0);
    let ca = unpack(records[at].color, records[at + 1].color);
    let cb = unpack(records[at + 2].color, records[at + 3].color);
    std::array::from_fn(|c| ca[c] + (cb[c] - ca[c]) * f)
}

fn stops(list: &[(f32, u32)]) -> Vec<StopRecord> {
    list.iter()
        .map(|&(offset, color)| StopRecord { offset, color })
        .collect()
}

/// The largest difference, in 8-bit steps, between the strip and the loop over `samples` values of `t` from
/// `lo` to `hi`, and how many round to another 8-bit value.
fn compare(list: &[(f32, u32)], lo: f32, hi: f32, samples: usize) -> (f32, usize) {
    let mut records = stops(list);
    let count = records.len();
    let header = if extend(&mut records, 0, false) { count } else { 0 };
    let mut worst = 0.0f32;
    let mut rounded = 0;
    let mut check = |t: f32| {
        let (a, b) = (loop_color(&records[..count], t), ramp(&records, count, header, t));
        for k in 0..4 {
            worst = worst.max((a[k] - b[k]).abs() * 255.0);
            if (a[k] * 255.0).round() != (b[k] * 255.0).round() {
                rounded += 1;
            }
        }
    };
    for i in 0..=samples {
        check(lo + (hi - lo) * i as f32 / samples as f32);
    }
    // Every stop's offset, and the floats either side of it.
    for s in list {
        for t in [
            s.0,
            f32::from_bits(s.0.to_bits() + 1),
            f32::from_bits(s.0.to_bits().wrapping_sub(1)),
        ] {
            check(t);
        }
    }
    for t in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -1e30, 1e30] {
        check(t);
    }
    (worst, rounded)
}

const RED: u32 = 0xff_00_00_ff;
const GREEN: u32 = 0xff_00_ff_00;
const BLUE: u32 = 0xff_ff_00_00;
const CLEAR: u32 = 0x00_ff_ff_ff;

#[test]
fn strips_match_the_stop_loop() {
    let gradients: Vec<(&str, Vec<(f32, u32)>)> = vec![
        ("two", vec![(0.0, RED), (1.0, BLUE)]),
        ("two clear", vec![(0.0, RED), (1.0, CLEAR)]),
        (
            "inset",
            vec![
                (0.3, 0x80_10_20_30),
                (0.4, RED),
                (0.5, GREEN),
                (0.6, BLUE),
                (0.7, 0xff_f0_e0_d0),
            ],
        ),
        (
            "five",
            vec![(0.0, RED), (0.45, GREEN), (0.5, 0x80_80_80_80), (0.8, RED), (1.0, BLUE)],
        ),
        (
            "hard middle",
            vec![(0.0, RED), (0.5, RED), (0.5, BLUE), (0.75, RED), (1.0, GREEN)],
        ),
        (
            "hard start",
            vec![(0.0, RED), (0.0, GREEN), (0.3, BLUE), (0.6, RED), (1.0, BLUE)],
        ),
        (
            "hard end",
            vec![(0.0, RED), (0.3, BLUE), (0.6, RED), (1.0, GREEN), (1.0, BLUE)],
        ),
        (
            "sky",
            vec![
                (0.0, 0xff_18_08_06),
                (0.26, 0xff_33_14_12),
                (0.44, 0xff_4f_1d_2c),
                (0.54, 0xff_5c_2f_6b),
                (0.6, 0xff_4e_57_c4),
                (0.602, 0xff_33_1a_3a),
                (0.72, 0xff_1f_10_12),
                (1.0, 0xff_0d_06_07),
            ],
        ),
        (
            "star",
            vec![(0.0, 0xe6_ff_ff_ff), (0.0175, 0xe6_ff_ff_ff), (0.028, CLEAR)],
        ),
        (
            "translucent",
            vec![
                (0.0, 0x40_ff_00_00),
                (0.3, 0xc0_00_ff_00),
                (0.6, 0x80_80_00_80),
                (0.9, 0x10_00_00_ff),
                (1.0, CLEAR),
            ],
        ),
        (
            "degrees",
            vec![(-2.0, RED), (13.0, GREEN), (20.0, RED), (31.0, GREEN), (40.0, BLUE)],
        ),
        (
            "many",
            (0..40)
                .map(|i| (i as f32 / 39.0, if i % 2 == 0 { RED } else { 0x80_20_c0_f0 }))
                .collect(),
        ),
    ];
    for (name, list) in &gradients {
        let (lo, hi) = (list[0].0, list[list.len() - 1].0);
        let pad = (hi - lo) * 0.25;
        let (worst, rounded) = compare(list, lo - pad, hi + pad, 20_000);
        // The strip's 16-bit points are a 256th of an 8-bit step; the loop's f32 rounding about as much.
        assert!(worst < 0.01, "{name}: off by {worst} of an 8-bit step");
        assert!(rounded <= 40, "{name}: {rounded} channels round to another 8-bit value");
    }
}

#[test]
fn gradients_without_a_strip_or_clear_end_have_no_header() {
    let mut records = stops(&[(0.5, RED)]);
    assert!(!extend(&mut records, 0, false));
    assert_eq!(records.len(), 1);
    // All at one place: nothing to look up.
    let mut records = stops(&[(0.5, RED), (0.5, BLUE), (0.5, GREEN), (0.5, RED), (0.5, BLUE)]);
    assert!(!extend(&mut records, 0, false));
    // Fewer than five opaque stops: the loop walks them faster than a strip is read.
    let mut records = stops(&[(0.0, RED), (0.5, GREEN), (0.7, RED), (1.0, BLUE)]);
    assert!(!extend(&mut records, 0, false));
    assert_eq!(records.len(), 4);
}

#[test]
fn clear_ends_are_where_every_stop_mixed_is_transparent() {
    assert_eq!(
        clear(&stops(&[(0.0, RED), (0.5, CLEAR), (1.0, CLEAR)])),
        (f32::NEG_INFINITY, 0.5)
    );
    assert_eq!(
        clear(&stops(&[(0.0, CLEAR), (0.48, CLEAR), (1.0, RED)])),
        (0.48, f32::INFINITY)
    );
    assert_eq!(
        clear(&stops(&[(0.0, CLEAR), (1.0, CLEAR)])),
        (f32::INFINITY, f32::INFINITY)
    );
    // A hard stop into transparent: the opaque side is the loop's at its offset.
    let list = stops(&[(0.0, RED), (0.5, RED), (0.5, CLEAR)]);
    let (_, trail) = clear(&list);
    assert_eq!(loop_color(&list, trail), [1.0, 0.0, 0.0, 1.0]);
}

#[test]
fn headers_and_strips_fit_where_they_were() {
    let mut records = stops(&[(0.0, RED), (0.4, GREEN), (0.6, RED), (0.8, GREEN), (1.0, BLUE)]);
    assert!(extend(&mut records, 0, false));
    assert_eq!(len_at(&records, 5), records.len() - 5);
    let mut recolored = stops(&[(0.0, BLUE), (0.4, RED), (0.6, CLEAR), (0.8, RED), (1.0, GREEN)]);
    assert!(extend(&mut recolored, 0, false));
    assert_eq!(recolored.len(), records.len());
    // A clear end without a strip: its header alone.
    let mut few = stops(&[(0.0, RED), (0.5, GREEN), (1.0, CLEAR)]);
    assert!(extend(&mut few, 0, false));
    assert_eq!(len_at(&few, 3), HEADER);
    assert_eq!(few.len(), 3 + HEADER);
}
