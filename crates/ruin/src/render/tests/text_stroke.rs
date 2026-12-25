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
