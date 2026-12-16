//! The Lottie conformance suite: small files in `lottie/cases`, each about one feature, drawn at a few frames by
//! ThorVG 1.1.4 (the PNGs in `lottie/reference`, made by `lottie/thorvg`) and by Sprig's CPU renderer, and
//! compared pixel by pixel with a tolerance per file. `lottie/passing.txt` lists the cases Sprig draws like
//! ThorVG; `cargo test` fails when one of them stops.
//!
//! A pixel differs when it's more than [`CLOSE`] from the reference's in some channel (premultiplied), and also
//! outside the range of the reference's pixels at and next to it (or the reference's outside the range of ours),
//! so edges antialiased a little differently, or a hair apart, don't count; a case passes when no more of its
//! pixels differ than its tolerance (a percentage) allows.
//!
//! A case whose tolerance is `known` shows a known difference: Sprig draws it differently on purpose (as web
//! players do, say), so it's drawn and reported but neither passes nor fails.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use sprig::paint::cpu::{self, Image};
use sprig::paint::lottie::Animation;
use sprig::paint::{Cmd, DisplayList};
use sprig::style::values::Color;

/// How much larger than its composition each frame is drawn (`lottie/thorvg/main.cpp`'s `SCALE`).
pub const SCALE: f32 = 2.0;

/// How far apart two premultiplied channels (of 255) may be and still be the same color.
pub const CLOSE: i32 = 24;

/// A case: a file, the frames drawn (counted from its in point), and how much may differ.
#[derive(Clone, Debug)]
pub struct Case {
    /// The file's name in `cases/`, without `.json`.
    pub name: String,
    /// The frames compared, from the animation's in point.
    pub frames: Vec<f32>,
    /// The percentage of pixels that may differ; 0 for a known difference.
    pub tolerance: f32,
    /// Whether Sprig draws it differently on purpose: reported, never passing or failing.
    pub known: bool,
    /// What it covers.
    pub note: String,
}

/// How a case came out.
#[derive(Clone, Debug)]
pub struct Outcome {
    /// The percentage of pixels that differ, or why it couldn't be drawn.
    pub differs: Result<f32, String>,
    /// What Sprig reported it doesn't draw.
    pub warnings: Vec<String>,
    /// Sprig's drawing, the frames side by side, when there is one.
    pub image: Option<Image>,
}

impl Outcome {
    /// Whether it's within the case's tolerance (a known difference never is).
    pub fn passes(&self, case: &Case) -> bool {
        !case.known && self.differs.as_ref().is_ok_and(|d| *d <= case.tolerance)
    }
}

/// The suite's directory.
pub fn home() -> PathBuf {
    crate::home().join("lottie")
}

/// Reads `cases.txt`: `<name> <frame>,<frame>... <tolerance or known>  # note` per line.
pub fn cases(home: &Path) -> Result<Vec<Case>, String> {
    let file = home.join("cases.txt");
    let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let (body, note) = line.split_once('#').unwrap_or((line, ""));
        let words: Vec<&str> = body.split_whitespace().collect();
        if words.is_empty() {
            continue;
        }
        let bad = || format!("cases.txt line {}: expected `<name> <frames> <tolerance>`", n + 1);
        let [name, frames, tolerance] = words[..] else {
            return Err(bad());
        };
        let frames = frames
            .split(',')
            .map(|f| f.parse::<f32>().map_err(|_| bad()))
            .collect::<Result<_, _>>()?;
        let known = tolerance == "known";
        out.push(Case {
            name: name.to_string(),
            frames,
            tolerance: if known {
                0.0
            } else {
                tolerance.parse().map_err(|_| bad())?
            },
            known,
            note: note.trim().to_string(),
        });
    }
    Ok(out)
}

/// The cases `passing.txt` lists.
pub fn passing_list(home: &Path) -> Vec<String> {
    std::fs::read_to_string(home.join("passing.txt"))
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_string)
        .collect()
}

/// Draws a case with Sprig: each frame at [`SCALE`], side by side, on nothing.
pub fn draw(home: &Path, case: &Case) -> Result<(Image, Vec<String>), String> {
    let file = home.join("cases").join(format!("{}.json", case.name));
    let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    let mut anim = Animation::parse(&text)?;
    // Text in fonts the file has no glyphs for is set in the engine's (Inter, as the references load it).
    let mut engine = sprig::text::TextEngine::new();
    anim.set_fonts(&mut engine);
    let (fw, fh) = (
        (anim.width * SCALE).round() as u32,
        (anim.height * SCALE).round() as u32,
    );
    let n = case.frames.len() as u32;
    let mut strip = Image {
        width: fw * n,
        height: fh,
        pixels: vec![0; (fw * n * fh * 4) as usize],
    };
    for (k, f) in case.frames.iter().enumerate() {
        let mut cmds: Vec<Cmd> = Vec::new();
        anim.draw(anim.in_point + f, &[SCALE, 0.0, 0.0, SCALE, 0.0, 0.0], &mut cmds);
        let list = DisplayList {
            size: (fw as f32, fh as f32),
            canvas: Color::TRANSPARENT,
            cmds,
            ..DisplayList::default()
        };
        let frame = cpu::render(&list, &mut engine);
        for y in 0..fh as usize {
            let row = &frame.pixels[y * fw as usize * 4..(y + 1) * fw as usize * 4];
            let at = (y * (fw * n) as usize + k * fw as usize) * 4;
            strip.pixels[at..at + row.len()].copy_from_slice(row);
        }
    }
    Ok((strip, anim.warnings.clone()))
}

/// The percentage of `ours`' pixels that differ from `reference` (see the module docs), and a picture of where:
/// the reference faded, with what differs in red.
pub fn compare(ours: &Image, reference: &Image) -> Result<(f32, Image), String> {
    if (ours.width, ours.height) != (reference.width, reference.height) {
        return Err(format!(
            "Sprig drew {}x{}, the reference is {}x{}",
            ours.width, ours.height, reference.width, reference.height
        ));
    }
    let (w, h) = (ours.width as i32, ours.height as i32);
    let premul = |img: &Image, x: i32, y: i32| -> [i32; 4] {
        let p = img.pixel(x as u32, y as u32).map(i32::from);
        [p[0] * p[3] / 255, p[1] * p[3] / 255, p[2] * p[3] / 255, p[3]]
    };
    let close = |a: [i32; 4], b: [i32; 4]| (0..4).all(|c| (a[c] - b[c]).abs() <= CLOSE);
    let mut diff = Image {
        width: ours.width,
        height: ours.height,
        pixels: Vec::with_capacity(ours.pixels.len()),
    };
    let mut bad = 0usize;
    for y in 0..h {
        for x in 0..w {
            let o = premul(ours, x, y);
            // Whether each channel of `p` is within the range `img` has around the pixel (give or take CLOSE): an
            // edge's ramp, however wide either renderer antialiases it, or wherever in the pixel it falls.
            let near = |img: &Image, p: [i32; 4]| {
                let (mut lo, mut hi) = ([i32::MAX; 4], [i32::MIN; 4]);
                for ny in (y - 1).max(0)..=(y + 1).min(h - 1) {
                    for nx in (x - 1).max(0)..=(x + 1).min(w - 1) {
                        let q = premul(img, nx, ny);
                        for c in 0..4 {
                            lo[c] = lo[c].min(q[c]);
                            hi[c] = hi[c].max(q[c]);
                        }
                    }
                }
                (0..4).all(|c| p[c] >= lo[c] - CLOSE && p[c] <= hi[c] + CLOSE)
            };
            let r = premul(reference, x, y);
            let differs = !close(o, r) && !(near(reference, o) && near(ours, r));
            if differs {
                bad += 1;
                diff.pixels.extend_from_slice(&[230, 30, 30, 255]);
            } else {
                let g = (255 - r[3] / 4) as u8;
                diff.pixels.extend_from_slice(&[g, g, g, 255]);
            }
        }
    }
    Ok((100.0 * bad as f32 / (w * h).max(1) as f32, diff))
}

/// Runs every case: Sprig's drawing compared with the reference.
pub fn run(home: &Path, cases: &[Case]) -> Vec<Outcome> {
    cases
        .iter()
        .map(|c| {
            let drawn = std::panic::catch_unwind(|| draw(home, c)).unwrap_or_else(|_| Err("Sprig panicked".into()));
            let (image, warnings) = match drawn {
                Ok(d) => d,
                Err(e) => {
                    return Outcome {
                        differs: Err(e),
                        warnings: Vec::new(),
                        image: None,
                    };
                }
            };
            let differs = read_png(&home.join("reference").join(format!("{}.png", c.name)))
                .and_then(|r| compare(&image, &r))
                .map(|(d, _)| d);
            Outcome {
                differs,
                warnings,
                image: Some(image),
            }
        })
        .collect()
}

/// Reads a PNG as straight-alpha RGBA8.
pub fn read_png(path: &Path) -> Result<Image, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut dec = png::Decoder::new(std::io::BufReader::new(file));
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = dec.read_info().map_err(|e| format!("{}: {e}", path.display()))?;
    let mut buf = vec![0; reader.output_buffer_size().ok_or("the PNG is too large")?];
    let info = reader
        .next_frame(&mut buf)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    buf.truncate(info.buffer_size());
    let pixels = match info.color_type {
        png::ColorType::Rgba => buf,
        png::ColorType::Rgb => buf.chunks(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect(),
        png::ColorType::GrayscaleAlpha => buf.chunks(2).flat_map(|p| [p[0], p[0], p[0], p[1]]).collect(),
        png::ColorType::Grayscale => buf.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return Err(format!("{}: an indexed PNG wasn't expanded", path.display())),
    };
    Ok(Image {
        width: info.width,
        height: info.height,
        pixels,
    })
}

/// Writes straight-alpha RGBA8 as a PNG.
pub fn write_png(path: &Path, img: &Image) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), img.width, img.height);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.set_compression(png::Compression::High);
    let mut w = enc.write_header().map_err(|e| e.to_string())?;
    w.write_image_data(&img.pixels).map_err(|e| e.to_string())
}

/// Reads a Netpbm PAM image of RGB_ALPHA tuples, as `sprig-thorvg-lottie` writes them.
pub fn read_pam(path: &Path) -> Result<Image, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let end = bytes
        .windows(7)
        .position(|w| w == b"ENDHDR\n")
        .ok_or_else(|| format!("{}: no PAM header", path.display()))?;
    let header = String::from_utf8_lossy(&bytes[..end]);
    let field = |k: &str| -> Option<u32> {
        header
            .lines()
            .find_map(|l| l.strip_prefix(k))
            .and_then(|v| v.trim().parse().ok())
    };
    let (Some(width), Some(height), Some(4)) = (field("WIDTH"), field("HEIGHT"), field("DEPTH")) else {
        return Err(format!("{}: not an RGBA PAM", path.display()));
    };
    let pixels = bytes[end + 7..].to_vec();
    if pixels.len() != (width * height * 4) as usize {
        return Err(format!("{}: the PAM is cut short", path.display()));
    }
    Ok(Image { width, height, pixels })
}

/// `sprig-conform --lottie [--filter <text>] [--report <dir>] [--summary <file>] [--bless]
/// [--references <dir>] [--bless-references <dir>]`: see docs/guide.md's Conformance section.
pub fn main(mut args: impl Iterator<Item = String>) -> ExitCode {
    let (mut filter, mut report, mut summary, mut fresh, mut import) = (None, None, None, None, None);
    let mut bless = false;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--filter" => filter = args.next(),
            "--report" => report = args.next().map(PathBuf::from),
            "--summary" => summary = args.next().map(PathBuf::from),
            "--references" => fresh = args.next().map(PathBuf::from),
            "--bless-references" => import = args.next().map(PathBuf::from),
            "--bless" => bless = true,
            other => {
                eprintln!("unknown argument {other:?} (try --help)");
                return ExitCode::FAILURE;
            }
        }
    }
    let home = home();
    let mut cases = match cases(&home) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };
    if let Some(f) = &filter {
        cases.retain(|c| c.name.contains(f.as_str()));
    }
    let mut failed = false;
    // ThorVG's drawings, fresh: made into the references, or checked against them.
    if let Some(dir) = import.as_ref().or(fresh.as_ref()) {
        for c in &cases {
            let pam = match read_pam(&dir.join(format!("{}.pam", c.name))) {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("error: {e}");
                    failed = true;
                    continue;
                }
            };
            let png = home.join("reference").join(format!("{}.png", c.name));
            if import.is_some() {
                if let Err(e) = write_png(&png, &pam) {
                    eprintln!("error: {e}");
                    failed = true;
                }
                continue;
            }
            match read_png(&png).and_then(|r| compare(&pam, &r)) {
                Ok((d, _)) if d <= 0.05 => {}
                Ok((d, _)) => {
                    eprintln!(
                        "{}: ThorVG's drawing now differs from the reference in {d:.2}% of pixels",
                        c.name
                    );
                    failed = true;
                }
                Err(e) => {
                    eprintln!("{}: {e}", c.name);
                    failed = true;
                }
            }
        }
        if !failed && import.is_none() {
            println!("ThorVG's drawings match the {} references", cases.len());
        }
    }
    let outcomes = run(&home, &cases);
    let listed = passing_list(&home);
    let mut table = String::from(
        "| Case | Differs | Tolerance | | What it covers | Sprig's warnings |\n|---|--:|--:|---|---|---|\n",
    );
    let (mut pass, mut known, mut lost) = (0, 0, Vec::new());
    for (c, o) in cases.iter().zip(&outcomes) {
        let ok = o.passes(c);
        pass += usize::from(ok);
        known += usize::from(c.known);
        if !ok && listed.contains(&c.name) {
            lost.push(c.name.clone());
        }
        let differs = match &o.differs {
            Ok(d) => format!("{d:.2}%"),
            Err(e) => e.clone(),
        };
        let (tolerance, verdict) = match (c.known, ok) {
            (true, _) => ("known".to_string(), "known difference"),
            (false, true) => (format!("{}%", c.tolerance), "pass"),
            (false, false) => (format!("{}%", c.tolerance), "**fail**"),
        };
        let _ = writeln!(
            table,
            "| {} | {differs} | {tolerance} | {verdict} | {} | {} |",
            c.name,
            c.note,
            o.warnings.join("; ")
        );
    }
    let head = format!(
        "Lottie conformance: {pass} of {} cases draw like ThorVG 1.1.4, and {known} show known differences\n",
        cases.len() - known
    );
    println!("{head}\n{table}");
    if let Some(s) = &summary {
        use std::io::Write as _;
        let file = std::fs::OpenOptions::new().create(true).append(true).open(s);
        if let Err(e) = file.and_then(|mut f| writeln!(f, "### {head}\n{table}")) {
            eprintln!("error: {}: {e}", s.display());
        }
    }
    if let Some(dir) = &report {
        let _ = std::fs::create_dir_all(dir);
        for (c, o) in cases.iter().zip(&outcomes) {
            let Some(ours) = &o.image else { continue };
            let Ok(reference) = read_png(&home.join("reference").join(format!("{}.png", c.name))) else {
                continue;
            };
            let Ok((_, diff)) = compare(ours, &reference) else {
                continue;
            };
            // The reference, Sprig's drawing and where they differ, one above the other.
            let mut sheet = Image {
                width: ours.width,
                height: ours.height * 3,
                pixels: reference.pixels.clone(),
            };
            sheet.pixels.extend_from_slice(&ours.pixels);
            sheet.pixels.extend_from_slice(&diff.pixels);
            if let Err(e) = write_png(&dir.join(format!("{}.png", c.name)), &sheet) {
                eprintln!("error: {e}");
            }
        }
        println!(
            "Wrote the reference, Sprig's drawing and the differences of each case to {}",
            dir.display()
        );
    }
    if bless && filter.is_none() {
        let mut text = String::from(
            "# Lottie cases Sprig draws like ThorVG; `cargo test -p sprig-conform` fails when one stops passing.\n\
             # Written by `cargo run -p sprig-conform --release -- --lottie --bless`.\n",
        );
        for (c, o) in cases.iter().zip(&outcomes) {
            if o.passes(c) {
                text.push_str(&c.name);
                text.push('\n');
            }
        }
        if let Err(e) = std::fs::write(home.join("passing.txt"), text) {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
        println!("Wrote {pass} passing cases to lottie/passing.txt");
    }
    if !lost.is_empty() {
        eprintln!("cases in lottie/passing.txt that don't pass now: {}", lost.join(", "));
        failed = true;
    }
    if failed { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}
