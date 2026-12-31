
use super::*;

/// Whether `rects` (texels) cover page rectangle `b`'s texels in a target at the page's origin.
fn covers(rects: &[[u32; 4]], b: &[f32; 4]) -> bool {
    let (x0, y0, x1, y1) = (
        b[0].floor() as u32,
        b[1].floor() as u32,
        b[2].ceil() as u32,
        b[3].ceil() as u32,
    );
    (y0..y1).all(|y| {
        (x0..x1).all(|x| {
            rects
                .iter()
                .any(|r| x >= r[0] && x < r[0] + r[2] && y >= r[1] && y < r[1] + r[3])
        })
    })
}

#[test]
fn many_small_changes_merge_into_a_few_rectangles_that_cover_them() {
    // Digits along a column of a wide target, and a few far apart: hundreds of rectangles.
    let mut found = Vec::new();
    for row in 0..40 {
        for digit in 0..6 {
            let x = 20.0 + digit as f32 * 9.0;
            let y = 12.0 + row as f32 * 17.0;
            found.push([x, y, x + 8.0, y + 12.0]);
        }
    }
    found.push([1200.0, 30.0, 1210.0, 44.0]);
    found.push([900.0, 600.0, 903.0, 640.0]);
    let rects = texels(&found, ((0.0, 0.0), (1280, 720))).expect("a few rectangles");
    assert!(rects.len() <= RECTS, "{rects:?}");
    assert!(found.iter().all(|b| covers(&rects, b)), "{rects:?}");
    let drawn: u64 = rects.iter().map(|r| u64::from(r[2]) * u64::from(r[3])).sum();
    assert!(drawn < 1280 * 720 / 4, "{rects:?}");
}

#[test]
fn many_changes_over_most_of_the_target_are_all_of_it() {
    let mut found = Vec::new();
    for row in 0..16 {
        for col in 0..8 {
            for digit in 0..6 {
                let x = 16.0 + col as f32 * 156.0 + 50.0 + digit as f32 * 9.0;
                let y = 16.0 + row as f32 * 36.0;
                found.push([x - 50.0, y, x + 100.0, y + 30.0]);
            }
        }
    }
    assert_eq!(texels(&found, ((0.0, 0.0), (1280, 720))), None);
}

#[test]
fn many_changes_draw_all_of_it_where_that_costs_less() {
    let frame = ((0.0, 0.0), (1280, 720));
    // A list's rows of text on a page with nothing else: all of it is a few glyphs, less than the copy.
    let rows: Vec<_> = (0..22)
        .flat_map(|row| (0..9).map(move |c| (20.0 + c as f32 * 8.0, 20.0 + row as f32 * 30.0)))
        .map(|(x, y)| [x, y, x + 8.0, y + 12.0])
        .collect();
    let pieces = texels(&rows, frame).expect("a column");
    assert!(whole_costs_less(rows.iter().copied(), &pieces, frame), "{pieces:?}");
    // The same rows beside pictures over the whole page, twice: those needn't be drawn again.
    let under = [[0.0, 0.0, 1280.0, 720.0]; 2];
    let page = || under.iter().chain(&rows).copied();
    assert!(!whole_costs_less(page(), &pieces, frame), "{pieces:?}");
    // Digits in each button of a grid: pieces of most columns, each of many short runs.
    let (mut page, mut digits) = (Vec::new(), Vec::new());
    for k in 0..128 {
        let (x, y) = (16.0 + (k % 8) as f32 * 156.0, 16.0 + (k / 8) as f32 * 36.0);
        page.push([x, y, x + 150.0, y + 30.0]);
        for digit in 0..6 {
            let x = x + 50.0 + digit as f32 * 9.0;
            page.push([x, y + 9.0, x + 8.0, y + 21.0]);
            digits.push([x, y + 9.0, x + 8.0, y + 21.0]);
        }
    }
    if let Some(pieces) = texels(&digits, frame) {
        assert!(whole_costs_less(page.iter().copied(), &pieces, frame), "{pieces:?}");
    }
}

#[test]
fn a_rectangle_across_cells_comes_back_whole() {
    let mut found = vec![[100.0, 100.0, 700.0, 500.0]];
    // Enough far apart ones to gather.
    for k in 0..CELLS * CELLS {
        let x = 1000.0 + (k % 6) as f32 * 40.0;
        let y = 560.0 + (k / 6) as f32 * 25.0;
        found.push([x, y, x + 4.0, y + 4.0]);
    }
    let rects = texels(&found, ((0.0, 0.0), (1280, 720))).expect("a few rectangles");
    assert!(found.iter().all(|b| covers(&rects, b)), "{rects:?}");
    assert!(rects.contains(&[98, 98, 604, 404]), "{rects:?}");
}

#[test]
fn an_estimate_holds_while_about_as_much_changes() {
    let frame = ((0.0, 0.0), (800, 600));
    let made = Estimate {
        whole: true,
        pieces: 2,
        filled: 2000.0,
        frame,
        looks: 1,
    };
    let holds = |e: Estimate, pieces: &[[u32; 4]], frame| e.holds(pieces, frame);
    assert!(holds(made, &[[0, 0, 100, 10], [0, 50, 110, 10]], frame));
    assert!(!holds(made, &[[0, 0, 100, 10], [0, 50, 200, 10]], frame), "more of it");
    assert!(!holds(made, &[[0, 0, 200, 10]], frame), "other pieces");
    assert!(
        !holds(made, &[[0, 0, 100, 10], [0, 50, 100, 10]], ((0.0, 9.0), (800, 600))),
        "scrolled"
    );
    assert!(
        !holds(
            Estimate { looks: PROBE, ..made },
            &[[0, 0, 100, 10], [0, 50, 100, 10]],
            frame
        ),
        "old"
    );
}
