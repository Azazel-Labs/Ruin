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
        main: None,
        cpu: String::new(),
        changed: false,
        prepare: Times::new(),
        complete,
    };
    Chart::new(&[release], &chart::COMPLETE, chart::DARK)
}

#[test]
fn a_zero_time_still_has_a_visible_point_but_no_multiplier() {
    let chart = sample();
    assert!(!chart.svg.contains(">1×</text>"));
    assert!(chart.svg.contains(">0 µs</text>"));
    assert_eq!(chart.points.len(), 1);
    verify("sample.svg", &chart).unwrap();
}

#[test]
fn latest_times_compare_libraries_and_trends_compare_releases() {
    // Equal proportional changes should look the same regardless of duration.
    let releases: Vec<_> = (0..3)
        .map(|i| {
            let mut row = std::collections::BTreeMap::from([
                ("ruin-cpu".into(), [1., 0., 49.924][i]),
                ("imgui-wgpu".into(), [100., 150., 200.][i]),
                ("egui-wgpu".into(), [1000., 1500., 2000.][i]),
                ("rmlui-gl3".into(), [30., 20., 10.][i]),
                ("thorvg-sw".into(), 44.203),
            ]);
            if i == 1 {
                row.remove("ruin-cpu");
            }
            if i == 2 {
                row.remove("rmlui-gl3");
            }
            Release {
                version: format!("0.219.{i}"),
                main: None,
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
        assert!(!chart.svg.contains("Zoom"));
        assert_eq!(chart.svg.matches(">1×</text>").count(), 1);
        for label in [
            "49.9 µs",
            "1.13×",
            "200 µs",
            "4.52×",
            "2,000 µs",
            "45.2×",
            "–",
            "44.2 µs",
        ] {
            assert!(chart.svg.contains(&format!(">{label}</text>")), "{label}");
        }
        let points = &chart.points;
        assert_eq!(points.len(), 13);
        let imgui = &points[2..5];
        let egui = &points[5..8];
        for (a, b) in imgui.iter().zip(egui) {
            assert_eq!(a.1, b.1);
        }
        assert!(imgui[0].1 > imgui[2].1);
        assert!(points[8].1 < points[9].1);
    }
}

#[test]
fn only_exact_ties_share_the_fastest_marker() {
    for (times, winners) in [([100., 100., 100.1], 2), ([0., 10., 20.], 0)] {
        let mut row = Times::new();
        for (library, time) in ["ruin", "dear-imgui", "egui"].into_iter().zip(times) {
            row.entry("hover".into()).or_default().insert(library.into(), time);
        }
        let release = Release {
            version: "1.0.0".into(),
            main: None,
            cpu: String::new(),
            changed: false,
            prepare: row,
            complete: Times::new(),
        };
        let chart = Chart::new(&[release], &chart::PREPARE, chart::LIGHT);
        assert_eq!(chart.svg.matches(">1×</text>").count(), winners);
        assert_eq!(chart.svg.contains("&lt;1.01×"), winners == 2);
        assert!(!chart.svg.contains("inf") && !chart.svg.contains("NaN"));
        verify("ties.svg", &chart).unwrap();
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
