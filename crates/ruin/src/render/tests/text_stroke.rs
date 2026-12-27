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
