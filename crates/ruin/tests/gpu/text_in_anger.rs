//! Text as real apps use it: eight fonts of as many scripts, at many sizes, in a page that goes on for long, adding letters,
//! zooming and turning. What's drawn is compared with the letters' own curves ([`exact`]), so text that's blurred, in
//! the wrong place or missing fails also where the CPU and the GPU agree on it.
//!
//! The fonts and the words are those of the film about Ruin (`examples/film/words`). Without a GPU the tests say so, and
//! check the CPU's drawing alone.

use std::path::{Path, PathBuf};

use ruin::document::{Document, Image, Viewport};
use ruin::text::FallbackFont;

use crate::common::*;

mod exact;
use exact::Exact;

const SCRIPTS: [&str; 8] = ["ar", "hi", "ja", "ko", "ru", "vi", "zh-Hans", "zh-Hant"];

/// How far a letter's edge may be drawn from where it is, in pixels: on average over a page, and the worst letter's.
#[derive(Clone, Copy)]
struct Within {
    mean: f32,
    worst: f32,
}

fn words_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/film/words")
}

/// What the film says in a script, one string each: words, sentences and whole paragraphs.
fn said(script: &str) -> Vec<String> {
    let file = words_dir().join(format!("{script}.txt"));
    let text = std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
    let said: Vec<String> = text
        .lines()
        .filter_map(|line| line.split_once(" => "))
        .map(|(_, said)| said.trim().to_owned())
        .filter(|said| !said.contains(['<', '&', '{']))
        .collect();
    assert!(said.len() > 100, "{script} says {} things", said.len());
    said
}

/// A page of `html` where `font-family: <script>` is that script's font.
fn open(name: &str, html: &str) -> Document {
    let mut doc = Document::from_html(name, html);
    for script in SCRIPTS {
        let data = std::fs::read(words_dir().join(format!("{script}.ttf"))).unwrap();
        let info = FallbackFont::new(data.clone()).info;
        assert!(doc.add_font(script, data, info), "{script}'s font");
    }
    doc
}

/// Fails when a letter of `drawn` is further than `within` from its own shape.
fn check_exact(name: &str, exact: &Exact, drawn: &Image, within: Within) {
    let off = exact.off(drawn);
    eprintln!(
        "{name}: {} letters, off by {:.3} px on average, at worst {:.3} ({})",
        off.letters, off.mean, off.worst, off.worst_letter
    );
    let failed = off.mean > within.mean || off.worst > within.worst;
    if failed || std::env::var_os("RUIN_PARITY_IMAGES").is_some() {
        let file = |what: &str| out_dir().join(format!("{}-{what}.png", name.replace(' ', "-")));
        save(&file("exact"), &exact.image());
        save(&file("drawn"), drawn);
    }
    assert!(off.letters > 0, "{name}: no letters");
    assert!(
        !failed,
        "{name}: letters are {:.3} px from their own curves, at worst {:.3} ({}): images in {}",
        off.mean,
        off.worst,
        off.worst_letter,
        out_dir().display()
    );
}

/// Checks a whole page of `doc`, drawn by the CPU and by the GPU, against its letters' own curves.
fn check_page(name: &str, doc: &mut Document, gpu: &Option<Gpu>, viewport: Viewport, scale: f32, within: Within) {
    let frame = doc.frame(viewport);
    let list = frame.display_list.scaled(scale);
    let cpu = doc.render(&frame, scale);
    let exact = Exact::new(&list, doc.engine_mut(), cpu.width, cpu.height);
    check_exact(&format!("{name} on the CPU"), &exact, &cpu, within);
    if let Some(gpu) = gpu {
        // Another page's fonts can have the same numbers, so each gets a renderer that has seen none.
        let mut renderer = gpu.renderer.sibling();
        let drawn = renderer.render_image(&gpu.device, &gpu.queue, &list, doc.engine_mut());
        check_exact(&format!("{name} on the GPU"), &exact, &drawn, within);
    }
}

const STILL: Within = Within {
    mean: 0.025,
    worst: 0.08,
};
/// More letters at once than the image atlas holds at 64 texels an em: the GPU draws them from half as fine a field.
const CROWDED: Within = Within {
    mean: 0.035,
    worst: 0.12,
};
const TURNED: Within = Within {
    mean: 0.04,
    worst: 0.13,
};

/// The measure itself: text that's right is, and a letter that's missing, blurred or half a pixel off isn't.
#[test]
fn letters_that_are_wrong_are_noticed() {
    let mut doc = open(
        "wrong",
        "<style>body { margin: 0; padding: 8px; background: white; color: black; font: 16px ru }</style>
         <body>\u{43d}\u{430}\u{43f}\u{440}\u{438}\u{43c}\u{435}\u{440}</body>",
    );
    let viewport = Viewport {
        width: 120.0,
        height: 40.0,
        auto_height: false,
    };
    let frame = doc.frame(viewport);
    let right = doc.render(&frame, 1.0);
    let exact = Exact::new(&frame.display_list, doc.engine_mut(), right.width, right.height);
    assert!(exact.off(&right).worst < STILL.worst);
    // Each pixel from those around it.
    let changed = |from: &dyn Fn(usize, usize) -> f32| {
        let mut image = right.clone();
        for y in 0..40 {
            for x in 1..119 {
                image.pixels[(y * 120 + x) * 4..][..3].fill(from(x, y) as u8);
            }
        }
        exact.off(&image)
    };
    let was = |x: usize, y: usize| f32::from(right.pixels[(y * 120 + x) * 4]);
    let missing = changed(&|x, y| if x < 17 { 255.0 } else { was(x, y) });
    assert!(missing.worst > 0.3, "a letter that's missing: {}", missing.worst);
    let blurred = changed(&|x, y| (was(x - 1, y) + 2.0 * was(x, y) + was(x + 1, y)) / 4.0);
    assert!(blurred.mean > 0.1, "blurred: {}", blurred.mean);
    let moved = changed(&|x, y| (was(x - 1, y) + was(x, y)) / 2.0);
    assert!(moved.mean > 0.1, "half a pixel off: {}", moved.mean);
}

/// Pages that don't move: letters from 9 to 120 pixels, light and heavy, either side of the 48 from which they're drawn
/// from fields.
#[test]
fn every_script_is_its_letters_own_shapes_at_every_size() {
    let gpu = gpu();
    for (i, script) in SCRIPTS.into_iter().enumerate() {
        let said = said(script);
        let mut lines = String::new();
        for (j, size) in [9.0, 11.5, 14.0, 17.0, 24.0, 33.0, 47.0, 48.0, 72.0, 120.0]
            .iter()
            .enumerate()
        {
            let weight = [400, 900][j % 2];
            let text = said[(i * 7 + j * 5)..].iter().take(1 + (120.0 / size) as usize);
            let text: Vec<&str> = text.map(String::as_str).collect();
            lines += &format!(
                "<p style='font-size: {size}px; font-weight: {weight}'>{}</p>",
                text.join(" ")
            );
        }
        let html = format!(
            "<style>body {{ margin: 0; padding: 7.3px; background: white; color: black; font-family: {script} }}
             p {{ margin: 0 0 4.4px; line-height: 1.5; white-space: nowrap }}</style><body>{lines}</body>"
        );
        let mut doc = open(script, &html);
        let viewport = Viewport {
            width: 640.0,
            height: 100.0,
            auto_height: true,
        };
        check_page(&format!("{script} still"), &mut doc, &gpu, viewport, 1.0, STILL);
    }
}

/// Letters that are zoomed, turned, leaned and squeezed.
#[test]
fn zoomed_and_turned_text_is_its_letters_own_shapes() {
    let gpu = gpu();
    for (i, script) in SCRIPTS.into_iter().enumerate() {
        let said = said(script);
        let mut lines = String::new();
        for (j, (size, how)) in [
            (14, "scale(1.7)"),
            (22, "rotate(4deg)"),
            (13, "rotate(-9deg) scale(2.3)"),
            (30, "skewX(12deg)"),
            (16, "scale(3.1, 1.9)"),
            (40, "rotate(90deg) scale(0.8)"),
            (11, "scale(6)"),
        ]
        .into_iter()
        .enumerate()
        {
            let text = &said[i * 3 + j * 11];
            let (left, top) = if j == 5 { (600, 10) } else { (20, 15 + j * 62) };
            lines +=
                &format!("<p style='left: {left}px; top: {top}px; font-size: {size}px; transform: {how}'>{text}</p>");
        }
        let html = format!(
            "<style>body {{ margin: 0; background: white; color: black; font-family: {script} }}
             p {{ position: absolute; margin: 0; white-space: nowrap; transform-origin: 0 0 }}</style><body>{lines}</body>"
        );
        let mut doc = open(script, &html);
        let viewport = Viewport {
            width: 640.0,
            height: 520.0,
            auto_height: false,
        };
        check_page(&format!("{script} turned"), &mut doc, &gpu, viewport, 1.0, TURNED);
    }
}

/// Every letter the film uses at once, big enough to be drawn from fields: more than two thousand, most of them Chinese,
/// Japanese and Korean. More than the image atlas holds at their full fineness only makes them softer.
#[test]
fn thousands_of_letters_at_once_are_all_there() {
    let gpu = gpu();
    let mut html = String::from(
        "<style>body { margin: 0; background: white; color: black; font-size: 48px }
         p { margin: 0; line-height: 1.3; word-break: break-all }</style><body>",
    );
    let mut letters = 0;
    for script in ["ja", "ko", "zh-Hans", "zh-Hant"] {
        let mut all: Vec<char> = said(script).concat().chars().filter(|c| !c.is_ascii()).collect();
        all.sort_unstable();
        all.dedup();
        letters += all.len();
        html += &format!(
            "<p style='font-family: {script}'>{}</p>",
            all.iter().collect::<String>()
        );
    }
    assert!(letters > 2300, "{letters} letters");
    html += "</body>";
    let mut doc = open("wall", &html);
    let viewport = Viewport {
        width: 2000.0,
        height: 100.0,
        auto_height: true,
    };
    check_page("a wall of letters", &mut doc, &gpu, viewport, 1.0, CROWDED);
}

/// One page for a long time: a feed that says something in another script at every step and forgets the oldest, under a
/// title that's as big as it's ever been, beside a map that zooms and turns, on a screen whose scale changes. The
/// renderer that has drawn it all along draws what the CPU does, what one that has never seen it does, and the letters'
/// own shapes.
#[test]
fn a_long_session_keeps_its_letters() {
    let mut gpu = gpu();
    let mut doc = open(
        "session.html",
        "<style>
            body { margin: 0; background: white; color: black }
            p { margin: 0; line-height: 1.4; white-space: nowrap }
            #title { position: absolute; left: 8.4px; top: 2px; font-weight: 900 }
            #feed { position: absolute; left: 8px; top: 170.6px }
            #map { position: absolute; left: 330px; top: 260px; transform-origin: 0 0 }
         </style><body><p id='title'></p><div id='feed'></div><div id='map'></div></body>",
    );
    let viewport = Viewport {
        width: 640.0,
        height: 480.0,
        auto_height: false,
    };
    let said: Vec<Vec<String>> = SCRIPTS.into_iter().map(said).collect();
    let find = |doc: &Document, id: &str| doc.element_by_id(id).unwrap();
    let (title, feed, map) = (find(&doc, "title"), find(&doc, "feed"), find(&doc, "map"));
    let mut lines = std::collections::VecDeque::new();
    for step in 0..24 {
        let script = step % SCRIPTS.len();
        let say = |n: usize| &said[script][(step * 13 + n * 29) % said[script].len()];
        for n in 0..3 {
            let size = [10.0, 12.5, 14.0, 16.0, 19.0, 23.0][(step + n) % 6];
            let line = format!(
                "<p style='font-family: {}; font-size: {size}px; font-weight: {}'>{}</p>",
                SCRIPTS[script],
                [400, 600, 900][(step + n) % 3],
                say(n)
            );
            lines.extend(doc.insert_html(feed, None, &line).unwrap());
        }
        while lines.len() > 11 {
            doc.remove(lines.pop_front().unwrap()).unwrap();
        }
        doc.set_text(title, say(3));
        doc.set_style(title, "font-family", Some(SCRIPTS[script])).unwrap();
        let big = format!("{}px", 28 + step * 37 % 80);
        doc.set_style(title, "font-size", Some(&big)).unwrap();
        // The map's names come and go; between those, it only zooms and turns.
        if step % 4 == 0 {
            let name = format!(
                "<p style='font-family: {}; font-size: 20px'>{}</p>",
                SCRIPTS[script],
                say(4)
            );
            doc.insert_html(map, None, &name).unwrap();
        }
        let zoom = 1.0 + (step % 9) as f32 * 0.35;
        let how = format!("rotate({}deg) scale({zoom})", (step * 5 % 40) as i32 - 20);
        doc.set_style(map, "transform", Some(&how)).unwrap();
        let scale = [1.0, 1.5, 1.25, 2.0][step / 6 % 4];

        let name = format!("session {step}");
        let drawn = gpu.as_mut().map(|gpu| {
            gpu.renderer.update(&gpu.device, &gpu.queue, &mut doc, viewport, scale);
            let size = ((viewport.width * scale) as u32, (viewport.height * scale) as u32);
            gpu.renderer.capture(&gpu.device, &gpu.queue, size)
        });
        doc.update(viewport);
        let compares = step % 4 == 3;
        if drawn.is_none() && !compares {
            continue;
        }
        let frame = doc.current().unwrap().clone();
        let cpu = doc.render(&frame, scale);
        if let Some(drawn) = &drawn {
            check(&name, &cpu, drawn, scale);
        }
        if !compares {
            continue;
        }
        let list = frame.display_list.scaled(scale);
        let exact = Exact::new(&list, doc.engine_mut(), cpu.width, cpu.height);
        check_exact(&format!("{name} on the CPU"), &exact, &cpu, TURNED);
        if let (Some(drawn), Some(gpu)) = (&drawn, &gpu) {
            check_exact(&format!("{name} on the GPU"), &exact, drawn, TURNED);
            let fresh = gpu
                .renderer
                .sibling()
                .render_image(&gpu.device, &gpu.queue, &list, doc.engine_mut());
            assert_within_rounding(&format!("{name} drawn afresh"), &fresh, drawn);
        }
    }
}
