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
    chart.svg = chart.svg.replace("No Linux releases measured yet", "");
    assert!(verify("empty.svg", &chart).unwrap_err().contains("heading"));
}
