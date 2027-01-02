//! The vector images embedded in the README and on the front page.

use crate::history::{Release, Times};
use std::fmt::Write;

pub const WIDTH: u32 = 960;
const ROW: u32 = 85;
const SPAN: u32 = 37;
pub type Scene = (&'static str, &'static str, &'static str);

pub struct Suite {
    pub name: &'static str,
    title: &'static str,
    scenes: &'static [Scene],
    libraries: &'static [(&'static str, &'static str)],
    times: fn(&Release) -> &Times,
}

impl Suite {
    fn measured(&self, times: &Times, scene: &str) -> bool {
        times
            .get(scene)
            .is_some_and(|row| self.libraries.iter().any(|(lib, _)| row.contains_key(*lib)))
    }

    pub fn has_results(&self, release: &Release) -> bool {
        let times = (self.times)(release);
        self.scenes.iter().any(|(key, _, _)| self.measured(times, key))
    }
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

// Where nothing changed, Ruin draws nothing: its time over another library's compares checking for changes with
// drawing a window, so this row has times alone.
const NOTHING_CHANGED: &str = "redraw";

// Idle suppresses drawing. Pictures run only in Ruin. Neither compares completed frames. ThorVG is measured too, but
// it's for drawing alone, with no layout or controls: its times are in the performance history.
pub const COMPLETE: Suite = Suite {
    name: "completed",
    title: "CPU mode · Time to draw a frame",
    scenes: &[
        ("hover", "Hover a button", "128 buttons"),
        ("counter", "One counter", "1 of 128 labels"),
        ("column", "One column", "16 of 128 labels"),
        ("numbers", "All numbers", "128 labels"),
        ("scroll", "Scroll a list", "10,000 rows"),
        ("resize", "Resize a window", "960–1,280 px"),
        ("spinners", "Animate spinners", "100 spinners"),
        (NOTHING_CHANGED, "Nothing changed", "128 buttons"),
    ],
    libraries: &[
        ("ruin-cpu", "Ruin"),
        ("imgui-wgpu", "Dear ImGui"),
        ("egui-wgpu", "egui"),
        ("rmlui-gl3", "RmlUi"),
    ],
    times: |r| &r.complete,
};

// The current --rendered harness draws the shared scenes with these backends.
pub const GPU: Suite = Suite {
    name: "gpu",
    title: "GPU mode · Time to draw a frame",
    scenes: COMPLETE.scenes,
    libraries: &[
        ("ruin-gpu", "Ruin"),
        ("imgui-wgpu", "Dear ImGui"),
        ("egui-wgpu", "egui"),
    ],
    times: |r| &r.complete,
};

// Keep the library colors of the interactive charts.
#[derive(Clone, Copy)]
pub struct Theme {
    paper: &'static str,
    pub ink: &'static str,
    pub muted: &'static str,
    pub grid: &'static str,
    fastest: &'static str,
    badge: &'static str,
    multipliers: [[u8; 3]; 4],
    pub colors: [&'static str; 4],
}

pub const LIGHT: Theme = Theme {
    paper: "#ffffff",
    ink: "#1f2328",
    muted: "#59636e",
    grid: "#d1d9e0",
    fastest: "#116132",
    badge: "#daf5e4",
    multipliers: [[16, 117, 61], [73, 116, 16], [127, 106, 0], [147, 87, 0]],
    colors: ["#0969da", "#b44809", "#087960", "#ad3878"],
};
pub const DARK: Theme = Theme {
    paper: "#0d1117",
    ink: "#f0f6fc",
    muted: "#a1adb9",
    grid: "#303a46",
    fastest: "#79ecab",
    badge: "#153c2c",
    multipliers: [[105, 231, 151], [174, 234, 101], [255, 232, 83], [255, 194, 40]],
    colors: ["#65b0ff", "#ff995a", "#53d7b5", "#ff8dcc"],
};

impl Theme {
    // Fixed stops keep the same multiple the same color across scenes. A
    // 30,000× outlier mustn't make every other comparison look close to 1×.
    fn multiplier(self, ratio: f64) -> String {
        let [green, lime, yellow, gold] = self.multipliers;
        let (from, to, t) = if ratio <= 2. {
            (green, lime, ratio - 1.)
        } else if ratio <= 10. {
            (lime, yellow, (ratio - 2.) / 8.)
        } else {
            (yellow, gold, ((ratio - 10.) / 90.).min(1.))
        };
        let channel = |i: usize| (f64::from(from[i]) * (1. - t) + f64::from(to[i]) * t).round() as u8;
        format!("#{:02x}{:02x}{:02x}", channel(0), channel(1), channel(2))
    }
}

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

// Main's point stands this far past the newest release, or a release's step if that's more.
const APART: f64 = 34.;

// Compare only measured medians from this release, on this runner. A zero
// denominator or a lone result can't support a comparison.
fn fastest(series: &[Vec<Option<f64>>], release: usize) -> Option<f64> {
    let mut times = series.iter().filter_map(|s| s[release]);
    let first = times.next()?;
    let best = times.reduce(f64::min)?.min(first);
    (best > 0.).then_some(best)
}

// Change since each library's first nonzero time, on a common linear scale
// across the row. Missing releases stay in place and break the line.
fn trends(series: &mut [Vec<Option<f64>>]) -> f64 {
    let mut high = 1.0_f64;
    for values in series {
        let Some(first) = values.iter().flatten().copied().find(|&us| us > 0.) else {
            continue;
        };
        for value in values.iter_mut().flatten() {
            *value /= first;
            high = high.max(*value);
        }
    }
    high
}

struct Column {
    left: f64,
    right: f64,
    xs: Vec<f64>,
    // How many of `xs` are releases: main's point, if there's one, is past them.
    releases: usize,
    color: &'static str,
    changes: Vec<f64>,
}

impl Column {
    fn new(history: &[Release], index: usize, width: f64, color: &'static str) -> Self {
        let left = 148. + index as f64 * width + 12.;
        let right = left + width - 24.;
        let main = history.last().is_some_and(|r| r.main.is_some());
        let n = history.len() - usize::from(main);
        let end = if main {
            right - APART.max((right - left) / n as f64)
        } else {
            right
        };
        let mut xs: Vec<_> = (0..n)
            .map(|i| {
                if i == n - 1 && (n > 1 || !main) {
                    end
                } else {
                    left + (end - left) * i as f64 / (n - 1).max(1) as f64
                }
            })
            .collect();
        if main {
            xs.push(right);
        }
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
            releases: n,
            color,
            changes,
        }
    }
}

impl Chart {
    pub fn blank(title: &str, height: u32, theme: Theme) -> Self {
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{height}" viewBox="0 0 {WIDTH} {height}" font-family="Segoe UI, Arial, sans-serif" text-anchor="middle" role="img">
<title>{title}</title>
<rect width="100%" height="100%" rx="12" fill="{}"/>
"#,
            theme.paper
        );
        Self {
            svg,
            height,
            points: Vec::new(),
            heading: (27, theme.ink),
        }
    }

    pub fn text(&mut self, (x, y): (f64, u32), label: &str, size: u32, color: &str, weight: u32, anchor: &str) {
        let label = label.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        writeln!(self.svg, r#"<text x="{x:.1}" y="{y}" fill="{color}" font-size="{size}" font-weight="{weight}" text-anchor="{anchor}">{label}</text>"#).unwrap();
    }

    pub fn divider(&mut self, y: u32, theme: Theme) {
        writeln!(self.svg, r#"<path d="M14 {y}H946" stroke="{}"/>"#, theme.grid).unwrap();
    }

    fn line(&mut self, column: &Column, floor: u32, high: f64, values: &[Option<f64>]) {
        let color = column.color;
        let y = |relative: f64| f64::from(floor) - f64::from(SPAN) * (relative / high);
        let first = self.points.len();
        let mut start = true;
        self.svg.push_str("<path d=\"");
        for (&x, value) in column.xs.iter().zip(&values[..column.releases]) {
            let Some(relative) = *value else {
                start = true;
                continue;
            };
            let y = y(relative);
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
            let latest = x == column.xs[column.releases - 1];
            if latest || column.releases <= 12 {
                let radius = if latest { 3 } else { 2 };
                write!(
                    self.svg,
                    r#"<circle cx="{x:.1}" cy="{y:.1}" r="{radius}" fill="{color}"/>"#
                )
                .unwrap();
            }
        }
        if let Some(&Some(relative)) = values.get(column.releases) {
            let (x, y) = (column.right, y(relative));
            let radius = 3.5;
            if values[column.releases - 1].is_some() {
                let &(from, start, _) = self.points.last().expect("the newest release's point");
                let length = (x - from).hypot(y - start);
                let edge = |from: f64, to: f64| to - (to - from) * radius / length;
                write!(
                    self.svg,
                    r#"<path class="main" d="M{from:.1},{start:.1}L{:.1},{:.1}" fill="none" stroke="{color}" stroke-width="1.5" stroke-dasharray="3 3"/>"#,
                    edge(from, x),
                    edge(start, y)
                )
                .unwrap();
            }
            write!(
                self.svg,
                r#"<circle class="main" cx="{x:.1}" cy="{y:.1}" r="{radius}" fill="none" stroke="{color}" stroke-width="1.5"/>"#
            )
            .unwrap();
            // Its middle is empty.
            self.points.push((x + radius, y, color));
        }
        self.svg.push('\n');
    }

    fn latest(&mut self, col: &Column, top: u32, values: &[Option<f64>], best: Option<f64>, theme: Theme) {
        let (left, right) = (col.left, col.right);
        let center = (left + right) / 2.;
        let y = top + 25;
        let Some(us) = values[col.releases - 1] else {
            let y = if values.iter().all(Option::is_none) {
                top + ROW / 2 + 4
            } else {
                y
            };
            self.text((center, y), "–", 18, theme.muted, 400, "middle");
            return;
        };
        let Some(best) = best else {
            self.text((center, y), &duration(us), 16, theme.ink, 700, "middle");
            return;
        };
        self.compared((left, right, y), us, best, theme);
    }

    /// A time at `left`, and how many times the fastest one it is at `right`.
    pub fn compared(&mut self, (left, right, y): (f64, f64, u32), us: f64, best: f64, theme: Theme) {
        self.text((left, y), &duration(us), 16, theme.ink, 700, "start");
        if us == best {
            writeln!(
                self.svg,
                r#"<rect x="{:.1}" y="{}" width="36" height="22" rx="6" fill="{}"/>"#,
                right - 36.,
                y - 16,
                theme.badge
            )
            .unwrap();
            self.text((right - 18., y), "1×", 15, theme.fastest, 700, "middle");
        } else {
            let ratio = us / best;
            let rounded = number(ratio);
            // Reserve 1× for a true minimum, even after rounding a close result.
            let label = if rounded == "1" {
                "<1.01×".into()
            } else {
                format!("{rounded}×")
            };
            let weight = if ratio >= 100. { 700 } else { 600 };
            self.text((right, y), &label, 15, &theme.multiplier(ratio), weight, "end");
        }
    }

    fn plot(&mut self, col: &Column, top: u32, values: &[Option<f64>], high: f64, theme: Theme) {
        if values.iter().all(Option::is_none) {
            return;
        }
        let floor = top + ROW - 11;
        let baseline = f64::from(floor) - f64::from(SPAN) / high;
        writeln!(
            self.svg,
            r#"<path d="M{:.1} {baseline:.1}H{:.1}" stroke="{}"/>"#,
            col.left, col.right, theme.grid
        )
        .unwrap();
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
        self.line(col, floor, high, values);
    }

    // The planned test matrix has no samples, timings, or ranks. Only the
    // profiling PC's published hardware results can replace this preview.
    fn upcoming_gpu(theme: Theme) -> Self {
        let mut chart = Self::blank(
            "GPU mode · Coming soon · Offscreen and on-screen comparisons",
            412,
            theme,
        );
        let (ink, muted) = (theme.ink, theme.muted);
        chart.text((14., 27), GPU.title, 19, ink, 700, "start");
        chart.text(
            (14., 51),
            "We’ll time each scene until the GPU finishes drawing it offscreen.",
            15,
            muted,
            400,
            "start",
        );
        let accent = theme.colors[0];
        writeln!(
            chart.svg,
            r#"<rect x="811" y="12" width="134" height="30" rx="15" fill="{accent}" opacity=".13"/>"#
        )
        .unwrap();
        chart.text((878., 32), "Coming soon", 16, accent, 700, "middle");
        chart.text((14., 84), "Render size", 16, ink, 600, "start");
        // The plan includes RmlUi. Only measured hardware backends belong in
        // the live results, never their software timings.
        for (i, &(_, library)) in COMPLETE.libraries.iter().enumerate() {
            let x = 206. + 185. * i as f64;
            let center = x + 92.5;
            writeln!(chart.svg, r#"<path d="M{x} 96V174" stroke="{}"/>"#, theme.grid).unwrap();
            chart.text((center, 84), library, 17, theme.colors[i], 700, "middle");
            for y in [121, 160] {
                chart.text((center, y), "–", 18, muted, 400, "middle");
            }
        }
        for y in [96, 135, 174] {
            chart.divider(y, theme);
        }
        chart.text((14., 121), "1280 × 720 (1× scale)", 15, ink, 600, "start");
        chart.text((14., 160), "2560 × 1440 (2× scale)", 15, ink, 600, "start");
        chart.text(
            (14., 205),
            "On screen · Time from input to visible change",
            18,
            ink,
            700,
            "start",
        );
        chart.text(
            (946., 205),
            "Each compared with Ruin on the same machine",
            15,
            muted,
            400,
            "end",
        );
        for (y, group, systems) in [
            (235, "Linux · Web pages", "Chrome   ·   Firefox   ·   WebKitGTK"),
            (
                265,
                "Linux · Desktop apps",
                "Flutter (Impeller)   ·   Dioxus (WebKitGTK)",
            ),
            (295, "macOS · Web pages", "Safari"),
        ] {
            chart.text((14., y), group, 15, muted, 400, "start");
            chart.text((220., y), systems, 16, ink, 600, "start");
        }
        chart.divider(311, theme);
        chart.text((14., 339), "Planned profiling PC", 17, ink, 700, "start");
        chart.text(
            (946., 339),
            "Linux x64 · 5.6 L all-aluminum case",
            15,
            muted,
            400,
            "end",
        );
        for (x, part, spec) in [
            (14., "Processor", "Intel Core i5-14400F"),
            (253., "Graphics", "GeForce GTX 1650 · 4 GB"),
            (548., "Memory", "16 GB DDR4"),
            (740., "Storage", "512 GB NVMe SSD"),
        ] {
            chart.text((x, 367), part, 14, muted, 400, "start");
            chart.text((x, 390), spec, 17, ink, 600, "start");
        }
        chart.svg.push_str("</svg>\n");
        chart
    }

    pub fn new(history: &[Release], suite: &Suite, theme: Theme) -> Self {
        let main = history.last().and_then(|r| r.main.as_deref());
        let times: Vec<_> = history.iter().map(suite.times).collect();
        let count = history.len() - usize::from(main.is_some());
        // New completed-frame workloads appear with their first result in a release.
        let mut scenes = suite.scenes.to_vec();
        let gpu = suite.name == GPU.name;
        let completed = suite.name == COMPLETE.name || gpu;
        if completed {
            scenes.retain(|(key, _, _)| times[..count].iter().any(|t| suite.measured(t, key)));
        }
        if gpu && scenes.is_empty() {
            return Self::upcoming_gpu(theme);
        }
        let header = if completed { 110 } else { 93 };
        let bottom = header + ROW * scenes.len() as u32;
        let height = bottom + 56;
        let title = suite.title;
        let mut chart = Self::blank(&format!("{title} by Ruin release on Linux x64"), height, theme);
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
        if gpu {
            heading.push_str(" · Core i5-14400F · GeForce GTX 1650");
        } else if !latest.cpu.is_empty() {
            write!(heading, " · {}", latest.cpu).unwrap();
        }
        let plural = if count == 1 { "" } else { "s" };
        chart.text((14., 27), title, 19, theme.ink, 700, "start");
        chart.text(
            (14., 50),
            &match main {
                Some(commit) => format!("Linux x64 · {count} release{plural} · Ring: main at {commit}"),
                None => format!("Linux x64 · {count} release{plural}"),
            },
            14,
            muted,
            400,
            "start",
        );
        chart.text((946., 27), &heading, 17, theme.ink, 600, "end");
        chart.text(
            (946., 50),
            "1× is fastest in each row · 2× takes twice as long",
            14,
            muted,
            400,
            "end",
        );
        chart.text((14., 80), "Scene", 17, theme.ink, 700, "start");
        let width = (f64::from(WIDTH) - 148.) / suite.libraries.len() as f64;
        let mut columns = Vec::new();
        for (k, &(lib, library)) in suite.libraries.iter().enumerate() {
            let col = Column::new(history, k, width, theme.colors[k]);
            // Keep the multiplier visually paired with the time to its left.
            writeln!(
                chart.svg,
                r#"<path d="M{:.1} {header}V{bottom}" stroke="{}" opacity=".65"/>"#,
                col.left - 12.,
                theme.grid
            )
            .unwrap();
            let center = (col.left + col.right) / 2.;
            chart.text((center, 80), library, 17, col.color, 700, "middle");
            if completed {
                let renderer = match lib {
                    _ if gpu => "wgpu",
                    "imgui-wgpu" | "egui-wgpu" => "wgpu · lavapipe",
                    "rmlui-gl3" => "GL3 · llvmpipe",
                    _ => "CPU",
                };
                chart.text((center, 99), renderer, 13, muted, 400, "middle");
            }
            if count > 1 {
                chart.text((col.left, bottom + 22), &history[0].version, 14, muted, 400, "start");
            }
            if count > 2 && suite.libraries.len() == 3 {
                chart.text(
                    (col.xs[count / 2], bottom + 22),
                    &history[count / 2].version,
                    14,
                    muted,
                    400,
                    "middle",
                );
            }
            let (x, anchor) = if main.is_some() && count == 1 {
                (col.left, "start")
            } else {
                (col.xs[count - 1], "end")
            };
            chart.text((x, bottom + 22), &latest.version, 14, muted, 400, anchor);
            if main.is_some() {
                chart.text((col.right + 9., bottom + 22), "main", 14, theme.ink, 600, "end");
            }
            columns.push(col);
        }
        for (j, &(key, name, detail)) in scenes.iter().enumerate() {
            let top = header + ROW * j as u32;
            let mut series: Vec<Vec<_>> = suite
                .libraries
                .iter()
                .map(|&(lib, _)| times.iter().map(|t| t.get(key)?.get(lib).copied()).collect())
                .collect();
            chart.divider(top, theme);
            chart.text((14., top + 32), name, 16, theme.ink, 600, "start");
            chart.text((14., top + 54), detail, 14, muted, 400, "start");
            let best = fastest(&series, count - 1).filter(|_| key != NOTHING_CHANGED);
            for (col, values) in columns.iter().zip(&series) {
                chart.latest(col, top, values, best, theme);
            }
            let high = trends(&mut series);
            for (col, values) in columns.iter().zip(&series) {
                chart.plot(col, top, values, high, theme);
            }
        }
        chart.divider(bottom, theme);
        chart.text(
            (480., bottom + 46),
            "Lines show change since each library’s first result. Down is faster. Dotted lines mark test or library changes.",
            14,
            muted,
            400,
            "middle",
        );
        chart.svg.push_str("</svg>\n");
        chart
    }
}
