//! What both libraries draw: every shape, line of text, color and place in device pixels, and what each frame changes.
//! They're made here, before any clock, and written to a file each that ThorVG's runner reads, so neither gets anything
//! that the other doesn't. No two frames of a scene are alike, so a picture kept from one frame is never the next one.

use std::f32::consts::TAU;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::Arc;

use ruin::Document;
use ruin::paint::vector::{self, PathBuilder, PathStyle, Seg, Transform};
use ruin::paint::{Brush, Cmd, DisplayList, GlyphPos, Paint};
use ruin::text::FontId;

use super::{TIMED, WARMUP, page};

const FRAMES: usize = WARMUP + TIMED;
/// The window, in logical pixels.
const WIDTH: f32 = 1280.0;
const HEIGHT: f32 = 720.0;
const PAPER: u32 = 0xf4f5f7;
const INK: u32 = 0x1c2030ff;
const COLORS: [u32; 8] = [
    0x2f6fedff, 0xe4572eff, 0x17a398ff, 0xf2b134ff, 0x8a4fffff, 0xd7263dff, 0x3c6e71ff, 0x1b998bff,
];
/// A campfire, one of the pictures of the TV app (examples/tv/shows/ember.svg).
const PICTURE: &str = include_str!("../../assets/picture.svg");

/// Every scene, in the order they run.
pub const KEYS: [&str; 8] = [
    "boxes",
    "one-box",
    "curves",
    "lines",
    "gradients",
    "text",
    "zoom-text",
    "picture",
];

pub struct Scene {
    pub size: [u32; 2],
    /// `0xrrggbb`.
    pub background: u32,
    pub items: Vec<Item>,
    pub frames: Vec<Vec<Step>>,
}

/// One thing drawn: what, through which transform (from its own coordinates to the window's), and in what ink.
pub struct Item {
    pub what: What,
    pub at: Transform,
    pub ink: Ink,
}

pub enum What {
    /// A rectangle with rounded corners, from (0, 0). It's only ever moved.
    Box {
        size: [f32; 2],
        radius: f32,
    },
    Fill(Arc<vector::Path>),
    /// A line this wide, its ends and corners round.
    Stroke(Arc<vector::Path>, f32),
    Text(Text),
}

/// A line of text from (0, 0) on its baseline, its letters already placed for Ruin. ThorVG places its own, before the
/// clock too: in the same places, as neither kerns here.
pub struct Text {
    pub text: String,
    pub font: FontId,
    pub size: f32,
    pub glyphs: Vec<GlyphPos>,
    /// Whether its transform also scales it.
    pub zooms: bool,
}

/// Colors are `0xrrggbbaa`, and gradients are in the item's own coordinates.
pub enum Ink {
    Solid(u32),
    Linear {
        from: [f32; 2],
        to: [f32; 2],
        stops: Vec<(f32, u32)>,
    },
    Radial {
        center: [f32; 2],
        r: f32,
        stops: Vec<(f32, u32)>,
    },
}

#[derive(Clone, Copy)]
pub struct Step {
    pub item: u32,
    pub set: Set,
}

#[derive(Clone, Copy, Debug)]
pub enum Set {
    At(Transform),
    Color(u32),
}

/// The same numbers between 0 and 1 on every machine.
struct Random(u32);

impl Random {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1 << 24) as f32
    }
    fn between(&mut self, from: f32, to: f32) -> f32 {
        from + (to - from) * self.next()
    }
    fn color(&mut self) -> u32 {
        COLORS[(self.next() * COLORS.len() as f32) as usize]
    }
}

fn moved(x: f32, y: f32) -> Transform {
    [1.0, 0.0, 0.0, 1.0, x, y]
}

/// Turned by `angle` about (0, 0), then moved to (`x`, `y`).
fn turned(angle: f32, x: f32, y: f32) -> Transform {
    let (sin, cos) = angle.sin_cos();
    [cos, sin, -sin, cos, x, y]
}

/// Where something that drifts about its place is at `frame`. It comes round again after more frames than there are.
fn drift(frame: usize, phase: f32, reach: f32) -> [f32; 2] {
    let angle = (frame as f32 / 211.0 + phase) * TAU;
    [reach * angle.cos(), reach * (angle * 2.0).sin() * 0.5]
}

/// The scene `key` in a window of `s` device pixels per logical pixel, and the document its text was shaped in.
pub fn scene(key: &str, s: f32) -> (Document, Scene) {
    let size = [WIDTH, HEIGHT].map(|v| (v * s) as u32);
    let mut scene = Scene {
        size,
        background: PAPER,
        items: Vec::new(),
        frames: Vec::new(),
    };
    let mut random = Random(0x2545_f491);
    let (mut doc, _) = page("", size);
    match key {
        "boxes" => boxes(&mut scene, &mut random, s),
        "one-box" => one_box(&mut scene, s),
        "curves" => turning(&mut scene, &mut random, s, 200, |random, s| {
            let size = random.between(22.0, 52.0) * s;
            let petals = random.between(5.0, 9.0) as usize;
            (What::Fill(flower(petals, size)), Ink::Solid(random.color()))
        }),
        "lines" => turning(&mut scene, &mut random, s, 200, |random, s| {
            let (length, width) = (random.between(50.0, 130.0) * s, random.between(2.0, 6.0) * s);
            (What::Stroke(wave(length), width), Ink::Solid(random.color()))
        }),
        "gradients" => gradients(&mut scene, &mut random, s),
        "text" => doc = text(&mut scene, s),
        "zoom-text" => doc = zoom_text(&mut scene, s),
        "picture" => doc = picture(&mut scene, s),
        _ => unreachable!("no scene {key}"),
    }
    assert_eq!(scene.frames.len(), FRAMES, "{key}");
    (doc, scene)
}

/// A frame for each `0..FRAMES`, where every item goes to where `at` says.
fn all_move(scene: &mut Scene, at: impl Fn(usize, usize) -> Transform) {
    let count = scene.items.len();
    for (i, item) in scene.items.iter_mut().enumerate() {
        item.at = at(0, i);
    }
    // The first frame changes too: what's drawn before the frames is another.
    scene.frames = (1..=FRAMES)
        .map(|frame| {
            let step = |i| Step {
                item: i as u32,
                set: Set::At(at(frame, i)),
            };
            (0..count).map(step).collect()
        })
        .collect();
}

/// 400 rounded boxes that drift over each other.
fn boxes(scene: &mut Scene, random: &mut Random, s: f32) {
    let mut places = Vec::new();
    for _ in 0..400 {
        let size = [random.between(40.0, 160.0) * s, random.between(24.0, 80.0) * s];
        places.push([
            random.between(0.0, WIDTH) * s - size[0] / 2.0,
            random.between(0.0, HEIGHT) * s - size[1] / 2.0,
            random.next(),
        ]);
        scene.items.push(Item {
            what: What::Box {
                size,
                radius: random.between(4.0, 12.0) * s,
            },
            at: moved(0.0, 0.0),
            ink: Ink::Solid(random.color()),
        });
    }
    all_move(scene, |frame, i| {
        let [x, y, phase] = places[i];
        let [dx, dy] = drift(frame, phase, 60.0 * s);
        moved(x + dx, y + dy)
    });
}

/// 1,000 boxes that stay where they are. Each frame one takes another color, and the one before its own again.
fn one_box(scene: &mut Scene, s: f32) {
    let (across, step) = (40, 32.0 * s);
    for i in 0..1000 {
        scene.items.push(Item {
            what: What::Box {
                size: [26.0 * s, 22.0 * s],
                radius: 4.0 * s,
            },
            at: moved(
                (i % across) as f32 * step + 3.0 * s,
                (i / across) as f32 * 28.0 * s + 13.0 * s,
            ),
            ink: Ink::Solid(0xffffffff),
        });
    }
    let lit = |frame: usize| (frame * 377 % 1000) as u32;
    scene.frames = (0..FRAMES)
        .map(|frame| {
            let set = |item, rgba| Step {
                item,
                set: Set::Color(rgba),
            };
            let mut steps = vec![set(lit(frame), COLORS[frame % COLORS.len()])];
            if frame > 0 {
                steps.push(set(lit(frame - 1), 0xffffffff));
            }
            steps.sort_by_key(|step| step.item);
            steps
        })
        .collect();
}

/// `count` shapes, each turning about its own middle at a speed of its own.
fn turning(
    scene: &mut Scene,
    random: &mut Random,
    s: f32,
    count: usize,
    mut shape: impl FnMut(&mut Random, f32) -> (What, Ink),
) {
    let mut places = Vec::new();
    for _ in 0..count {
        let (what, ink) = shape(random, s);
        places.push([
            random.between(0.0, WIDTH) * s,
            random.between(0.0, HEIGHT) * s,
            random.next() * TAU,
            random.between(0.01, 0.04) * if random.next() < 0.5 { -1.0 } else { 1.0 },
        ]);
        let at = moved(0.0, 0.0);
        scene.items.push(Item { what, at, ink });
    }
    all_move(scene, |frame, i| {
        let [x, y, angle, speed] = places[i];
        turned(angle + speed * frame as f32, x, y)
    });
}

/// A flower: a closed curve that swings between two distances from its middle.
fn flower(petals: usize, size: f32) -> Arc<vector::Path> {
    let mut path = PathBuilder::new();
    let out = |turn: f32, r: f32| [(turn * TAU).cos() * r, (turn * TAU).sin() * r];
    let (dip, petal) = (size * 0.42, 1.0 / petals as f32);
    path.move_to(out(0.0, dip));
    for k in 0..petals {
        let at = |t: f32, r: f32| out((k as f32 + t) * petal, r);
        path.cubic_to(at(0.02, size * 0.8), at(0.2, size), at(0.5, size));
        path.cubic_to(at(0.8, size), at(0.98, size * 0.8), at(1.0, dip));
    }
    path.close();
    Arc::new(path.finish())
}

/// A wave of two turns, `length` long, its middle at (0, 0).
fn wave(length: f32) -> Arc<vector::Path> {
    let mut path = PathBuilder::new();
    let quarter = length / 4.0;
    path.move_to([-length / 2.0, 0.0]);
    for k in 0..4 {
        let (x, up) = (-length / 2.0 + quarter * k as f32, [1.0, -1.0][k % 2] * quarter * 1.3);
        path.cubic_to([x + quarter * 0.35, up], [x + quarter * 0.65, up], [x + quarter, 0.0]);
    }
    Arc::new(path.finish())
}

/// 60 big flowers that drift and turn, half with a gradient across and half with one from the middle out.
fn gradients(scene: &mut Scene, random: &mut Random, s: f32) {
    let mut places = Vec::new();
    for i in 0..60 {
        let size = random.between(70.0, 130.0) * s;
        let stops = vec![(0.0, random.color()), (0.5, random.color()), (1.0, random.color())];
        let ink = if i % 2 == 0 {
            Ink::Linear {
                from: [-size, -size * 0.5],
                to: [size, size * 0.5],
                stops,
            }
        } else {
            Ink::Radial {
                center: [0.0, 0.0],
                r: size,
                stops,
            }
        };
        places.push([
            random.between(0.0, WIDTH) * s,
            random.between(0.0, HEIGHT) * s,
            random.next(),
            random.between(-0.03, 0.03),
        ]);
        scene.items.push(Item {
            what: What::Fill(flower(6 + i % 4, size)),
            at: moved(0.0, 0.0),
            ink,
        });
    }
    all_move(scene, |frame, i| {
        let [x, y, phase, speed] = places[i];
        let [dx, dy] = drift(frame, phase, 50.0 * s);
        turned(speed * frame as f32 + phase, x + dx, y + dy)
    });
}

/// Lines of text as Ruin shapes them, each from (0, 0) on its baseline, with the document that has their font. What
/// shaping adds is off, and the letters are the ones drawn for 14 pixels, as ThorVG has neither.
fn lines(size: f32, lines: &[String], zooms: bool) -> (Document, Vec<Text>) {
    let mut html = format!(
        "<style>body{{margin:0;font-family:Inter;font-size:{size}px;line-height:1.5;color:#1c2030;white-space:pre;\
         font-kerning:none;font-optical-sizing:none;font-feature-settings:\"calt\" 0,\"liga\" 0,\"ccmp\" 0}}</style><body>"
    );
    for line in lines {
        write!(html, "<div>{line}</div>").unwrap();
    }
    html.push_str("</body>");
    let (doc, list) = page(&html, [20_000, 20_000]);
    let texts: Vec<_> = list
        .cmds
        .iter()
        .filter_map(|cmd| match cmd {
            Cmd::Glyphs { font, size, glyphs, .. } => Some((*font, *size, list.run(*glyphs).to_vec())),
            _ => None,
        })
        .zip(lines)
        .map(|((font, size, mut glyphs), text)| {
            let start = glyphs[0];
            for g in &mut glyphs {
                (g.x, g.y) = (g.x - start.x, g.y - start.y);
            }
            Text {
                text: text.clone(),
                font,
                size,
                glyphs,
                zooms,
            }
        })
        .collect();
    assert_eq!(texts.len(), lines.len(), "a run of letters for each line");
    (doc, texts)
}

const WORDS: &str = "the quick brown fox jumps over a lazy dog while seven bright lanterns swing above the harbor and \
    every boat in the bay waits for morning with its sails folded and its bell quiet under a low moon";

/// A page of text, two columns of 60 lines of about 75 letters, moved up by three logical pixels a frame. Lines are no
/// longer than that because ThorVG fills each as one shape, at a cost for every letter that grows with the line.
fn text(scene: &mut Scene, s: f32) -> Document {
    let words: Vec<_> = WORDS.split(' ').collect();
    let page: Vec<String> = (0..120)
        .map(|i| {
            let word = |k: usize| words[(i * 11 + k * 5) % words.len()];
            (0..14).map(word).collect::<Vec<_>>().join(" ")
        })
        .collect();
    let (doc, texts) = lines(14.0 * s, &page, false);
    scene.items = texts.into_iter().map(|t| item(What::Text(t), INK)).collect();
    all_move(scene, |frame, i| {
        let (column, line) = (i / 60, i % 60);
        moved(
            (24 + column * 620) as f32 * s,
            ((30 + line * 20) as f32 - 3.0 * frame as f32) * s,
        )
    });
    doc
}

/// Ten lines that grow to three times their size, each frame a little.
fn zoom_text(scene: &mut Scene, s: f32) -> Document {
    let words: Vec<_> = WORDS.split(' ').collect();
    let page: Vec<String> = (0..10).map(|i| words[i * 3..i * 3 + 4].join(" ")).collect();
    let (doc, texts) = lines(24.0 * s, &page, true);
    scene.items = texts.into_iter().map(|t| item(What::Text(t), INK)).collect();
    all_move(scene, |frame, i| {
        let k = 1.0 + 2.0 * frame as f32 / FRAMES as f32;
        [k, 0.0, 0.0, k, 24.0 * s, (20.0 + i as f32 * 24.0 * k + 24.0 * k) * s]
    });
    doc
}

fn item(what: What, rgba: u32) -> Item {
    Item {
        what,
        at: moved(0.0, 0.0),
        ink: Ink::Solid(rgba),
    }
}

/// A picture that fills the window, zoomed into its fire. Its shapes are the ones Ruin reads from the SVG file.
fn picture(scene: &mut Scene, s: f32) -> Document {
    let html = format!("<style>body{{margin:0}}svg{{display:block;width:100vw;height:100vh}}</style>{PICTURE}");
    let (doc, list) = page(&html, scene.size);
    scene.items = shapes(&list);
    assert!(scene.items.len() > 50, "the picture's shapes: {}", scene.items.len());
    let base: Vec<_> = scene.items.iter().map(|item| item.at).collect();
    let fire = [WIDTH * 0.5 * s, HEIGHT * 0.78 * s];
    all_move(scene, |frame, i| {
        let k = 1.0 + 1.5 * frame as f32 / FRAMES as f32;
        let zoom = [k, 0.0, 0.0, k, fire[0] * (1.0 - k), fire[1] * (1.0 - k)];
        vector::concat(&zoom, &base[i])
    });
    doc
}

fn hex(c: ruin::style::values::Color, opacity: f32) -> u32 {
    let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    b(c.r) << 24 | b(c.g) << 16 | b(c.b) << 8 | b(c.a * opacity)
}

/// The shapes a display list draws, in order, as items.
fn shapes(list: &DisplayList) -> Vec<Item> {
    let mut opacity = vec![1.0];
    let mut items = Vec::new();
    for cmd in &list.cmds {
        let now = *opacity.last().expect("the page's own");
        match cmd {
            Cmd::PushOpacity { opacity: o } => opacity.push(now * o),
            Cmd::PopOpacity => drop(opacity.pop()),
            // The window clips the picture already.
            Cmd::PushClip(_) | Cmd::PopClip => {}
            Cmd::Path {
                path,
                transform,
                style,
                brush: Brush::Solid(c),
            } => items.push(Item {
                what: match style {
                    PathStyle::Fill(_) => What::Fill(Arc::clone(path)),
                    PathStyle::Stroke(stroke) => What::Stroke(Arc::clone(path), stroke.width),
                },
                at: *transform,
                ink: Ink::Solid(hex(*c, now)),
            }),
            Cmd::Fill {
                shape,
                paint: Paint::Solid(c),
                ..
            } => {
                let mut path = PathBuilder::new();
                path.rect(0.0, 0.0, shape.rect.w, shape.rect.h, shape.radii[0], shape.radii[0]);
                items.push(Item {
                    what: What::Fill(Arc::new(path.finish())),
                    at: moved(shape.rect.x, shape.rect.y),
                    ink: Ink::Solid(hex(*c, now)),
                });
            }
            other => panic!("the picture has something the comparison has no word for: {other:?}"),
        }
    }
    items
}

impl Scene {
    /// Writes it for ThorVG's runner, which has the format (bench/thorvg/drawing.cpp).
    pub fn write(&self, file: &Path) -> std::io::Result<()> {
        let mut out = String::new();
        let [w, h] = self.size;
        writeln!(out, "size {w} {h} {:06x}\nitems {}", self.background, self.items.len()).unwrap();
        for Item { what, at, ink } in &self.items {
            match what {
                What::Box { size: [w, h], radius } => write!(out, "box {w} {h} {radius}"),
                What::Fill(path) => write!(out, "fill {}", segments(path)),
                What::Stroke(path, width) => write!(out, "stroke {width} {}", segments(path)),
                What::Text(t) => write!(out, "text {} {}", t.size, t.text.replace(' ', "_")),
            }
            .unwrap();
            let all = |stops: &[(f32, u32)]| {
                let each: String = stops.iter().map(|(at, rgba)| format!(" {at} {rgba:08x}")).collect();
                format!("{}{each}", stops.len())
            };
            match ink {
                Ink::Solid(rgba) => writeln!(out, " solid {rgba:08x} {}", six(at)),
                Ink::Linear { from, to, stops } => {
                    let ([x1, y1], [x2, y2]) = (from, to);
                    writeln!(out, " linear {x1} {y1} {x2} {y2} {} {}", all(stops), six(at))
                }
                Ink::Radial {
                    center: [x, y],
                    r,
                    stops,
                } => {
                    writeln!(out, " radial {x} {y} {r} {} {}", all(stops), six(at))
                }
            }
            .unwrap();
        }
        writeln!(out, "frames {} {WARMUP}", self.frames.len()).unwrap();
        for steps in &self.frames {
            writeln!(out, "frame {}", steps.len()).unwrap();
            for Step { item, set } in steps {
                match set {
                    Set::At(t) => writeln!(out, "at {item} {}", six(t)),
                    Set::Color(rgba) => writeln!(out, "color {item} {rgba:08x}"),
                }
                .unwrap();
            }
        }
        std::fs::write(file, out)
    }
}

fn six(t: &Transform) -> String {
    t.map(|v| v.to_string()).join(" ")
}

/// A path as `count M x y L x y C x y x y x y Z ...`: ThorVG has no quadratic curves, so those are cubic ones here.
fn segments(path: &vector::Path) -> String {
    let mut out = path.segs().len().to_string();
    let mut last = [0.0; 2];
    for seg in path.segs() {
        match *seg {
            Seg::Move(p) => write!(out, " M {} {}", p[0], p[1]),
            Seg::Line(p) => write!(out, " L {} {}", p[0], p[1]),
            Seg::Cubic(a, b, p) => write!(out, " C {} {} {} {} {} {}", a[0], a[1], b[0], b[1], p[0], p[1]),
            Seg::Quad(c, p) => {
                let toward = |from: [f32; 2], k: usize| from[k] + (c[k] - from[k]) * 2.0 / 3.0;
                let (a, b) = ([toward(last, 0), toward(last, 1)], [toward(p, 0), toward(p, 1)]);
                write!(out, " C {} {} {} {} {} {}", a[0], a[1], b[0], b[1], p[0], p[1])
            }
            Seg::Close => write!(out, " Z"),
        }
        .unwrap();
        if let Seg::Move(p) | Seg::Line(p) | Seg::Cubic(_, _, p) | Seg::Quad(_, p) = *seg {
            last = p;
        }
    }
    out
}
