//! Corners with one radius and with two, `border-radius: 50% / 60% 60% 40% 40%`, as Chrome draws them.

use std::ops::Range;

use super::*;

const VP: Viewport = Viewport {
    width: 120.0,
    height: 80.0,
    auto_height: false,
};

/// docs/fixtures/corner-shapes-oracle.html, as Chrome draws it: each case's name, its CSS, and how much of each fourth
/// row its box covers left and right of the middle.
const ORACLE: &str = include_str!("../../../../../docs/fixtures/corner-shapes-oracle.txt");

fn page(css: &str) -> String {
    format!(
        r#"<html><head><style>body {{ margin: 0 }} div {{ position: absolute; left: 10px; top: 10px; width: 100px;
        height: 60px; box-sizing: border-box; background: black; {css} }}</style></head><body><div id="d"></div></body>
        </html>"#
    )
}

/// The most either half is off.
fn off(got: [f32; 2], want: &[f32]) -> f32 {
    got.iter().zip(want).fold(0.0, |m, (g, w)| m.max((g - w).abs()))
}

/// How much of row `y` is covered left and right of the middle.
fn halves(image: &Image, y: usize) -> [f32; 2] {
    let w = image.width as usize;
    let sum = |xs: Range<usize>| xs.map(|x| f32::from(image.pixels[4 * (y * w + x) + 3])).sum::<f32>() / 255.0;
    [sum(0..w / 2), sum(w / 2..w)]
}

#[test]
fn corners_are_shaped_as_chrome_shapes_them() {
    assert_eq!(assert_as_chrome(ORACLE, 0.0), 16);
}

/// Every case of `oracle` drawn as Chrome draws it, but for `slack` of how much the rows around one differ: how many
/// cases there are.
pub(super) fn assert_as_chrome(oracle: &str, slack: f32) -> usize {
    let mut wrong = Vec::new();
    let mut cases = 0;
    for line in oracle.lines().filter(|l| !l.is_empty()) {
        let mut fields = line.split('|');
        let (name, css) = (fields.next().unwrap(), fields.next().unwrap());
        let mut doc = Document::from_html("corner.html", &page(css));
        assert!(doc.diagnostics().is_empty(), "{name}: {:?}", doc.diagnostics());
        let frame = doc.frame(VP);
        let image = doc.render(&frame, 1.0);
        cases += 1;
        let rows: Vec<Vec<f32>> = fields
            .map(|row| row.split(' ').map(|v| v.parse().unwrap()).collect())
            .collect();
        for (row, want) in rows.iter().enumerate() {
            let got = halves(&image, 10 + 4 * row);
            // Chrome's coverage of a curve that runs nearly along a row is up to two pixels short of the shape's own
            // (see `ellipses_cover_what_their_shape_does`).
            let around = [row.saturating_sub(1), (row + 1).min(rows.len() - 1)].map(|r| &rows[r]);
            let turn = around[0]
                .iter()
                .zip(around[1])
                .fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
            let most = slack * turn + if (2..13).contains(&row) { 0.5 } else { 2.0 };
            if off(got, want) > most {
                wrong.push(format!("{name}, row {}: {got:.2?}, Chrome {want:?}", 10 + 4 * row));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    cases
}

#[test]
fn ellipses_cover_what_their_shape_does() {
    // Each corner's radii, top left first, in the 100 by 60 box.
    let cases: [(&str, [[f32; 2]; 4]); 4] = [
        ("50%", [[50.0, 30.0]; 4]),
        (
            "50% / 60% 60% 40% 40%",
            [[50.0, 36.0], [50.0, 36.0], [50.0, 24.0], [50.0, 24.0]],
        ),
        ("40px / 10px", [[40.0, 10.0]; 4]),
        ("60px 0 0 0 / 20px 0 0 0", [[60.0, 20.0], [0.0; 2], [0.0; 2], [0.0; 2]]),
    ];
    for (css, corners) in cases {
        let mut doc = Document::from_html("ellipse.html", &page(&format!("border-radius: {css}")));
        let frame = doc.frame(VP);
        let image = doc.render(&frame, 1.0);
        for row in 0..60 {
            // How far in from its side corner `k`'s curve is, over the row's height.
            let inset = |k: usize, y: f32| {
                let [rx, ry] = corners[k];
                let up = if k < 2 { ry - y } else { y - (60.0 - ry) };
                if up <= 0.0 {
                    0.0
                } else {
                    rx * (1.0 - (1.0 - (up / ry).powi(2)).sqrt())
                }
            };
            let steps = 200;
            let side = |top: usize, bottom: usize| {
                let at = |i: usize| row as f32 + (i as f32 + 0.5) / steps as f32;
                let covered = |i: usize| 50.0 - inset(top, at(i)).max(inset(bottom, at(i)));
                // A corner wider than half the box takes from the other half too.
                let mine = (0..steps).map(|i| covered(i).max(0.0)).sum::<f32>() / steps as f32;
                let over = (0..steps).map(|i| (-covered(i)).max(0.0)).sum::<f32>() / steps as f32;
                (mine, over)
            };
            let ((left, over_left), (right, over_right)) = (side(0, 3), side(1, 2));
            let want = [left - over_right, right - over_left];
            let got = halves(&image, 10 + row);
            assert!(
                off(got, &want) < 0.25,
                "{css}, row {row}: {got:.2?}, its shape {want:.2?}"
            );
        }
    }
}

#[test]
fn clicks_land_inside_an_ellipses_curve_of_a_clip() {
    let css = "clip-path: inset(0 round 60px 0 0 0 / 20px 0 0 0)";
    let mut doc = Document::from_html("hit.html", &page(css));
    doc.update(VP);
    let d = doc.element_by_id("d");
    // 24 across and 8 down from the corner is inside its ellipse, 6 across and 8 down outside.
    assert_eq!(doc.hit_test(34.0, 18.0), d);
    assert_ne!(doc.hit_test(16.0, 18.0), d);
    assert_eq!(doc.hit_test(108.0, 12.0), d);
}
