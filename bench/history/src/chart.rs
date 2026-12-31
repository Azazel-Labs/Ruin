//! The vector images embedded in the README and on the front page.

use crate::history::{Release, Times};
use std::fmt::Write;

pub const WIDTH: u32 = 960;
const HEADER: u32 = 93;
const ROW: u32 = 94;
const SPAN: u32 = 48;
type Scene = (&'static str, &'static str, &'static str);

pub struct Suite {
    pub name: &'static str,
    title: &'static str,
    scenes: &'static [Scene],
    libraries: &'static [(&'static str, &'static str)],
    times: fn(&Release) -> &Times,
}

pub const PREPARE: Suite = Suite {
    name: "frames",
    title: "CPU preparation per frame",
    scenes: &[
        ("idle", "Idle dashboard", "1,500 cards"),
        ("hover", "Hover a button", "1,000 buttons"),
        ("scrolling", "Scroll a list", "10,000 rows"),
        ("spinners", "Animate spinners", "100 spinners"),
        ("restyle", "Switch themes", "1,500 cards"),
        ("live-numbers", "Update numbers", "1,000 values"),
        ("resize", "Resize a window", "1,400–1,600 px"),
    ],
    libraries: &[("ruin", "Ruin"), ("dear-imgui", "Dear ImGui"), ("egui", "egui")],
    times: |r| &r.prepare,
};

// Idle suppresses drawing. Pictures run only in Ruin. Neither compares completed frames.
pub const COMPLETE: Suite = Suite {
    name: "completed",
    title: "Completed frames · 1× software",
    scenes: &[
        ("redraw", "Redraw", "128 buttons"),
        ("hover", "Hover a button", "128 buttons"),
        ("counter", "One counter", "1 of 128 labels"),
        ("column", "One column", "16 of 128 labels"),
        ("numbers", "All numbers", "128 labels"),
        ("scroll", "Scroll a list", "10,000 rows"),
        ("resize", "Resize a window", "960–1,280 px"),
        ("spinners", "Animate spinners", "100 spinners"),
    ],
    libraries: &[
        ("ruin-cpu", "Ruin · CPU"),
        ("imgui-wgpu", "ImGui · wgpu"),
        ("egui-wgpu", "egui · wgpu"),
        ("rmlui-gl3", "RmlUi · GL3"),
        ("thorvg-sw", "ThorVG · CPU"),
    ],
    times: |r| &r.complete,
};

// Keep the library colors of the interactive charts.
#[derive(Clone, Copy)]
pub struct Theme {
    paper: &'static str,
    ink: &'static str,
    muted: &'static str,
    grid: &'static str,
    colors: [&'static str; 5],
}

pub const LIGHT: Theme = Theme {
    paper: "#ffffff",
    ink: "#1f2328",
    muted: "#59636e",
    grid: "#d1d9e0",
    colors: ["#0969da", "#b44809", "#087960", "#ad3878", "#7150bc"],
};
pub const DARK: Theme = Theme {
    paper: "#0d1117",
    ink: "#f0f6fc",
    muted: "#a1adb9",
    grid: "#303a46",
    colors: ["#65b0ff", "#ff995a", "#53d7b5", "#ff8dcc", "#bf9cff"],
};

pub struct Chart {
    pub svg: String,
    pub height: u32,
    pub points: Vec<(f64, f64, &'static str)>,
    pub heading: (u32, &'static str),
}

fn duration(us: f64) -> String {
    let (value, unit) = if us >= 1000. { (us / 1000., "ms") } else { (us, "µs") };
    // Three significant digits, or a whole number above 100.
    let digits = (2. - value.log10().floor()).clamp(0., 6.) as usize;
    let number = format!("{value:.digits$}");
    let number = if digits == 0 {
        &number
    } else {
        number.trim_end_matches('0').trim_end_matches('.')
    };
    format!("{number} {unit}")
}

/// First round number at or above the slowest frame. Leave room for an all-zero series.
fn ceiling(peak: f64) -> f64 {
    if peak == 0. {
        return 1.;
    }
    let step = 10f64.powi(peak.log10().floor() as i32);
    [1., 1.5, 2., 2.5, 3., 4., 5., 6., 8., 10.]
        .into_iter()
        .map(|n| n * step)
        .find(|&n| n >= peak)
        .unwrap_or(peak)
}

struct Column {
    left: f64,
    right: f64,
    xs: Vec<f64>,
    color: &'static str,
    changes: Vec<f64>,
}

impl Column {
    fn new(history: &[Release], index: usize, width: f64, color: &'static str) -> Self {
        let left = 162. + index as f64 * width + 16.;
        let right = left + width - 32.;
        let n = history.len();
        let xs: Vec<_> = (0..n)
            .map(|i| {
                if n == 1 {
                    right
                } else {
                    left + (right - left) * i as f64 / (n - 1) as f64
                }
            })
            .collect();
        let changes = xs
            .windows(2)
            .zip(history.iter().skip(1))
            .filter(|(_, r)| r.changed)
            .map(|(pair, _)| (pair[0] + pair[1]) / 2.)
            .collect();
        Self {
            left,
            right,
            xs,
            color,
            changes,
        }
    }
}

impl Chart {
    fn text(&mut self, (x, y): (f64, u32), label: &str, size: u32, color: &str, weight: u32, anchor: &str) {
        let label = label.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        writeln!(self.svg, r#"<text x="{x:.1}" y="{y}" fill="{color}" font-size="{size}" font-weight="{weight}" text-anchor="{anchor}">{label}</text>"#).unwrap();
    }

    fn divider(&mut self, y: u32, theme: Theme) {
        writeln!(self.svg, r#"<path d="M14 {y}H946" stroke="{}"/>"#, theme.grid).unwrap();
    }

    fn plot(&mut self, column: &Column, top: u32, values: &[Option<f64>], theme: Theme) {
        let (left, right, color) = (column.left, column.right, column.color);
        let Some(peak) = values.iter().flatten().copied().reduce(f64::max) else {
            self.text(((left + right) / 2., top + 52), "–", 18, theme.muted, 400, "middle");
            return;
        };
        let high = ceiling(peak);
        let floor = top + ROW - 13;
        let latest = values.last().copied().flatten();
        let label = latest.map(duration).unwrap_or_else(|| "–".into());
        self.text((left, top + 23), &duration(high), 13, theme.muted, 400, "start");
        self.text((left - 5., floor + 4), "0", 12, theme.muted, 400, "end");
        self.text((right, top + 23), &label, 17, color, 700, "end");
        for y in [floor - SPAN, floor - SPAN / 2, floor] {
            writeln!(
                self.svg,
                r#"<path d="M{left:.1} {y}H{right:.1}" stroke="{}"/>"#,
                theme.grid
            )
            .unwrap();
        }
        if !column.changes.is_empty() {
            self.svg.push_str("<path d=\"");
            for x in &column.changes {
                write!(self.svg, "M{x:.1} {}v{SPAN}", floor - SPAN).unwrap();
            }
            writeln!(
                self.svg,
                r#"" stroke="{}" opacity=".45" stroke-dasharray="2 4"/>"#,
                theme.muted
            )
            .unwrap();
        }
        let y = |us: f64| f64::from(floor) - f64::from(SPAN) * (us / high);
        let mut start = true;
        self.svg.push_str("<path d=\"");
        for (&x, value) in column.xs.iter().zip(values) {
            let Some(us) = *value else {
                start = true;
                continue;
            };
            let y = y(us);
            self.points.push((x, y, color));
            if start {
                // The round cap on a zero-length segment shows even an isolated measurement.
                write!(self.svg, "M{x:.1},{y:.1}h0").unwrap();
                start = false;
            } else {
                write!(self.svg, "L{x:.1},{y:.1}").unwrap();
            }
        }
        write!(
            self.svg,
            r#"" fill="none" stroke="{color}" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#
        )
        .unwrap();
        if let Some(us) = latest {
            write!(
                self.svg,
                r#"<circle cx="{right:.1}" cy="{:.1}" r="3" fill="{color}"/>"#,
                y(us)
            )
            .unwrap();
        }
        self.svg.push('\n');
    }

    pub fn new(history: &[Release], suite: &Suite, theme: Theme) -> Self {
        let times: Vec<_> = history.iter().map(suite.times).collect();
        // New completed-frame workloads appear with their first result.
        let mut scenes = suite.scenes.to_vec();
        let completed = suite.name == COMPLETE.name;
        if completed {
            scenes.retain(|(key, _, _)| {
                times.iter().any(|t| {
                    t.get(*key)
                        .is_some_and(|row| suite.libraries.iter().any(|(lib, _)| row.contains_key(*lib)))
                })
            });
        }
        let bottom = HEADER + ROW * scenes.len() as u32;
        let height = bottom + 56;
        let title = suite.title;
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{height}" viewBox="0 0 {WIDTH} {height}" font-family="Segoe UI, Arial, sans-serif" text-anchor="middle" role="img">
<title>{title} by Ruin release on Linux x64</title>
<rect width="100%" height="100%" rx="12" fill="{}"/>
"#,
            theme.paper
        );
        let mut chart = Self {
            svg,
            height,
            points: Vec::new(),
            heading: (27, theme.ink),
        };
        let count = history.len();
        let muted = theme.muted;
        if history.is_empty() || scenes.is_empty() {
            let message = if history.is_empty() {
                format!("No Linux releases measured from {} onward", crate::history::FIRST)
            } else {
                "No completed frames measured yet".into()
            };
            chart.heading = (height / 2, muted);
            chart.text((480., height / 2), &message, 14, muted, 400, "middle");
            chart.svg.push_str("</svg>\n");
            return chart;
        }
        let latest = &history[count - 1];
        let mut heading = format!("v{}", latest.version);
        if !latest.cpu.is_empty() {
            write!(heading, " · {}", latest.cpu).unwrap();
        }
        let plural = if count == 1 { "" } else { "s" };
        chart.text((14., 27), title, 19, theme.ink, 700, "start");
        chart.text(
            (14., 50),
            &format!("Linux x64 · {count} release{plural}"),
            14,
            muted,
            400,
            "start",
        );
        chart.text((946., 27), &heading, 17, theme.ink, 600, "end");
        chart.text((946., 50), "Latest medians · lower is better", 14, muted, 400, "end");
        chart.text((14., 80), "Scene", 16, theme.ink, 600, "start");
        for (j, &(_, name, detail)) in scenes.iter().enumerate() {
            let top = HEADER + ROW * j as u32;
            chart.divider(top, theme);
            chart.text((14., top + 43), name, 16, theme.ink, 600, "start");
            chart.text((14., top + 63), detail, 14, muted, 400, "start");
        }
        let width = (f64::from(WIDTH) - 162.) / suite.libraries.len() as f64;
        for (k, &(lib, library)) in suite.libraries.iter().enumerate() {
            let col = Column::new(history, k, width, theme.colors[k]);
            chart.text(((col.left + col.right) / 2., 80), library, 17, col.color, 700, "middle");
            if count > 1 {
                chart.text((col.left, bottom + 22), &history[0].version, 14, muted, 400, "start");
            }
            if count > 2 && !completed {
                chart.text(
                    (col.xs[count / 2], bottom + 22),
                    &history[count / 2].version,
                    14,
                    muted,
                    400,
                    "middle",
                );
            }
            chart.text((col.right, bottom + 22), &latest.version, 14, muted, 400, "end");
            for (j, &(key, _, _)) in scenes.iter().enumerate() {
                let values: Vec<_> = times.iter().map(|t| t.get(key)?.get(lib).copied()).collect();
                chart.plot(&col, HEADER + j as u32 * ROW, &values, theme);
            }
        }
        chart.divider(bottom, theme);
        chart.text(
            (480., bottom + 46),
            "Each plot runs from zero to its own labeled limit. Dashed lines mark changes to the test or libraries.",
            14,
            muted,
            400,
            "middle",
        );
        chart.svg.push_str("</svg>\n");
        chart
    }
}
