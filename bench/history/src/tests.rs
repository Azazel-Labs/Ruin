use super::*;
use history::{Release, Times};

fn sample() -> Chart {
    let mut complete = Times::new();
    complete
        .entry("counter".into())
        .or_default()
        .insert("ruin-cpu".into(), 0.);
    let release = Release {
        version: "1.0.0".into(),
        cpu: String::new(),
        changed: false,
        prepare: Times::new(),
        complete,
    };
    Chart::new(&[release], &chart::COMPLETE, chart::DARK)
}

#[test]
fn an_all_zero_series_still_has_a_scale_and_a_visible_point() {
    let chart = sample();
    assert!(chart.svg.contains(">1 µs</text>"));
    assert!(chart.svg.contains(">0 µs</text>"));
    assert_eq!(chart.points.len(), 1);
    verify("sample.svg", &chart).unwrap();
}

#[test]
fn five_libraries_share_one_linear_axis_and_the_fast_lines_keep_their_original_points() {
    // The middle release is missing in one series. Both copies must keep the gap.
    let releases: Vec<_> = (0..3)
        .map(|i| {
            let mut row = std::collections::BTreeMap::from([
                ("ruin-cpu".into(), 10.),
                ("imgui-wgpu".into(), 500.),
                ("egui-wgpu".into(), 1000.),
                ("rmlui-gl3".into(), 0.),
                ("thorvg-sw".into(), 20.),
            ]);
            if i == 1 {
                row.remove("ruin-cpu");
            }
            Release {
                version: format!("0.219.{i}"),
                cpu: String::new(),
                changed: false,
                prepare: Times::new(),
                complete: Times::from([("hover".into(), row)]),
            }
        })
        .collect();
    for theme in [chart::LIGHT, chart::DARK] {
        let chart = Chart::new(&releases, &chart::COMPLETE, theme);
        verify("shared.svg", &chart).unwrap();
        assert_eq!(chart.svg.matches("Zoom · 0–20 µs").count(), 2);
        assert_eq!(chart.svg.matches("1,000 µs").count(), 2);
        let points = &chart.points;
        assert_eq!(points.len(), 14 + 5);
        let (middle, top, zero) = (points[4].1, points[7].1, points[10].1);
        assert!(zero > top);
        assert_eq!(middle, (zero + top) / 2.);
        // The full-scale points sit at 1% and 2% of the same height.
        assert!((points[0].1 - (zero - (zero - top) * 0.01)).abs() < 1e-6);
        assert!((points[13].1 - (zero - (zero - top) * 0.02)).abs() < 1e-6);
        assert_eq!(points[0].0, points[2].0);
        assert_eq!(points[1].0, points[3].0);
        assert!(points[2].1 < points[0].1);
    }
}

#[test]
fn a_release_chart_survives_export_and_reopening_as_an_svg() {
    // Publish the original text labels so they remain selectable. Also check that
    // the self-contained version with outlined labels draws the same data.
    let mut chart = sample();
    let (mut doc, frame) = open("sample.svg", &chart).unwrap();
    chart.svg = doc.render_svg(&frame).unwrap();
    assert!(chart.svg.contains("<use ") && !chart.svg.contains("<image"));
    verify("export.svg", &chart).unwrap();
}

#[test]
fn valid_svg_that_lost_a_series_fails_even_with_its_label_and_grid() {
    let mut chart = sample();
    chart.svg = chart
        .svg
        .lines()
        .filter(|line| !line.contains("stroke-linecap") && !line.contains("<circle"))
        .collect();
    assert!(verify("missing.svg", &chart).unwrap_err().contains("missing #"));
}

#[test]
fn a_blank_placeholder_fails_too() {
    let mut chart = Chart::new(&[], &chart::COMPLETE, chart::LIGHT);
    chart.svg = chart.svg.replace("No Linux releases measured from 0.219.0 onward", "");
    assert!(verify("empty.svg", &chart).unwrap_err().contains("heading"));
}
