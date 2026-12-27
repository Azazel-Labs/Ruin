//! The command a patch that fell back names ([`RenderUpdate::cmd`]), and the element the document finds for it.

use super::*;

const PAGE: &str = r#"<body style="margin: 0">
    <div id="box" style="width: 40px; height: 40px; overflow: hidden"><p id="text">Some text</p></div>
</body>"#;

fn viewport() -> Viewport {
    Viewport {
        width: 256.0,
        height: 256.0,
        auto_height: false,
    }
}

fn page() -> (Document, DisplayList) {
    let mut doc = Document::from_html("fallback.html", PAGE);
    doc.update(viewport());
    let list = doc.current().unwrap().display_list.clone();
    (doc, list)
}

#[test]
fn a_patch_that_falls_back_names_its_command_and_the_document_its_element() {
    let (mut doc, list) = page();
    let mut core = RenderCore::new(4096);
    core.prepare(&list, doc.engine_mut());
    assert_eq!(core.last_update().cmd, None);
    // A clip can't be patched in place: it's the command the core says it built again for.
    let clip = list.cmds.iter().position(|c| matches!(c, Cmd::PushClip(_))).unwrap();
    assert!(!core.patch(&list, std::slice::from_ref(&(clip..clip + 1)), doc.engine_mut()));
    let u = core.last_update();
    assert_eq!(
        (u.path, u.fallback, u.cmd),
        (
            RenderPath::Rebuilt,
            Some(RenderFallback::PassChanged),
            Some(clip as u32)
        )
    );
    let boxed = doc.element_by_id("box");
    assert_eq!(doc.command_owner(clip), boxed);
    doc.update(viewport());
    doc.note_render(u.note());
    let note = doc.frame_history().last().unwrap().render.unwrap();
    assert_eq!((note.cmd, note.element), (Some(clip as u32), boxed));
    // One that patches, or a fallback of the whole list's, names none.
    core.patch(&list, &[], doc.engine_mut());
    assert_eq!(core.last_update().cmd, None);
    let mut longer = list.clone();
    longer.cmds.push(longer.cmds[0].clone());
    core.patch(&longer, std::slice::from_ref(&(0..1)), doc.engine_mut());
    let u = core.last_update();
    assert_eq!((u.fallback, u.cmd), (Some(RenderFallback::CommandCountChanged), None));
}
