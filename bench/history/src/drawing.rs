//! Drawing alone: Ruin against ThorVG, which draws shapes and text and is no UI library. A table of the newest times,
//! at both scales. The performance history has the releases before.

use crate::chart::{Chart, Scene, Theme, WIDTH};
use crate::history::Release;
use std::fmt::Write;

// As bench/src/drawing/scenes.rs draws them.
const SCENES: &[Scene] = &[
    ("boxes", "Move boxes", "400 rounded boxes"),
    ("one-box", "Recolor one box", "1 of 1,000 boxes"),
    ("curves", "Turn shapes", "200 curved shapes"),
    ("lines", "Turn lines", "200 curved lines"),
    ("gradients", "Move gradients", "60 big shapes"),
    ("text", "Move a page of text", "120 lines at 14 px"),
    ("zoom-text", "Zoom text", "10 lines, up to 3×"),
    ("picture", "Zoom a picture", "A campfire, full window"),
];
const ROW: u32 = 58;
const TOP: u32 = 122;
const LEFT: f64 = 216.;

pub fn chart(history: &[Release], theme: Theme) -> Chart {
    let (ink, muted) = (theme.ink, theme.muted);
    let drawn = |r: &&Release| r.drawing.iter().any(|times| !times.is_empty());
    // Main stands in until a release has the test.
    let newest = history.iter().rev().filter(drawn).min_by_key(|r| r.main.is_some());
    let bottom = TOP + ROW * SCENES.len() as u32;
    let mut chart = Chart::blank("Drawing alone · Ruin and ThorVG on the CPU", bottom + 40, theme);
    chart.text(
        (14., 27),
        "Drawing alone · Time to draw a frame on the CPU",
        19,
        ink,
        700,
        "start",
    );
    let Some(newest) = newest else {
        chart.text((14., 52), "Not measured yet", 15, muted, 400, "start");
        chart.svg.push_str("</svg>\n");
        return chart;
    };
    let version = match &newest.main {
        Some(commit) => format!("main at {commit}"),
        None => format!("v{}", newest.version),
    };
    chart.text((946., 27), &version, 17, ink, 600, "end");
    chart.text(
        (14., 50),
        "The same shapes, text and places, handed to both",
        14,
        muted,
        400,
        "start",
    );
    chart.text((946., 50), &newest.cpu, 14, muted, 400, "end");
    chart.text((14., 104), "Scene", 17, ink, 700, "start");
    let width = (f64::from(WIDTH) - LEFT - 14.) / 4.;
    for (i, scale) in ["1280 × 720", "2560 × 1440"].into_iter().enumerate() {
        let left = LEFT + width * 2. * i as f64;
        chart.text((left + width, 80), scale, 15, muted, 600, "middle");
        for (k, (library, color)) in [("Ruin", theme.colors[0]), ("ThorVG", theme.colors[3])]
            .into_iter()
            .enumerate()
        {
            let x = left + width * k as f64;
            chart.text((x + width / 2., 104), library, 17, color, 700, "middle");
            writeln!(
                chart.svg,
                r#"<path d="M{x:.1} {TOP}V{bottom}" stroke="{}" opacity=".65"/>"#,
                theme.grid
            )
            .unwrap();
        }
    }
    for (j, &(key, name, detail)) in SCENES.iter().enumerate() {
        let top = TOP + ROW * j as u32;
        chart.divider(top, theme);
        chart.text((14., top + 25), name, 16, ink, 600, "start");
        chart.text((14., top + 45), detail, 14, muted, 400, "start");
        for (i, times) in newest.drawing.iter().enumerate() {
            let time = |library| times.get(key)?.get(library).copied();
            let pair = [time("ruin-cpu"), time("thorvg-sw")];
            for (k, us) in pair.into_iter().enumerate() {
                let x = LEFT + width * (i * 2 + k) as f64;
                match (us, pair) {
                    (Some(us), [Some(a), Some(b)]) if a.min(b) > 0. => {
                        chart.compared((x + 12., x + width - 12., top + 35), us, a.min(b), theme);
                    }
                    _ => chart.text((x + width / 2., top + 35), "–", 18, muted, 400, "middle"),
                }
            }
        }
    }
    chart.divider(bottom, theme);
    chart.text(
        (480., bottom + 26),
        "1× is the faster of the two. Each is timed on one thread and on several, and the faster setting is shown.",
        14,
        muted,
        400,
        "middle",
    );
    chart.svg.push_str("</svg>\n");
    chart
}
