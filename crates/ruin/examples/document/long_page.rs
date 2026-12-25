//! How much work `content-visibility: auto` saves on a long page: what's laid out and drawn with it and without, in
//! counts, which are the same on any machine.
//!
//! `cargo run -p ruin --example document_long_page`

use ruin::document::{Document, PaintPath, Viewport};

const VIEW: (f32, f32) = (900.0, 700.0);

/// An article of `n` sections, no two alike, each a heading, some paragraphs and a table of a few rows.
fn page(n: usize, skip: bool) -> String {
    let auto = if skip {
        "content-visibility: auto; contain-intrinsic-size: 300px;"
    } else {
        ""
    };
    let mut html = format!(
        "<style>body {{ margin: 0; font-size: 14px }} section {{ {auto} padding: 12px; border-bottom: 1px solid #ccc }}
        .row {{ display: flex; gap: 8px }} .row b {{ width: 120px }}</style>"
    );
    for i in 0..n {
        html += &format!("<section><h2>Section {i}</h2>");
        for p in 0..1 + i % 4 {
            html += &format!("<p>Paragraph {p} of section {i} has <em>a few</em> words in it, and then some more. </p>");
        }
        for r in 0..i % 7 {
            html += &format!("<div class=row><b>Row {r}</b><span>{}</span></div>", i * r);
        }
        html += "</section>";
    }
    html
}

fn main() {
    println!("| Sections | Skipping | Boxes | Texts laid out | Draws | Commands redone by a scroll through it all |");
    println!("|---:|---|---:|---:|---:|---:|");
    for n in [100, 1000, 3000] {
        for skip in [false, true] {
            let mut doc = Document::from_html("long.html", &page(n, skip));
            let mut scroll = 0.0;
            doc.set_page_scroll(0.0, scroll);
            // Says that the page is scrolled as it's told to.
            doc.take_page_shift();
            let view = Viewport {
                width: VIEW.0,
                height: VIEW.1,
                auto_height: true,
            };
            doc.update(view);
            let (boxes, texts, draws) = {
                let f = doc.current().expect("a frame");
                let draws = f.display_list.cmds.iter().filter(|c| c.draws_only()).count();
                (f.layout.boxes.len(), f.layout.texts.len(), draws)
            };
            let (mut redone, mut frame) = (0, 0);
            loop {
                let end = doc.current().map_or(0.0, |f| f.layout.size.1) - VIEW.1;
                if scroll >= end {
                    break;
                }
                scroll = (scroll + 0.5 * VIEW.1).min(end);
                doc.set_page_scroll(0.0, scroll);
                doc.update(view);
                scroll += doc.take_page_shift();
                for r in doc.frame_history().filter(|r| r.frame > frame) {
                    redone += r.changed;
                    assert_ne!(r.path, PaintPath::Full, "a scroll styles and lays out only what's near");
                }
                frame = doc.frame_history().last().map_or(frame, |r| r.frame);
            }
            let skip = if skip { "yes" } else { "no" };
            println!("| {n} | {skip} | {boxes} | {texts} | {draws} | {redone} |");
        }
    }
}
