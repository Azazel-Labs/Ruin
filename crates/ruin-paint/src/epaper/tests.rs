use super::*;
use std::vec::Vec;

const DAY: u32 = 24 * 60 * 60;
const PANEL: Panel = Panel {
    partials: 3,
    rest: 60,
    longest: DAY,
};

/// A picture of `w` by `h` pixels, each colored by its place.
fn picture(w: u32, h: u32, color: impl Fn(u32, u32) -> [u8; 3]) -> Vec<u8> {
    let at = |i: u32| (i % w, i / w);
    (0..w * h)
        .flat_map(|i| {
            let [r, g, b] = color(at(i).0, at(i).1);
            [r, g, b, 255]
        })
        .collect()
}

fn drawn(w: u32, h: u32, inks: Inks, color: impl Fn(u32, u32) -> [u8; 3]) -> Sheet {
    let mut s = Sheet::new(w, h, inks);
    s.draw(&picture(w, h, color), inks, s.area());
    s
}

fn count(s: &Sheet, ink: u8) -> usize {
    let all = (0..s.height()).flat_map(|y| (0..s.width()).map(move |x| (x, y)));
    all.filter(|&(x, y)| s.get(x, y) == ink).count()
}

#[test]
fn gray_has_as_many_white_dots_as_its_light() {
    // sRGB #808080 gives off 21.6% of white's light, and #bcbcbc half.
    for (gray, share) in [(0, 0.0), (0x80, 0.216), (0xbc, 0.5), (0xe6, 0.791), (255, 1.0)] {
        let s = drawn(64, 64, Inks::BLACK_AND_WHITE, |_, _| [gray; 3]);
        let white = count(&s, 1) as f32 / 4096.0;
        assert!((white - share).abs() < 0.02, "{gray}: {white}");
    }
}

#[test]
fn a_color_that_is_an_ink_is_that_ink_alone() {
    for inks in [
        Inks::BLACK_AND_WHITE,
        Inks::GRAYS,
        Inks::RED,
        Inks::YELLOW,
        Inks::RED_AND_YELLOW,
        Inks::SIX,
    ] {
        for (i, ink) in inks.0.iter().enumerate() {
            assert_eq!(count(&drawn(16, 16, inks, |_, _| *ink), i as u8), 256);
        }
    }
}

#[test]
fn other_colors_are_mixed_from_the_inks_around_them() {
    // Orange: red and yellow, where there are both. Pink: red and white.
    let orange = drawn(32, 32, Inks::SIX, |_, _| [255, 140, 0]);
    assert_eq!(count(&orange, 2) + count(&orange, 3), 1024);
    assert!(count(&orange, 2) > 100 && count(&orange, 3) > 100);
    let pink = drawn(32, 32, Inks::RED, |_, _| [255, 160, 160]);
    assert_eq!(count(&pink, 1) + count(&pink, 2), 1024);
    // A gray between two of the panel's own takes those two, not black and white.
    let gray = drawn(32, 32, Inks::GRAYS, |_, _| [0x90; 3]);
    assert_eq!(count(&gray, 1) + count(&gray, 2), 1024);
}

#[test]
fn edges_are_an_ink_and_thin_gray_lines_stay() {
    // A letter's soft edge between black and white is one or the other, never a pattern along it.
    let edge = |soft: u8| {
        drawn(16, 16, Inks::BLACK_AND_WHITE, move |x, _| {
            [[0, soft, 255][(x as usize / 5).min(2)]; 3]
        })
    };
    for (soft, ink) in [(100, 0), (160, 1)] {
        let s = drawn(16, 16, Inks::BLACK_AND_WHITE, |x, _| match x {
            0..8 => [0; 3],
            8 => [soft; 3],
            _ => [255; 3],
        });
        assert!((0..16).all(|y| s.get(8, y) == ink), "{soft}");
    }
    // The inside of something gray that's wider is a pattern.
    assert!((1..15).any(|y| edge(160).get(7, y) == 0) && (1..15).any(|y| edge(160).get(7, y) == 1));
    // A light gray hairline on white, nearer white than black, is still there. So is a dark one on black.
    for (line, paper, ink) in [(0xb8, 255, 0), (0x48, 0, 1)] {
        let across = drawn(16, 16, Inks::BLACK_AND_WHITE, |_, y| {
            [if y == 8 { line } else { paper }; 3]
        });
        assert!((0..16).all(|x| across.get(x, 8) == ink));
        assert_eq!(count(&across, ink), 16);
    }
}

#[test]
fn drawing_what_changed_is_drawing_it_all() {
    let before = |x: u32, y: u32| [(x * 7 % 256) as u8, (y * 5 % 256) as u8, 90];
    let after = |x: u32, y: u32| match (x, y) {
        (20..31, 9..17) => [240, 240, 240],
        _ => before(x, y),
    };
    for inks in [Inks::BLACK_AND_WHITE, Inks::GRAYS, Inks::SIX] {
        let mut s = drawn(61, 40, inks, before);
        s.draw(&picture(61, 40, after), inks, Area::from((20, 9, 11, 8)));
        assert_eq!(s, drawn(61, 40, inks, after));
    }
}

#[test]
fn paper_shows_where_a_picture_is_see_through() {
    let mut rgba = picture(16, 16, |_, _| [0; 3]);
    rgba.iter_mut().skip(3).step_by(4).for_each(|a| *a = 0);
    let mut s = Sheet::new(16, 16, Inks::BLACK_AND_WHITE);
    s.draw(&rgba, Inks::BLACK_AND_WHITE, s.area());
    assert_eq!(count(&s, 1), 256);
    // Half black over white is sRGB #7f7f7f, which has 21% of white's light.
    rgba.iter_mut().skip(3).step_by(4).for_each(|a| *a = 128);
    s.draw(&rgba, Inks::BLACK_AND_WHITE, s.area());
    assert!((50..58).contains(&count(&s, 1)));
}

#[test]
fn a_sheet_is_packed_as_panels_take_it() {
    let mut s = Sheet::new(10, 2, Inks::BLACK_AND_WHITE);
    assert_eq!(s.bytes(), [0xff; 4]);
    s.set(0, 1, 0);
    s.set(9, 1, 0);
    assert_eq!(s.bytes(), [0xff, 0xff, 0x7f, 0xbf]);
    assert_eq!(s.rows(Area::from((8, 1, 2, 1))).collect::<Vec<_>>(), [[0xbf]]);
    let mut s = Sheet::new(4, 1, Inks::GRAYS);
    s.set(1, 0, 0);
    assert_eq!(s.bytes(), [0b11_00_11_11]);
    let mut s = Sheet::new(3, 1, Inks::SIX);
    s.set(1, 0, 5);
    assert_eq!(s.bytes(), [0x15, 0x11]);
    assert_eq!([s.get(0, 0), s.get(1, 0), s.get(2, 0)], [1, 5, 1]);
}

/// A blank sheet with a black box on it.
fn boxed(area: (u32, u32, u32, u32)) -> Sheet {
    let mut s = Sheet::new(800, 480, Inks::BLACK_AND_WHITE);
    let (x, y, w, h) = area;
    for y in y..y + h {
        (x..x + w).for_each(|x| s.set(x, y, 0));
    }
    s
}

#[test]
fn only_what_changed_is_refreshed_until_its_ghosts_need_a_full_refresh() {
    let (blank, small) = (boxed((0, 0, 0, 0)), boxed((13, 50, 20, 9)));
    let mut p = Planner::new(PANEL);
    assert_eq!(p.next(0, &blank, &blank), Refresh::Full, "the first");
    assert_eq!(p.next(1000, &blank, &blank), Refresh::None);
    let area = Area::from((8, 50, 32, 9));
    for (i, (shown, wanted)) in [(&blank, &small), (&small, &blank), (&blank, &small)]
        .into_iter()
        .enumerate()
    {
        assert_eq!(p.next(2000 + i as u32 * 100, shown, wanted), Refresh::Part(area));
    }
    // Elsewhere there are no ghosts yet.
    let other = {
        let mut s = small.clone();
        s.set(700, 400, 0);
        s
    };
    assert_eq!(
        p.next(2300, &small, &other),
        Refresh::Part(Area::from((696, 400, 8, 1)))
    );
    assert_eq!(p.next(2400, &small, &blank), Refresh::Full);
    assert_eq!(p.next(2500, &blank, &small), Refresh::Part(area), "and it starts again");
}

#[test]
fn a_panel_rests_between_refreshes_and_gets_a_full_one_each_day() {
    let (blank, small) = (boxed((0, 0, 0, 0)), boxed((13, 50, 20, 9)));
    let mut p = Planner::new(PANEL);
    p.next(500, &blank, &blank);
    assert_eq!(p.next(520, &blank, &small), Refresh::Later(40));
    assert_eq!(p.next(520, &blank, &blank), Refresh::None);
    assert!(matches!(p.next(560, &blank, &small), Refresh::Part(_)));
    assert_eq!(p.next(499 + DAY, &small, &small), Refresh::None);
    assert_eq!(p.next(500 + DAY, &small, &small), Refresh::Full);
    // Most of the panel, at once.
    assert_eq!(p.next(1000 + DAY, &small, &boxed((0, 0, 800, 300))), Refresh::Full);
    // One with no quick refresh.
    let mut p = Planner::new(Panel { partials: 0, ..PANEL });
    p.next(0, &blank, &blank);
    assert_eq!(p.next(100, &blank, &small), Refresh::Full);
}

#[test]
fn what_a_planner_knows_outlives_a_deep_sleep() {
    let (blank, small) = (boxed((0, 0, 0, 0)), boxed((13, 50, 20, 9)));
    let (mut kept, mut slept) = (Planner::new(PANEL), Planner::from_bytes(PANEL, &[0; Planner::BYTES]));
    assert_eq!(kept, slept);
    for i in 0..12 {
        let (shown, wanted) = if i % 2 == 0 { (&blank, &small) } else { (&small, &blank) };
        let now = 1_000_000 + i * 100;
        assert_eq!(kept.next(now, shown, wanted), slept.next(now, shown, wanted));
        slept = Planner::from_bytes(PANEL, &slept.to_bytes());
        assert_eq!(kept, slept);
    }
}

#[test]
fn a_row_filled_at_once_is_the_same_as_dot_by_dot() {
    let gray = [120, 90, 60];
    for inks in [Inks::BLACK_AND_WHITE, Inks::GRAYS, Inks::SIX] {
        let mix = inks.mix(gray);
        for (from, to) in [(0, 40), (3, 5), (3, 8), (8, 9), (5, 37), (16, 24), (7, 7), (8, 8)] {
            let (mut fast, mut slow) = (Sheet::new(40, 9, inks), Sheet::new(40, 9, inks));
            for y in 0..9 {
                fast.fill(from..to, y, mix);
                (from..to).for_each(|x| slow.set(x, y, mix.at(x, y)));
            }
            assert_eq!(fast, slow, "{from} to {to}, {inks:?}");
        }
    }
}
