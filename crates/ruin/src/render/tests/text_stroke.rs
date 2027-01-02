use super::*;

#[test]
fn stroke_fields_reuse_equivalent_em_widths_without_aliasing_fill() {
    let mut doc = Document::from_html("field reuse", "<style>body {font-size:64px}</style><body>A</body>");
    let mut list = doc
        .frame(Viewport {
            width: 240.0,
            height: 200.0,
            auto_height: false,
        })
        .display_list;
    let mut core = RenderCore::new(4096);
    core.prepare(&list, doc.engine_mut());
    let fills = core.atlas.fields.len();
    assert_eq!(fills, 1);
    for cmd in &mut list.cmds {
        if let Cmd::Glyphs { stroke, .. } = cmd {
            *stroke = 4.0;
        }
    }
    core.prepare(&list, doc.engine_mut());
    assert_eq!(
        core.atlas.fields.len(),
        fills + 1,
        "a stroke must not reuse the fill field"
    );
    let scaled = list.scaled(2.0);
    core.prepare(&scaled, doc.engine_mut());
    assert_eq!(
        core.atlas.fields.len(),
        fills + 1,
        "proportional width and size reuse their field"
    );
    for cmd in &mut list.cmds {
        if let Cmd::Glyphs { stroke, .. } = cmd {
            *stroke = 8.0;
        }
    }
    core.prepare(&list, doc.engine_mut());
    assert_eq!(
        core.atlas.fields.len(),
        fills + 2,
        "a different width/em has different coverage"
    );
}

#[test]
fn stroke_fields_dont_pile_up_as_the_width_changes() {
    let mut doc = Document::from_html("widths", "<style>body {font-size:64px}</style><body>A</body>");
    let mut list = doc
        .frame(Viewport {
            width: 240.0,
            height: 200.0,
            auto_height: false,
        })
        .display_list;
    let mut core = RenderCore::new(4096);
    core.atlas.field_room = 1 << 16;
    let mut most = 0;
    for step in 1..=40 {
        for cmd in &mut list.cmds {
            if let Cmd::Glyphs { stroke, .. } = cmd {
                *stroke = step as f32 / 4.0;
            }
        }
        core.prepare(&list, doc.engine_mut());
        assert!(!core.atlas.fields.is_empty(), "step {step}");
        most = most.max(core.atlas.field_bytes);
    }
    // What was there when it was full, and the one that filled it.
    assert!(most > 1 << 16 && most < 3 << 16, "{most}");
}

/// A page of `letters`, each run of `each` of them in a paragraph of its own, with a stroke so wide that a letter's field
/// has some 200,000 texels.
fn wide_strokes(letters: usize, each: usize) -> Document {
    let letters: Vec<char> = ('A'..='Z')
        .chain('a'..='z')
        .chain('\u{391}'..='\u{3a1}')
        .collect::<Vec<_>>()[..letters]
        .into();
    let runs: String = letters
        .chunks(each)
        .map(|run| format!("<p>{}</p>", run.iter().collect::<String>()))
        .collect();
    let css = "p { position: absolute; margin: 60px; font-size: 48px; white-space: nowrap; letter-spacing: -0.6em;
        -webkit-text-stroke: 300px red }";
    Document::from_html("wide.html", &format!("<style>{css}</style>{runs}"))
}

const WIDE: Viewport = Viewport {
    width: 1200.0,
    height: 200.0,
    auto_height: false,
};

/// How many texels of fields `core` made to draw `doc`, and the bytes of those it holds.
fn fields_made(core: &mut RenderCore, doc: &mut Document) -> (usize, usize) {
    let was = core.atlas.letters.field_texels;
    let list = doc.frame(WIDE).display_list.clone();
    core.prepare(&list, doc.engine_mut());
    (core.atlas.letters.field_texels - was, core.atlas.field_bytes)
}

/// However many letters with the widest strokes there are, in one run or in many, each one's field is made about once,
/// few at a time, and no more of them than there's room to draw; and none again for the next frame.
#[test]
fn wide_strokes_make_each_letters_field_once() {
    // Room to draw four of them, and to keep one beside those being drawn. When not all fit, they're made again with a
    // quarter of the texels.
    for (letters, each) in [(24, 24), (24, 1)] {
        let mut doc = wide_strokes(letters, each);
        let mut core = RenderCore::new(1024);
        core.atlas.field_room = 1 << 20;
        let (made, bytes) = fields_made(&mut core, &mut doc);
        assert!(made < 8 << 20, "{letters} letters by {each}: {made} texels");
        assert!(bytes < 16 << 20, "{letters} letters by {each}: {bytes} bytes");
        let (again, _) = fields_made(&mut core, &mut doc);
        assert_eq!(
            again, 0,
            "{letters} letters by {each}: texels made in the next frame, after {made}"
        );
    }
}
