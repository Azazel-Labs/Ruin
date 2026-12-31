//! The vector images embedded in the README and on the front page.

use crate::history::{Release, Times};
use std::fmt::Write;

pub const WIDTH: u32 = 960;
const ROW: u32 = 116;
const SPAN: u32 = 64;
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
    title: "Time to draw a frame · 1× software",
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
        ("ruin-cpu", "Ruin"),
        ("imgui-wgpu", "Dear ImGui"),
        ("egui-wgpu", "egui"),
        ("rmlui-gl3", "RmlUi"),
        ("thorvg-sw", "ThorVG"),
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
    inset: &'static str,
    colors: [&'static str; 5],
}

pub const LIGHT: Theme = Theme {
    paper: "#ffffff",
    ink: "#1f2328",
    muted: "#59636e",
    grid: "#d1d9e0",
    inset: "#e7edf4",
    colors: ["#0969da", "#b44809", "#087960", "#ad3878", "#7150bc"],
};
pub const DARK: Theme = Theme {
    paper: "#0d1117",
    ink: "#f0f6fc",
    muted: "#a1adb9",
    grid: "#303a46",
    inset: "#1c2632",
    colors: ["#65b0ff", "#ff995a", "#53d7b5", "#ff8dcc", "#bf9cff"],
};

pub struct Chart {
    pub svg: String,
    pub height: u32,
    pub points: Vec<(f64, f64, &'static str)>,
    pub heading: (u32, &'static str),
}

// Keep the units the same across the entire grid. A switch from µs to ms
// between adjacent columns makes a thousandfold difference easy to miss.
fn number(value: f64) -> String {
    let digits = (2. - value.log10().floor()).clamp(0., 6.) as usize;
    let mut number = format!("{value:.digits$}");
    if digits == 0 {
        let mut end = number.len();
        while end > 3 {
            end -= 3;
            number.insert(end, ',');
        }
        number
    } else {
        number.trim_end_matches('0').trim_end_matches('.').into()
    }
}

fn duration(us: f64) -> String {
    format!("{} µs", number(us))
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

// Both scales start at zero. All the main lines in one row share the same
// ceiling, as do the insets for series that fit in the bottom sixth.
struct Scale {
    high: f64,
    cutoff: f64,
    detail: f64,
}

impl Scale {
    fn for_row(peaks: &[f64]) -> Self {
        let high = ceiling(peaks.iter().copied().fold(0., f64::max));
        let cutoff = high / 6.;
        let small = peaks.iter().copied().filter(|&us| us <= cutoff);
        Self {
            high,
            cutoff,
            detail: ceiling(small.fold(0., f64::max)),
        }
    }
}

struct Plot {
    floor: u32,
    span: u32,
    high: f64,
}

impl Column {
    fn new(history: &[Release], index: usize, width: f64, color: &'static str) -> Self {
        let left = 162. + index as f64 * width + 16.;
        let right = left + width - 32.;
        let n = history.len();
        let xs: Vec<_> = (0..n)
            .map(|i| {
                if i == n - 1 {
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

    fn line(&mut self, column: &Column, plot: &Plot, values: &[Option<f64>]) {
        let color = column.color;
        let y = |us: f64| f64::from(plot.floor) - f64::from(plot.span) * (us / plot.high);
        let first = self.points.len();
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
        for &(x, y, _) in &self.points[first..] {
            let latest = x == column.right;
            if latest || values.len() <= 12 {
                let radius = if latest { 3 } else { 2 };
                write!(
                    self.svg,
                    r#"<circle cx="{x:.1}" cy="{y:.1}" r="{radius}" fill="{color}"/>"#
                )
                .unwrap();
            }
        }
        self.svg.push('\n');
    }

    fn plot(&mut self, col: &Column, top: u32, values: &[Option<f64>], peak: f64, scale: &Scale, theme: Theme) {
        let (left, right) = (col.left, col.right);
        let center = (left + right) / 2.;
        if values.iter().all(Option::is_none) {
            self.text((center, top + 62), "–", 18, theme.muted, 400, "middle");
            return;
        }
        let label = values
            .last()
            .copied()
            .flatten()
            .map(duration)
            .unwrap_or_else(|| "–".into());
        self.text((center, top + 24), &label, 18, theme.ink, 700, "middle");
        let floor = top + ROW - 14;
        for y in [floor - SPAN, floor - SPAN / 2, floor] {
            writeln!(
                self.svg,
                r#"<path d="M{left:.1} {y}H{right:.1}" stroke="{}"/>"#,
                theme.grid
            )
            .unwrap();
        }
        if !col.changes.is_empty() {
            self.svg.push_str("<path d=\"");
            for x in &col.changes {
                write!(self.svg, "M{x:.1} {}v{SPAN}", floor - SPAN).unwrap();
            }
            writeln!(
                self.svg,
                r#"" stroke="{}" opacity=".45" stroke-dasharray="2 4"/>"#,
                theme.muted
            )
            .unwrap();
        }
        self.line(
            col,
            &Plot {
                floor,
                span: SPAN,
                high: scale.high,
            },
            values,
        );
        if peak > 0. && peak <= scale.cutoff {
            // The original series remains visible below the inset. Preserve the
            // release positions and any gaps in the enlarged copy.
            writeln!(
                self.svg,
                r#"<rect x="{:.1}" y="{}" width="{:.1}" height="55" rx="5" fill="{}"/>"#,
                left - 5.,
                top + 32,
                right - left + 10.,
                theme.inset
            )
            .unwrap();
            self.text(
                (center, top + 47),
                &format!("Zoom · 0–{}", duration(scale.detail)),
                13,
                col.color,
                600,
                "middle",
            );
            self.line(
                col,
                &Plot {
                    floor: top + 81,
                    span: 27,
                    high: scale.detail,
                },
                values,
            );
        }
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
        let header = if completed { 110 } else { 93 };
        let bottom = header + ROW * scenes.len() as u32;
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
        chart.text(
            (946., 50),
            "Latest median in microseconds · lower is better",
            14,
            muted,
            400,
            "end",
        );
        chart.text((14., 80), "Scene", 17, theme.ink, 700, "start");
        let width = (f64::from(WIDTH) - 162.) / suite.libraries.len() as f64;
        let mut columns = Vec::new();
        for (k, &(lib, library)) in suite.libraries.iter().enumerate() {
            let col = Column::new(history, k, width, theme.colors[k]);
            let center = (col.left + col.right) / 2.;
            chart.text((center, 80), library, 17, col.color, 700, "middle");
            if completed {
                let renderer = match lib {
                    "imgui-wgpu" | "egui-wgpu" => "wgpu · lavapipe",
                    "rmlui-gl3" => "GL3 · llvmpipe",
                    _ => "CPU",
                };
                chart.text((center, 99), renderer, 13, muted, 400, "middle");
            }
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
            columns.push(col);
        }
        for (j, &(key, name, detail)) in scenes.iter().enumerate() {
            let top = header + ROW * j as u32;
            let series: Vec<Vec<_>> = suite
                .libraries
                .iter()
                .map(|&(lib, _)| times.iter().map(|t| t.get(key)?.get(lib).copied()).collect())
                .collect();
            let peaks: Vec<_> = series
                .iter()
                .map(|values| values.iter().flatten().copied().fold(0., f64::max))
                .collect();
            let scale = Scale::for_row(&peaks);
            chart.divider(top, theme);
            chart.text((14., top + 24), name, 16, theme.ink, 600, "start");
            chart.text((14., top + 57), detail, 14, muted, 400, "start");
            let base = top + ROW - 10;
            chart.text((166., base - SPAN), &duration(scale.high), 13, muted, 400, "end");
            chart.text((166., base - SPAN / 2), &number(scale.high / 2.), 13, muted, 400, "end");
            chart.text((166., base), "0", 13, muted, 400, "end");
            for ((col, values), peak) in columns.iter().zip(&series).zip(peaks) {
                chart.plot(col, top, values, peak, &scale, theme);
            }
        }
        chart.divider(bottom, theme);
        chart.text(
            (480., bottom + 46),
            "One linear scale per row. Shaded insets enlarge the fastest lines. Dashed lines mark test or library changes.",
            14,
            muted,
            400,
            "middle",
        );
        chart.svg.push_str("</svg>\n");
        chart
    }
}
