//! Pages into a copy kept in memory, as a texture is: it has to match a fresh drawing after every change.

use ruin::{Document, MediaResolution, Viewport};

use super::*;

/// Two boxes far apart, a line of text and a box that moves by itself, on a see-through page.
const PAGE: &str = "<style>body { margin: 0; height: 100vh } div { position: absolute; width: 40px; height: 20px; \
     background: rgba(200, 40, 40, 0.5) } #b { right: 0; bottom: 0 } #c { left: 80px; top: 30px; width: 90px } \
     .on { background: blue } .go { transform: translateX(50px); transition: transform 1s linear }</style>\
     <div id='a'></div><div id='b'></div><div id='c'>Score 0</div>";

#[derive(Default)]
struct Kept {
    size: Option<(u32, u32)>,
    pixels: Vec<u8>,
    /// How many pixels were copied.
    copied: u32,
}

impl Target for Kept {
    fn size(&self) -> Option<(u32, u32)> {
        self.size
    }

    fn replace(&mut self, size: (u32, u32), pixels: &[u8]) {
        assert_eq!(pixels.len(), (size.0 * size.1 * 4) as usize);
        self.size = Some(size);
        self.pixels = pixels.to_vec();
        self.copied += size.0 * size.1;
    }

    fn write(&mut self, (x, y): (u32, u32), (w, h): (u32, u32), pixels: &[u8]) {
        assert_eq!(pixels.len(), (w * h * 4) as usize);
        let width = self.size.expect("a size").0;
        for (row, line) in pixels.chunks_exact(w as usize * 4).enumerate() {
            let at = ((y as usize + row) * width as usize + x as usize) * 4;
            self.pixels[at..at + line.len()].copy_from_slice(line);
        }
        self.copied += w * h;
    }
}

struct Shown {
    doc: Document,
    painter: Painter<Kept>,
    scale: f32,
    size: (u32, u32),
}

impl Shown {
    fn new(scale: f32, size: (u32, u32)) -> Shown {
        Shown {
            doc: Document::from_html("page", PAGE),
            painter: Painter::new(Kept::default()),
            scale,
            size,
        }
    }

    /// A frame at `time`: returns how many pixels it copied, having checked what the copy shows.
    fn frame(&mut self, time: f64) -> u32 {
        let (scale, size) = (self.scale, self.size);
        self.doc
            .set_media_resolution(MediaResolution::dppx(scale).expect("a resolution"));
        self.doc.set_time(time);
        let damage = self.doc.update(Viewport {
            width: size.0 as f32 / scale,
            height: size.1 as f32 / scale,
            auto_height: false,
        });
        self.painter.target.copied = 0;
        self.painter.paint(&mut self.doc, damage, scale, size);

        let mut fresh = cpu::Renderer::new();
        fresh.set_view(size, (0.0, 0.0));
        let mirror = &mut self.painter.mirror;
        let fresh = fresh.render(&mirror.list, &mut mirror.glyphs, None);
        assert!(
            fresh.pixels == self.painter.target.pixels,
            "the copy isn't the page at {time}"
        );
        self.painter.target.copied
    }

    fn node(&self, id: &str) -> ruin::NodeId {
        self.doc.element_by_id(id).expect("the element")
    }
}

#[test]
fn only_what_changes_is_copied() {
    for scale in [1.0, 1.5] {
        let size = ((400.0 * scale) as u32, (300.0 * scale) as u32);
        let mut page = Shown::new(scale, size);
        assert_eq!(page.frame(0.0), size.0 * size.1);
        assert_eq!(page.frame(0.1), 0, "nothing changed");

        let (a, b, c) = (page.node("a"), page.node("b"), page.node("c"));
        page.doc.set_class(a, "on", true);
        page.doc.set_class(b, "on", true);
        let copied = page.frame(0.2);
        // Two boxes of 40 by 20, in opposite corners.
        let boxes = 2.0 * 800.0 * scale * scale;
        assert!(
            copied > 0 && (copied as f32) < boxes * 1.5,
            "{copied} pixels at {scale}"
        );

        page.doc.set_text(c, "Score 10");
        let copied = page.frame(0.3);
        assert!(copied > 0 && copied < size.0 * size.1, "{copied} pixels for a text");
    }
}

#[test]
fn what_moves_is_followed_until_it_rests() {
    let mut page = Shown::new(1.0, (400, 300));
    page.frame(0.0);
    let a = page.node("a");
    page.doc.set_class(a, "go", true);
    let moved = (1..14).filter(|i| page.frame(f64::from(*i) * 0.1) > 0).count();
    assert!(moved >= 10, "{moved} frames");
    assert_eq!(page.frame(1.5), 0, "it's at rest");
}

#[test]
fn a_new_size_scale_or_document_is_drawn_whole() {
    let mut page = Shown::new(1.0, (400, 300));
    page.frame(0.0);
    page.size = (420, 310);
    assert_eq!(page.frame(0.1), 420 * 310);
    page.scale = 2.0;
    assert_eq!(page.frame(0.2), 420 * 310);
    page.doc = Document::from_html("page", &PAGE.replace("Score 0", "Another"));
    page.painter.forget();
    assert_eq!(page.frame(0.3), 420 * 310);
}
