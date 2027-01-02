//! The README charts from the same records as the performance history page.

mod chart;
mod drawing;
mod history;
#[cfg(test)]
mod tests;

use chart::{Chart, WIDTH};
use ruin::{Document, Image, Viewport};
use std::env;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    if let (Some(data), None) = (args.next(), args.next()) {
        match write(Path::new(&data)) {
            Ok(()) => return ExitCode::SUCCESS,
            Err(e) => eprintln!("ruin-charts: {e}"),
        }
    } else {
        eprintln!("usage: ruin-charts PATH-TO-BENCH-DATA");
    }
    ExitCode::FAILURE
}

fn write(data: &Path) -> Result<(), String> {
    let mut history = history::releases(data)?;
    // A hardware run can contain just the CPU baseline or Ruin's picture tests.
    history.gpu.retain(|release| chart::GPU.has_results(release));
    let mut files = Vec::new();
    for (suite, records) in [
        (chart::PREPARE, &history.hosted),
        (chart::COMPLETE, &history.hosted),
        (chart::GPU, &history.gpu),
    ] {
        for (suffix, theme) in [("", chart::LIGHT), ("-dark", chart::DARK)] {
            let name = format!("{}{suffix}.svg", suite.name);
            let chart = Chart::new(records, &suite, theme);
            verify(&name, &chart).map_err(|e| format!("{name}: {e}"))?;
            println!("Ruin drew {name} ({} points)", chart.points.len());
            files.push((data.join(name), chart.svg));
        }
    }
    for (suffix, theme) in [("", chart::LIGHT), ("-dark", chart::DARK)] {
        let name = format!("drawing{suffix}.svg");
        let chart = drawing::chart(&history.hosted, theme);
        verify(&name, &chart).map_err(|e| format!("{name}: {e}"))?;
        println!("Ruin drew {name}");
        files.push((data.join(name), chart.svg));
    }
    // Keep the previous set intact if any chart failed to render.
    for (path, svg) in files {
        fs::write(&path, svg).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

fn open(name: &str, chart: &Chart) -> Result<(Document, ruin::Frame), String> {
    let html = format!(
        "<style>body{{margin:0}}svg{{display:block}}</style><body>{}</body>",
        chart.svg
    );
    let mut doc = Document::from_html(name, &html);
    let frame = doc.frame(Viewport {
        width: WIDTH as f32,
        height: chart.height as f32,
        auto_height: false,
    });
    let mut issues = doc.diagnostics();
    issues.extend(frame.diagnostics.iter().cloned());
    if !issues.is_empty() {
        return Err(doc.render_diagnostics(&issues));
    }
    Ok((doc, frame))
}

fn verify(name: &str, chart: &Chart) -> Result<(), String> {
    let (mut doc, frame) = open(name, chart)?;
    // At 2× even a 1.5px stroke has a solid center. Allow for subpixel rounding
    // in the SVG positions and antialiasing at a sharp turn.
    let image = doc.render(&frame, 2.);
    if (image.width, image.height) != (WIDTH * 2, chart.height * 2) {
        return Err("unexpected image size".into());
    }
    let (baseline, ink) = chart.heading;
    if !painted(&image, 24..WIDTH * 2 - 24, baseline * 2 - 32..baseline * 2, ink) {
        return Err("Ruin did not draw the heading".into());
    }
    for &(x, y, color) in &chart.points {
        let around = |v: f64| {
            let p = (v * 2.).round() as u32;
            p - 2..p + 2
        };
        if !painted(&image, around(x), around(y), color) {
            return Err(format!("missing {color} at ({x:.1}, {y:.1})"));
        }
    }
    Ok(())
}

fn painted(image: &Image, xs: std::ops::Range<u32>, mut ys: std::ops::Range<u32>, hex: &str) -> bool {
    let channel = |i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap();
    let rgb = [channel(1), channel(3), channel(5)];
    ys.any(|y| {
        xs.clone().any(|x| {
            let pixel = image.pixel(x, y);
            pixel[3] == 255 && rgb.iter().zip(pixel).all(|(a, b)| a.abs_diff(b) < 25)
        })
    })
}
