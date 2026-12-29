//! Scrolling by moving pixels ([`cpu::Renderer`]): what a transform holds, moved by whole pixels, is moved in the
//! last drawing, and each drawing is the same as a fresh one.

use super::cpu_redrawn::assert_told;
use super::cpu_spans::{assert_same, banded};
use super::*;
use crate::paint::cpu::Region;

fn solid(rect: Rect, radii: [f32; 4], color: Color) -> Cmd {
    Cmd::Fill {
        shape: RRect::new(rect, radii),
        paint: Paint::Solid(color),
        joins: [false; 4],
    }
}

/// Rows of text, some big enough to be drawn from distance fields, some with backgrounds of their own, a border, a rounded box, a box at fractions of pixels and
/// a clip of their own, 300 pixels wide.
fn rows() -> (DisplayList, TextEngine) {
    let css = "body{margin:0;background:#fafbfc;font-family:Inter;font-size:14px}
        .r{height:24px;line-height:24px;padding-left:6px}
        .a{background:#e4ecfa}
        .b{border:1px solid #889;border-radius:5px}
        .c{background:#fc8;border-radius:7px;margin:0 9px}
        .f{background:#cfc;margin-left:3.3px;height:23.7px}
        .g{font-size:21px}
        .o{overflow:hidden;height:18px;background:#eee}";
    let mut body = String::new();
    for k in 0..40 {
        let class = ["r", "r a", "r b", "r c", "r f", "r o", "r a g"][k % 7];
        body.push_str(&format!("<div class=\"{class}\">Row {k:03} of the list</div>"));
    }
    let (list, _, engine) = draw_with_engine(&body, css, 300.0, 960.0);
    (list, engine)
}

/// The commands of a 400 by 300 page: `under` over its background, then the rows in a clip, moved by
/// `transform` (the command at `at`), then a scroll bar and a see-through box over part of them.
fn page(content: &DisplayList, under: Vec<Cmd>, clip: RRect, transform: [f32; 6]) -> (DisplayList, usize) {
    let mut cmds = vec![solid(
        Rect::new(0.0, 0.0, 400.0, 300.0),
        [0.0; 4],
        Color::rgba(0.9, 0.9, 0.92, 1.0),
    )];
    cmds.extend(under);
    cmds.push(Cmd::PushClip(clip));
    let at = cmds.len();
    cmds.push(Cmd::PushTransform(transform));
    cmds.extend(content.cmds.iter().cloned());
    cmds.push(Cmd::PopTransform);
    cmds.push(Cmd::PopClip);
    cmds.push(solid(
        Rect::new(342.0, 30.0, 6.0, 40.0),
        [3.0; 4],
        Color::rgba(0.4, 0.4, 0.4, 1.0),
    ));
    cmds.push(solid(
        Rect::new(250.0, 200.0, 120.0, 50.0),
        [0.0; 4],
        Color::rgba(0.0, 0.2, 0.6, 0.3),
    ));
    let list = DisplayList {
        size: (400.0, 300.0),
        canvas: Color::WHITE,
        cmds,
        glyphs: content.glyphs.clone(),
        ..DisplayList::default()
    };
    (list, at)
}

/// `list` scrolled through `offsets` (the transform at `at` moved to each), its scroll bar following, and
/// `also` changed with each step: each drawing, in bands and on one thread, is the same as a fresh one.
/// Returns how many drawings moved pixels, of each renderer.
fn scroll_through(
    list: &mut DisplayList,
    at: usize,
    offsets: &[[f32; 2]],
    also: &mut dyn FnMut(&mut DisplayList) -> Vec<usize>,
    engine: &mut TextEngine,
    what: &str,
) -> (usize, usize) {
    let mut renderers = [banded(), cpu::Renderer::new()];
    for r in &mut renderers {
        r.render(list, engine, None);
    }
    let bar = list.cmds.len() - 2;
    for (step, &[x, y]) in offsets.iter().enumerate() {
        let Cmd::PushTransform(t) = &mut list.cmds[at] else {
            panic!("a transform")
        };
        (t[4], t[5]) = (x, y);
        if let Cmd::Fill { shape, .. } = &mut list.cmds[bar] {
            shape.rect.y = 30.0 + (-y).rem_euclid(200.0);
        }
        let mut changed = vec![at..at + 1, bar..bar + 1];
        changed.extend(also(list).into_iter().map(|i| i..i + 1));
        changed.sort_by_key(|r| r.start);
        let expected = cpu::render(list, engine);
        for (k, r) in renderers.iter_mut().enumerate() {
            let before = r.image().clone();
            let actual = r.render(list, engine, Some(&changed)).clone();
            assert_told(&before, r, &format!("{what}, step {step}, renderer {k}"));
            assert_same(
                &expected,
                &actual,
                &format!("{what}, step {step} to {x}, {y}, renderer {k}"),
            );
        }
    }
    (renderers[0].scrolled, renderers[1].scrolled)
}

const VIEW: Rect = Rect {
    x: 20.0,
    y: 30.0,
    w: 320.0,
    h: 240.0,
};

/// Rows scrolled by whole pixels move the pixels drawn, up and down and across; by fractions, or past what's
/// shown, they're drawn again.
#[test]
fn scrolled_rows_move_their_pixels() {
    let (content, mut engine) = rows();
    let (mut list, at) = page(
        &content,
        Vec::new(),
        RRect::new(VIEW, [0.0; 4]),
        [1.0, 0.0, 0.0, 1.0, 20.0, 30.0],
    );
    let offsets = [
        [20.0, 13.0],
        [20.0, -4.0],
        [20.0, -21.0],
        [20.0, -20.0],
        // By fractions of pixels: drawn again.
        [20.0, -20.5],
        [20.0, -37.0],
        // Further than what's shown.
        [20.0, -300.0],
        [20.0, -305.0],
        // Across too.
        [23.0, -305.0],
        [18.0, -290.0],
        [18.0, -650.0],
        [18.0, -652.0],
    ];
    let moved = scroll_through(&mut list, at, &offsets, &mut |_| Vec::new(), &mut engine, "rows");
    assert_eq!(moved, (8, 8), "pixels moved");
}

/// Rows that slide out past the page's edges, some drawn again beside those whose pixels move, draw only in the page.
#[test]
fn rows_that_slide_off_the_page_draw_in_it() {
    let (content, mut engine) = rows();
    let whole = RRect::new(Rect::new(0.0, 0.0, 400.0, 300.0), [0.0; 4]);
    let (mut list, at) = page(&content, Vec::new(), whole, [1.0, 0.0, 0.0, 1.0, 20.0, 0.0]);
    let offsets = [
        [90.0, 0.0],
        [130.0, 0.0],
        [170.0, -20.0],
        [30.0, -20.0],
        [-60.0, -650.0],
        [-90.0, -630.0],
    ];
    let moved = scroll_through(
        &mut list,
        at,
        &offsets,
        &mut |_| Vec::new(),
        &mut engine,
        "sliding rows",
    );
    // The long jump down leaves nothing to move.
    assert_eq!(moved, (5, 5), "pixels moved");
}

/// What changes in the rows as they scroll is drawn again where it was, where its pixels moved and where it is;
/// the rest moves.
#[test]
fn rows_that_change_as_they_scroll_draw_again() {
    let (content, mut engine) = rows();
    let (mut list, at) = page(
        &content,
        Vec::new(),
        RRect::new(VIEW, [0.0; 4]),
        [1.0, 0.0, 0.0, 1.0, 20.0, 30.0],
    );
    let fills: Vec<usize> = (at + 1..list.cmds.len() - 3)
        .filter(|&i| matches!(list.cmds[i], Cmd::Fill { .. }))
        .collect();
    let mut step = 0;
    let mut change = |list: &mut DisplayList| {
        step += 1;
        // A row's background changes color (every other step, a row in view; else its place too), and another's
        // text moves.
        let i = if step % 2 == 1 {
            fills[1]
        } else {
            fills[step * 5 % fills.len()]
        };
        if let Cmd::Fill { shape, paint, .. } = &mut list.cmds[i] {
            if step % 2 == 0 {
                shape.rect.x += 1.5;
            }
            *paint = Paint::Solid(Color::rgba(0.1 * (step % 10) as f32, 0.5, 0.5, 1.0));
        }
        let glyphs = (at + 1..list.cmds.len() - 3).filter(|&i| matches!(list.cmds[i], Cmd::Glyphs { .. }));
        let g = glyphs.clone().nth(step * 3 % glyphs.count()).expect("text");
        if let Cmd::Glyphs { origin, .. } = &mut list.cmds[g] {
            origin[0] += 2.0;
        }
        vec![i, g]
    };
    let offsets = [[20.0, 17.0], [20.0, 0.0], [20.0, -17.0], [20.0, -34.0], [21.0, -51.0]];
    let moved = scroll_through(&mut list, at, &offsets, &mut change, &mut engine, "changing rows");
    assert_eq!(moved, (5, 5), "pixels moved");
}

/// A case of what's under a scroller: name, what's drawn under it, its clip, its transform and how many
/// frames should scroll by moving pixels.
type Case = (&'static str, Vec<Cmd>, RRect, [f32; 6], usize);

/// Rows scrolled over what isn't one color, in a rounded clip, through a transform that scales, or with
/// something under them changing, are drawn again, as fresh; in a clip at fractions of pixels, the pixels it
/// covers whole move.
#[test]
fn rows_scrolled_over_what_moves_not_draw_again() {
    let (content, mut engine) = rows();
    let offsets = [[20.0, 13.0], [20.0, -4.0], [20.0, -21.0]];
    let plain = RRect::new(VIEW, [0.0; 4]);
    let moves = [1.0, 0.0, 0.0, 1.0, 20.0, 30.0];
    let cases: Vec<Case> = vec![
        (
            "over a box",
            vec![solid(
                Rect::new(0.0, 100.0, 100.0, 50.0),
                [0.0; 4],
                Color::rgba(0.7, 0.2, 0.2, 1.0),
            )],
            plain,
            moves,
            0,
        ),
        (
            "over a see-through box",
            vec![solid(
                Rect::new(0.0, 0.0, 400.0, 300.0),
                [0.0; 4],
                Color::rgba(0.7, 0.2, 0.2, 0.5),
            )],
            plain,
            moves,
            0,
        ),
        ("in a rounded clip", Vec::new(), RRect::new(VIEW, [12.0; 4]), moves, 0),
        ("scaled", Vec::new(), plain, [1.25, 0.0, 0.0, 1.25, 20.0, 30.0], 0),
        (
            "in a clip at fractions of pixels",
            Vec::new(),
            RRect::new(Rect::new(20.3, 30.6, 319.2, 240.0), [0.0; 4]),
            moves,
            3,
        ),
    ];
    for (what, under, clip, transform, count) in cases {
        let (mut list, at) = page(&content, under, clip, transform);
        let moved = scroll_through(&mut list, at, &offsets, &mut |_| Vec::new(), &mut engine, what);
        assert_eq!(moved, (count, count), "{what}: pixels moved");
    }
    // Under them, a box that changes color as they scroll.
    let under = vec![solid(
        Rect::new(0.0, 100.0, 400.0, 150.0),
        [0.0; 4],
        Color::rgba(0.7, 0.2, 0.2, 1.0),
    )];
    let (mut list, at) = page(&content, under, plain, moves);
    let mut step = 0.0;
    let mut change = |list: &mut DisplayList| {
        step += 0.1;
        list.cmds[1] = solid(
            Rect::new(0.0, 100.0, 400.0, 150.0),
            [0.0; 4],
            Color::rgba(step, 0.2, 0.2, 1.0),
        );
        vec![1]
    };
    let moved = scroll_through(
        &mut list,
        at,
        &offsets,
        &mut change,
        &mut engine,
        "over a box that changes",
    );
    assert_eq!(moved, (0, 0), "over a box that changes: pixels moved");
}

/// Pixels moved in place, a band of rows at a time, on several threads and one, are where they'd be moved one
/// by one, whichever way and however far.
#[test]
fn pixels_move_as_one_by_one() {
    let (w, h) = (300usize, 400usize);
    let start: Vec<u8> = (0..w * h * 4).map(|i| (i * 7 % 251) as u8).collect();
    let jobs: [&dyn crate::jobs::Jobs; 2] = [&crate::jobs::Scoped(4), &crate::jobs::Serial];
    for (dx, dy) in [
        (0, -17),
        (0, 17),
        (3, -1),
        (-5, 0),
        (0, -150),
        (2, 151),
        (0, -390),
        (-280, 3),
    ] {
        let to = Region {
            x0: 10usize.max(dx.max(0) as usize),
            y0: 5usize.max(dy.max(0) as usize),
            x1: (290usize).min((w as isize + dx.min(0)) as usize),
            y1: (398usize).min((h as isize + dy.min(0)) as usize),
        };
        let mut expected = start.clone();
        for y in to.y0..to.y1 {
            for x in to.x0..to.x1 {
                let (sx, sy) = ((x as isize - dx) as usize, (y as isize - dy) as usize);
                let s = (sy * w + sx) * 4;
                expected[(y * w + x) * 4..(y * w + x) * 4 + 4].copy_from_slice(&start[s..s + 4]);
            }
        }
        for jobs in jobs {
            let mut image = cpu::Image {
                width: w as u32,
                height: h as u32,
                pixels: start.clone(),
            };
            cpu::shift(jobs, &mut image, to, (dx, dy), &mut Vec::new());
            assert!(
                image.pixels == expected,
                "moved by {dx}, {dy} on {} threads",
                jobs.threads()
            );
        }
    }
}
