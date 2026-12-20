use super::*;
use crate::document::PaintPath;
use crate::render::capture::*;

/// A page with something of each kind: gradients, shadows, rounded clips, a layer, a transform, text, an image.
const MIXED: &str = r#"<html><head><style>
    body { margin: 0; background: #f4f4f8; font-size: 14px }
    #card { position: absolute; left: 10px; top: 10px; width: 120px; height: 70px; border-radius: 10px;
            background: linear-gradient(90deg, #36c, #c36); box-shadow: 0 4px 12px rgba(0,0,0,0.4);
            border: 2px solid #222 }
    #clip { position: absolute; left: 150px; top: 10px; width: 60px; height: 60px; overflow: hidden;
            border-radius: 30px }
    #clip div { width: 200px; height: 200px; background: radial-gradient(circle, gold, teal) }
    #layer { position: absolute; left: 10px; top: 90px; width: 80px; height: 30px; opacity: 0.5;
             isolation: isolate; background: red }
    #layer span { color: white }
    #turn { position: absolute; left: 120px; top: 95px; width: 40px; height: 20px; background: green;
            transform: rotate(20deg) }
    #img { position: absolute; left: 180px; top: 90px; width: 16px; height: 16px; background: url(dot.png) }
    p { position: absolute; left: 10px; top: 130px; margin: 0; color: #333 }
    .hot { color: crimson }
    </style></head><body><div id="card"></div><div id="clip"><div></div></div>
    <div id="layer"><span>layer</span></div><div id="turn"></div><div id="img"></div>
    <p id="p">Captured text, <b>bold</b> too.</p></body></html>"#;

fn viewport() -> Viewport {
    Viewport {
        width: 240.0,
        height: 160.0,
        auto_height: false,
    }
}

fn mixed() -> Document {
    let mut doc = Document::from_html("mixed.html", MIXED);
    let pixels: Vec<u8> = (0..8 * 8).flat_map(|i| [(i * 4) as u8, 90, 200, 255]).collect();
    let image = Image::from_rgba8(8, 8, pixels).unwrap();
    doc.set_image("dot.png", Arc::new(image));
    doc
}

#[test]
fn a_capture_draws_the_live_frame_again_pixel_for_pixel() {
    for scale in [1.0, 2.0] {
        let mut doc = mixed();
        let capture = FrameCapture::next_frame(&mut doc, viewport(), scale);
        let frame = doc.current().unwrap().clone();
        let live = doc.render(&frame, scale);
        let replay = capture.render();
        assert_eq!((replay.width, replay.height), (live.width, live.height), "at {scale}");
        assert!(
            replay.pixels == live.pixels,
            "the replay at {scale} differs from the live frame"
        );
        assert_eq!(capture.size, (live.width, live.height));
        // It needs nothing of the page: the page changing after doesn't change it.
        let card = doc.element_by_id("card").unwrap();
        doc.set_class(card, "gone", true);
        doc.update(viewport());
        assert!(capture.render().pixels == live.pixels);
    }
}

#[test]
fn a_capture_saved_and_loaded_is_the_same_capture() {
    let mut doc = mixed();
    doc.update(viewport());
    let p = doc.element_by_id("p").unwrap();
    doc.set_class(p, "hot", true);
    doc.record_update_detail();
    doc.update(viewport());
    let capture = FrameCapture::current(&mut doc, 1.5).unwrap();
    let bytes = capture.save();
    let loaded = FrameCapture::load(&bytes).unwrap();
    assert!(loaded.render().pixels == capture.render().pixels);
    assert_eq!(loaded.table, capture.table);
    assert_eq!(loaded.size, capture.size);
    assert_eq!(loaded.page.elements, capture.page.elements);
    assert_eq!(loaded.page.cmd_elements, capture.page.cmd_elements);
    assert_eq!(loaded.page.history, capture.page.history);
    assert_eq!(loaded.page.causes, capture.page.causes);
    assert_eq!(loaded.page.detail, capture.page.detail);
    // (Images loaded are new images, with ids of their own: the bytes below compare their pixels.)
    assert_eq!(loaded.page.list.list.cmds.len(), capture.page.list.list.cmds.len());
    assert_eq!(loaded.save(), bytes, "saving what was loaded writes the same bytes");
    assert!(capture.page.detail.as_ref().is_some_and(|d| !d.restyled.is_empty()));
    assert_eq!(capture.page.record().map(|r| r.path), Some(PaintPath::Patch));
    // Every cut of the bytes is an error, not a panic.
    for end in (0..bytes.len()).step_by(97) {
        assert!(FrameCapture::load(&bytes[..end]).is_err(), "{end} bytes");
    }
    let mut bad = bytes.clone();
    bad[8] = 99;
    assert!(FrameCapture::load(&bad).unwrap_err().message.contains("version 99"));
}

#[test]
fn a_capture_links_draws_to_the_elements_that_drew_them() {
    let mut doc = mixed();
    let capture = FrameCapture::next_frame(&mut doc, viewport(), 1.0);
    let t = &capture.table;
    // One partly hidden is drawn in pieces, one after another, each a draw.
    let instances = (0..t.draws.len())
        .filter(|&i| i == 0 || (t.draws[i - 1].pass, t.draws[i - 1].instance) != (t.draws[i].pass, t.draws[i].instance))
        .count();
    assert_eq!(instances as u64, t.stats.instances);
    // What's hidden under an opaque box drawn after it isn't drawn, so shades nothing.
    let shaded = t.draws.iter().filter(|d| d.left_out != LeftOut::Hidden);
    assert_eq!(shaded.map(|d| d.fragments).sum::<u64>(), t.stats.fragments);
    let label = |id: &str| {
        t.draws
            .iter()
            .filter_map(|d| capture.element_of_draw(d))
            .find(|e| e.path.ends_with(id))
            .map(|e| e.path.clone())
    };
    let all: Vec<_> = t
        .draws
        .iter()
        .map(|d| (d.kind_name(), capture.element_of_draw(d).map(|e| e.path.as_str())))
        .collect();
    assert_eq!(label("#card").as_deref(), Some("html > body > div#card"));
    for id in ["div#clip > div", "div#layer", "p#p"] {
        assert!(label(id).is_some(), "{id} in {all:?}");
    }
    let card = capture.page.elements.iter().find(|e| e.label == "div#card").unwrap();
    assert_eq!(card.site.as_deref(), Some("mixed.html:17:26"));
    assert_eq!(NodeId::from_bits(card.node), doc.element_by_id("card"));
    // The shadow, the gradient and the border are the card's.
    let kinds: Vec<&str> = t
        .draws
        .iter()
        .filter(|d| capture.element_of_draw(d).is_some_and(|e| e.label == "div#card"))
        .map(Draw::kind_name)
        .collect();
    for k in ["shadow", "linear", "border"] {
        assert!(kinds.contains(&k), "{k} in {kinds:?}");
    }
    // The clip's child is drawn in a rounded clip that trims it; the canvas in none.
    let gold = t.draws.iter().find(|d| d.kind_name() == "radial").unwrap();
    assert!(gold.clip_depth >= 1 && gold.trimming >= 1, "{gold:?}");
    assert_eq!(t.clips[gold.clip as usize].kind, ClipKind::Rounded);
    assert_ne!(t.clips[gold.clip as usize].cmd, NONE);
    assert_eq!(capture.page.cmd_elements.len(), capture.page.list.list.cmds.len());
}

#[test]
fn the_core_says_how_it_took_each_change_and_why_it_built_again() {
    let mut doc = mixed();
    doc.update(viewport());
    let mut core = RenderCore::new(4096);
    let list = doc.current().unwrap().display_list.clone();
    core.prepare(&list, doc.engine_mut());
    assert_eq!(core.last_update().path, RenderPath::Prepare);
    assert!(core.last_update().uploaded > 0);
    // The clock set with it is the same frame's; set again, it's only the clock.
    core.set_time(list.time);
    assert_eq!(core.last_update().path, RenderPath::Prepare);
    core.set_time(1.0);
    assert_eq!(core.last_update().path, RenderPath::Time);
    // A color patched in place.
    let p = doc.element_by_id("p").unwrap();
    doc.set_class(p, "hot", true);
    let Damage::Paint(ranges) = doc.update(viewport()) else {
        panic!("a patch")
    };
    let list = doc.current().unwrap().display_list.clone();
    assert!(core.patch(&list, &ranges, doc.engine_mut()));
    core.set_time(list.time);
    let u = core.last_update();
    assert_eq!((u.path, u.fallback), (RenderPath::Patch, None));
    assert_eq!(u.note().path, "patch");
    // A list of another length can't be patched: it's built again, and says why.
    let mut longer = list.clone();
    longer.cmds.push(longer.cmds[0].clone());
    core.patch(&longer, std::slice::from_ref(&(0..1)), doc.engine_mut());
    let u = core.last_update();
    assert_eq!(
        (u.path, u.fallback),
        (RenderPath::Rebuilt, Some(RenderFallback::CommandCountChanged))
    );
    for f in RenderFallback::ALL {
        assert_eq!(RenderFallback::from_name(f.name()), Some(f));
        assert_eq!(render_name(f.name()), Some(f.name()));
    }
}
