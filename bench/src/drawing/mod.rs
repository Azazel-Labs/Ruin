//! Drawing alone, for the comparison with ThorVG, which draws shapes and text but lays nothing out: both are handed
//! the same shapes, lines of text, colors and places ([`scenes`]), and each is timed from changing them to its CPU
//! having drawn the pixels. Nothing here has an element, a style or a layout while the clock runs.
//!
//! ```text
//! ruin-bench --drawing --out DIR [--scale 2] [--threads 1]  # times Ruin, and writes the scenes and its pictures
//! ruin-thorvg-drawing --scenes DIR --out OTHER ...           # times ThorVG on the same scenes (bench/thorvg)
//! ruin-bench --drawing-pictures DIR OTHER --out PICTURES     # checks that both drew the same pictures
//! ```

mod pictures;
mod scenes;

use std::fmt::Write as _;
use std::ops::Range;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use ruin::paint::cpu::{self, Renderer};
use ruin::paint::vector::{FillRule, LineCap, LineJoin, PathStyle, Stroke};
use ruin::paint::{Brush, Cmd, DisplayList, Paint, PathGradient, RRect, Spread, Stop};
use ruin::style::values::Color;
use ruin::{Document, Rect};
use scenes::{Ink, Item, Scene, Set, Step, What};

/// The frames drawn before the clock is read, and after. `bench/history/drawing.sh` takes the middle of three such runs.
const WARMUP: usize = 10;
const TIMED: usize = 40;

fn value<'a>(args: &'a [String], key: &str) -> Option<&'a str> {
    let at = args.iter().position(|a| a == key)?;
    Some(args.get(at + 1).expect("the option has a value").as_str())
}

pub fn run(args: &[String]) {
    let out = Path::new(value(args, "--out").unwrap_or("drawing-results"));
    std::fs::create_dir_all(out).expect("the results directory");
    if let Some(at) = args.iter().position(|a| a == "--drawing-pictures") {
        let [ruin, thorvg] = [1, 2].map(|k| Path::new(args.get(at + k).expect("two directories of pictures")));
        return pictures::compare(ruin, thorvg, out);
    }
    let smoke = args.iter().any(|a| a == "--smoke");
    let scale: f32 = value(args, "--scale").unwrap_or("1").parse().expect("a scale");
    assert!([1.0, 2.0].contains(&scale), "the scale is 1 or 2");
    let only = value(args, "--scene");
    let serial = value(args, "--threads").map(|t| {
        assert_eq!(t, "1", "--threads 1, or every thread without it");
    });
    let threads = serial.map_or(ruin::jobs::Pool::default().threads(), |()| 1);
    let mut rows = Vec::new();
    let mut report = String::from("| Scene | Backend | Threads | Complete us | p99 us |\n|---|---|--:|--:|--:|\n");
    for key in scenes::KEYS {
        if only.is_some_and(|o| o != key) {
            continue;
        }
        let (mut doc, scene) = scenes::scene(key, scale);
        scene
            .write(&out.join(format!("{key}.scene")))
            .expect("the scene is written");
        let mut drawing = Drawing::new(&scene);
        if serial.is_some() {
            let _ = drawing.renderer.set_jobs(ruin::jobs::Pool::serial());
        }
        let (_, engine) = doc.current_with_engine().expect("the page the text was shaped in");
        drawing.renderer.render(&drawing.list, engine, None);
        let mut times = Vec::with_capacity(TIMED);
        for (i, steps) in scene.frames.iter().enumerate() {
            let start = (!smoke && i >= WARMUP).then(Instant::now);
            drawing.change(steps);
            std::hint::black_box(drawing.renderer.render(&drawing.list, engine, Some(&drawing.changed)));
            if let Some(start) = start {
                times.push(start.elapsed().as_secs_f64() * 1e6);
            }
        }
        // What it drew by changing one frame into the next is what it draws from nothing.
        let drawn = drawing.renderer.image();
        let mut fresh = Renderer::new();
        assert!(
            drawn == fresh.render(&drawing.list, engine, None),
            "{key}: the last frame differs from a fresh one"
        );
        crate::rendered::save_bmp(&out.join(format!("{key}.bmp")), drawn);
        if smoke {
            println!("{key}: {} items, drawn and checked; no timing", scene.items.len());
            continue;
        }
        times.sort_by(f64::total_cmp);
        let (median, p99) = (times[times.len() / 2], times[times.len() * 99 / 100]);
        writeln!(report, "| {key} | ruin-cpu | {threads} | {median:.1} | {p99:.1} |").unwrap();
        rows.push(format!(
            "{{\"scene\":\"{key}\",\"backend\":\"ruin-cpu\",\"threads\":{threads},\"complete_us\":{median:.3},\"p99_us\":{p99:.3}}}"
        ));
    }
    if !smoke {
        print!("{report}");
        std::fs::write(out.join("results.json"), format!("[\n{}\n]\n", rows.join(",\n"))).unwrap();
    }
}

/// A scene as Ruin draws it: a display list made by hand, with where each item's commands are in it.
struct Drawing {
    list: DisplayList,
    renderer: Renderer,
    /// Each item's first command.
    first: Vec<usize>,
    changed: Vec<Range<usize>>,
}

fn color(rgba: u32) -> Color {
    Color::from_hex(rgba >> 8).with_alpha((rgba & 255) as f32 / 255.0)
}

fn stops(stops: &[(f32, u32)]) -> Arc<[Stop]> {
    let stop = |&(offset, rgba): &(f32, u32)| Stop {
        offset,
        color: color(rgba),
    };
    stops.iter().map(stop).collect()
}

/// Ink for a path, its gradient in the path's own coordinates.
fn brush(ink: &Ink) -> Brush {
    const SAME: [f32; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    match ink {
        Ink::Solid(rgba) => return Brush::Solid(color(*rgba)),
        Ink::Linear { from, to, stops: s } => PathGradient::linear(*from, *to, &SAME, Spread::Pad, stops(s)),
        Ink::Radial { center, r, stops: s } => PathGradient::radial(*center, *r, *center, &SAME, Spread::Pad, stops(s)),
    }
    .map(|g| Brush::Gradient(Arc::new(g)))
    .expect("a gradient with a length")
}

impl Drawing {
    fn new(scene: &Scene) -> Drawing {
        let mut list = DisplayList {
            size: (scene.size[0] as f32, scene.size[1] as f32),
            canvas: color(scene.background << 8 | 255),
            ..DisplayList::default()
        };
        let mut first = Vec::new();
        for Item { what, at, ink } in &scene.items {
            first.push(list.cmds.len());
            let path = |path: &Arc<_>, style| Cmd::Path {
                path: Arc::clone(path),
                transform: *at,
                style,
                brush: brush(ink),
            };
            match what {
                What::Box { size: [w, h], radius } => {
                    let Ink::Solid(rgba) = ink else {
                        unreachable!("boxes are of one color")
                    };
                    let rect = Rect {
                        x: at[4],
                        y: at[5],
                        w: *w,
                        h: *h,
                    };
                    list.cmds.push(Cmd::Fill {
                        shape: RRect::new(rect, [*radius; 4]),
                        paint: Paint::Solid(color(*rgba)),
                        joins: [false; 4],
                    });
                }
                What::Fill(p) => list.cmds.push(path(p, PathStyle::Fill(FillRule::NonZero))),
                What::Stroke(p, width) => {
                    let stroke = Stroke {
                        width: *width,
                        cap: LineCap::Round,
                        join: LineJoin::Round,
                        ..Stroke::default()
                    };
                    list.cmds.push(path(p, PathStyle::Stroke(stroke)));
                }
                What::Text(text) => {
                    let Ink::Solid(rgba) = ink else {
                        unreachable!("text is of one color")
                    };
                    let start = list.glyphs.len() as u32;
                    list.glyphs.extend_from_slice(&text.glyphs);
                    let glyphs = ruin::paint::GlyphRun {
                        start,
                        end: list.glyphs.len() as u32,
                    };
                    let run = |origin| Cmd::Glyphs {
                        font: text.font,
                        size: text.size,
                        color: color(*rgba),
                        skew: 0.0,
                        blur: 0.0,
                        stroke: 0.0,
                        mask: false,
                        origin,
                        glyphs,
                    };
                    if text.zooms {
                        list.cmds
                            .extend([Cmd::PushTransform(*at), run([0.0; 2]), Cmd::PopTransform]);
                    } else {
                        list.cmds.push(run([at[4], at[5]]));
                    }
                }
            }
        }
        Drawing {
            list,
            renderer: Renderer::new(),
            first,
            changed: Vec::new(),
        }
    }

    /// Makes a frame's changes in the list, and notes the commands they changed for the renderer.
    fn change(&mut self, steps: &[Step]) {
        self.changed.clear();
        for step in steps {
            let at = self.first[step.item as usize];
            match (&mut self.list.cmds[at], step.set) {
                (Cmd::Fill { shape, .. }, Set::At(t)) => (shape.rect.x, shape.rect.y) = (t[4], t[5]),
                (Cmd::Fill { paint, .. }, Set::Color(rgba)) => *paint = Paint::Solid(color(rgba)),
                (Cmd::Path { transform, .. } | Cmd::PushTransform(transform), Set::At(t)) => *transform = t,
                (Cmd::Glyphs { origin, .. }, Set::At(t)) => *origin = [t[4], t[5]],
                (cmd, set) => unreachable!("{set:?} on {cmd:?}"),
            }
            match self.changed.last_mut() {
                Some(last) if last.end == at => last.end = at + 1,
                _ => self.changed.push(at..at + 1),
            }
        }
    }
}

/// The display list of a page `size` big, with the document whose fonts its text names.
fn page(html: &str, size: [u32; 2]) -> (Document, DisplayList) {
    let mut doc = Document::from_html("drawing-bench.html", html);
    doc.update(ruin::Viewport {
        width: size[0] as f32,
        height: size[1] as f32,
        auto_height: false,
    });
    assert_eq!(crate::compat::problems(&doc), None, "the page is read whole");
    let list = doc.current().expect("the page's frame").display_list.clone();
    (doc, list)
}

/// A picture from a file [`crate::rendered::save_bmp`] or ThorVG's runner wrote: 24 bits a pixel, rows from the bottom.
fn read_bmp(path: &Path) -> cpu::Image {
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let word = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().expect("four bytes"));
    let (width, height) = (word(18), word(22));
    let row = (width as usize * 3).next_multiple_of(4);
    let mut pixels = Vec::with_capacity((width * height * 4) as usize);
    for y in (0..height as usize).rev() {
        let line = &bytes[word(10) as usize + y * row..][..width as usize * 3];
        for p in line.as_chunks::<3>().0 {
            pixels.extend_from_slice(&[p[2], p[1], p[0], 255]);
        }
    }
    cpu::Image { width, height, pixels }
}
