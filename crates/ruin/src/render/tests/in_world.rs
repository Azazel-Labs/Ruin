//! A page drawn straight into a 3D scene ([`Document::set_in_world`]): what stands off it says how far, head-on too, its
//! text and paths are sharp from anywhere, nothing's left out as hidden, and patches draw what a fresh core does.

use super::*;

const VIEW: Viewport = Viewport {
    width: 400.0,
    height: 300.0,
    auto_height: false,
};

const PAGE: &str = r##"<html><head><style>
    body { margin: 0; width: 400px; height: 300px; background: #123; color: white; font-size: 14px; perspective: 1000px }
    #lifted { position: absolute; left: 40px; top: 30px; width: 200px; height: 90px; background: #456;
        transform: translateZ(50px) }
    #lifted.up { transform: translateZ(120px) }
    #scene { position: absolute; left: 40px; top: 150px; width: 200px; height: 90px; transform-style: preserve-3d }
    #deep { width: 100px; height: 40px; background: #654; transform: translateZ(-80px) }
    #under, #over { position: absolute; left: 280px; top: 30px; width: 100px; height: 100px; background: #a33 }
    #over { background: #3a3 }
    #over.on { background: #33a }
    svg { position: absolute; left: 280px; top: 160px }
    #soft, #group, #masked, #glass, #cut { position: absolute; top: 250px; width: 60px; height: 40px; background: #a63 }
    #soft { left: 10px; filter: blur(3px); transform: translateZ(20px) }
    #soft.on { background: #3a6 }
    #group { left: 90px; opacity: 0.5; transform: translateZ(30px) }
    #group i { position: absolute; left: 20px; top: 10px; width: 60px; height: 20px; background: #fff }
    #group.on { opacity: 0.8 } #group.up { transform: translateZ(60px) }
    #masked { left: 180px; mask: linear-gradient(#000, transparent) }
    #masked.on { background: #63a }
    #glass { left: 250px; background: none; backdrop-filter: blur(4px); transform: translateZ(10px) }
    #cut { left: 320px; clip-path: polygon(0 0, 100% 20%, 60% 100%); transform: translateZ(15px) }
    #cut.on { clip-path: polygon(0 0, 80% 20%, 60% 100%) }
</style></head><body>
    <div id="under">Under</div><div id="over"></div>
    <div id="lifted"><p id="p">Lifted 😀 off</p></div>
    <div id="scene"><div id="deep">Deep</div></div>
    <div id="soft">Soft</div><div id="group"><i></i>In it</div><div id="masked">Masked</div><div id="glass"></div>
    <div id="cut">Cut</div>
    <svg width="90" height="90"><path d="M10 10L80 20L60 80Z" fill="#fc0"/></svg>
</body></html>"##;

fn open(in_world: bool) -> Document {
    let mut doc = Document::from_html("in-world.html", PAGE);
    let font = include_bytes!("../../../fonts/emoji/Emoji.ttf");
    assert!(doc.add_fallback_font(&crate::document::FallbackFont::new(font.to_vec())));
    doc.set_in_world(in_world);
    doc.update(VIEW);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc
}

fn prepared(doc: &mut Document) -> RenderCore {
    let list = doc.current().unwrap().display_list.clone();
    let mut core = RenderCore::new(8192);
    core.prepare(&list, doc.engine_mut());
    core
}

/// How far each transform's box divides the page's points, as world.wgsl's `world_lifted` reads its record at the page's
/// corner.
fn shrinks(core: &RenderCore) -> Vec<f32> {
    let seen = core.cpu_xforms.iter().filter(|x| x.t[3] == PROJECTIVE);
    seen.map(|x| x.im[3] / x.im[2]).collect()
}

#[test]
fn what_stands_off_the_page_head_on_says_how_far() {
    let core = prepared(&mut open(true));
    let found = shrinks(&core);
    // 50 px off the page, and what a scene holds 80 px behind it.
    for z in [50.0, -80.0] {
        let shrink = 1.0 - z / crate::paint::WORLD_PERSPECTIVE;
        assert!(found.iter().any(|s| (s - shrink).abs() < 1e-6), "{z}: {found:?}");
    }
    // The page as it's shown alone has it as a scale, with no depth.
    assert_eq!(shrinks(&prepared(&mut open(false))), Vec::<f32>::new());
    // Nor are any of a page's projections drawn into a layer: what needs one has a sheet that stands in the scene.
    let list = open(true).current().unwrap().display_list.clone();
    let layers = |in_world| crate::paint::projection_layers(&list.cmds, in_world);
    assert!(
        layers(DrawnIn::World).iter().all(|&l| !l),
        "{:?}",
        layers(DrawnIn::World)
    );
    assert!(layers(DrawnIn::Page).iter().any(|&l| l), "{:?}", layers(DrawnIn::Page));
}

/// `-ruin-spatial: page` lets 3D through with no `perspective` and no `preserve-3d` between, and what's lifted in something
/// lifted stands off that.
#[test]
fn in_a_spatial_page_what_is_lifted_stands_off_it() {
    let page = |css: &str, in_world: bool| {
        let html = format!(
            "<style>body {{ margin: 0 }} div {{ width: 100px; height: 40px; background: #456 }} {css}
            #scene {{ transform-style: preserve-3d }} #scene div {{ translate: 0 0 -80px }}</style>
            <main id='m'><section><div id='a' style='translate: 0 0 50px'><div style='transform: translateZ(20px)'></div></div>
            </section><div id='scene'><div></div></div></main>"
        );
        let mut doc = Document::from_html("spatial.html", &html);
        doc.set_in_world(in_world);
        doc.update(VIEW);
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        doc
    };
    let mut found = shrinks(&prepared(&mut page("main { -ruin-spatial: page }", true)));
    found.sort_by(f32::total_cmp);
    found.dedup();
    // 20 px off what's 50 off the page, that itself, the box that starts the 3D scene, and what's 80 behind it.
    let shrink = [70.0, 50.0, 0.0, -80.0].map(|z: f32| 1.0 - z / crate::paint::WORLD_PERSPECTIVE);
    assert_eq!(found.len(), 4, "{found:?}");
    assert!(found.iter().zip(shrink).all(|(a, b)| (a - b).abs() < 2e-5), "{found:?}");
    let flat = |doc: &mut Document| shrinks(&prepared(doc)).iter().all(|&s| s == 1.0);
    assert!(flat(&mut page("", true)));
    // Alone, a page is as it was without it.
    let (with, without) = (page("main { -ruin-spatial: page }", false), page("", false));
    assert_eq!(
        with.current().unwrap().display_list,
        without.current().unwrap().display_list
    );
    // It can come and go.
    let mut doc = page("main.on { -ruin-spatial: page }", true);
    let main = doc.element_by_id("m").unwrap();
    for on in [Some("on"), None] {
        doc.set_attr(main, "class", on);
        doc.update(VIEW);
        assert_eq!(flat(&mut doc), on.is_none());
    }
}

#[test]
fn everything_is_drawn_to_be_seen_from_anywhere() {
    let core = prepared(&mut open(true));
    assert!(core.in_world());
    // What a filter or a group holds is drawn on a sheet, which is a page like any.
    let own = core.passes()[0].items.iter().flat_map(|item| match item {
        PassItem::Instances(run) => run.clone(),
        _ => 0..0,
    });
    let kinds: Vec<u32> = own.map(|i| core.cpu_hot[i as usize].kind & KIND).collect();
    assert!(kinds.contains(&FIELD), "{kinds:?}");
    assert!(
        !kinds.iter().any(|&k| k == BARE_GLYPH || k == GLYPH),
        "text and paths from bitmaps: {kinds:?}"
    );
    // The canvas is the panel, not the plane it's in.
    assert_eq!(core.cpu_hot[0].rect, [0.0, 0.0, 400.0, 300.0]);
    // One box covers another whole: seen from the side, it might not.
    assert!((0..core.passes().len()).all(|p| core.hidden(p).is_empty() && core.trimmed(p).is_empty()));
    // On a page alone it's left out, where no glass over the page needs all of it.
    let mut doc = Document::from_html("flat.html", &PAGE.replace(r#"<div id="glass"></div>"#, ""));
    doc.update(VIEW);
    let flat = prepared(&mut doc);
    assert!(!flat.in_world());
    assert!((0..flat.passes().len()).any(|p| !flat.hidden(p).is_empty()));
}

/// An emoji has every size it may be seen at, and is halved whole when pictures run out of memory.
#[test]
fn an_emoji_has_all_its_levels() {
    let emoji = |core: &RenderCore| {
        let all = core.cpu_hot.iter().filter(|h| h.kind & KIND == IMAGE);
        let colds: Vec<Cold> = all.map(|h| core.cpu_colds[h.more as usize]).collect();
        let [cold] = colds[..] else { panic!("one emoji") };
        cold
    };
    let mut doc = open(true);
    let list = doc.current().unwrap().display_list.clone();
    let mut core = prepared(&mut doc);
    let whole = emoji(&core);
    assert_eq!(whole.aux1[2], IMAGE_GLYPH | IMAGE_LEVELS);
    let texels = |c: &Cold| [c.aux1[1] & 0xffff, c.aux1[1] >> 16];
    assert!(texels(&whole).iter().all(|n| n % 64 == 0), "{:?}", texels(&whole));
    assert_eq!(whole.aux0[2], WORLD_EM / 14.0);
    core.set_image_budget(1 << 18);
    core.prepare(&list, doc.engine_mut());
    let halved = emoji(&core);
    let times = texels(&whole)[0] / texels(&halved)[0];
    assert!(times > 1 && times.is_power_of_two(), "{times}");
    assert_eq!(texels(&halved), texels(&whole).map(|n| n / times));
    assert_eq!(halved.aux0[2], whole.aux0[2] / times as f32);
    // Its pixels aren't kept once they're asked for, and are the same again.
    let again = prepared(&mut doc);
    let write = again.texture_writes().next().unwrap();
    let first = write.bytes().into_owned();
    assert!(first.iter().any(|&b| b != 0) && !write.image.has_level(0));
    assert!(first == *write.bytes(), "drawn again as it was");
    // On a page alone it's a picture of the size it's drawn at.
    let flat = emoji(&prepared(&mut open(false)));
    assert_eq!(flat.aux1[2] & IMAGE_LEVELS, 0);
}

#[test]
fn patches_draw_what_a_fresh_core_does() {
    let mut doc = open(true);
    let mut list = doc.current().unwrap().display_list.clone();
    let mut core = prepared(&mut doc);
    let (mut replay, mut atlas) = (Replay::default(), AtlasReplay::default());
    atlas.apply(&core);
    replay.apply(&mut core, "first");
    let [over, lifted, soft, group, masked, cut] =
        ["over", "lifted", "soft", "group", "masked", "cut"].map(|id| doc.element_by_id(id).unwrap());
    let text = doc.tree().children(doc.element_by_id("p").unwrap()).next().unwrap();
    type Step = (&'static str, Box<dyn Fn(&mut Document)>);
    let steps: Vec<Step> = vec![
        ("recolored", Box::new(move |d| _ = d.set_class(over, "on", true))),
        ("lifted", Box::new(move |d| _ = d.set_class(lifted, "up", true))),
        ("other text", Box::new(move |d| _ = d.set_text(text, "Up 😀⚫"))),
        ("in a filter", Box::new(move |d| _ = d.set_class(soft, "on", true))),
        ("a group's fade", Box::new(move |d| _ = d.set_class(group, "on", true))),
        ("a group lifted", Box::new(move |d| _ = d.set_class(group, "up", true))),
        ("in a mask", Box::new(move |d| _ = d.set_class(masked, "on", true))),
        ("a clip path", Box::new(move |d| _ = d.set_class(cut, "on", true))),
        ("back on a page", Box::new(|d| _ = d.set_in_world(false))),
        ("in the world again", Box::new(|d| _ = d.set_in_world(true))),
    ];
    for (name, change) in steps {
        change(&mut doc);
        match doc.update(VIEW) {
            Damage::Paint(ranges) => {
                list.patch_scaled(&doc.current().unwrap().display_list, &ranges, 1.0);
                core.patch(&list, &ranges, doc.engine_mut());
            }
            Damage::Splice(edit) => {
                list.splice_scaled(&doc.current().unwrap().display_list, &edit, 1.0);
                core.splice(&list, &edit, doc.engine_mut());
            }
            Damage::Full => {
                list = doc.current().unwrap().display_list.clone();
                core.prepare(&list, doc.engine_mut());
            }
            Damage::None => panic!("{name}: nothing changed"),
        }
        assert_eq!(core.in_world(), doc.in_world(), "{name}");
        atlas.apply(&core);
        replay.apply(&mut core, name);
        let (mut fresh, mut fresh_atlas) = (RenderCore::new(8192), AtlasReplay::default());
        fresh.prepare(&list, doc.engine_mut());
        fresh_atlas.apply(&fresh);
        // Not `assert_eq`, which would print every texel.
        assert!(
            drawn_with(&core, Some(&atlas)) == drawn_with(&fresh, Some(&fresh_atlas)),
            "{name}: not what a fresh core draws"
        );
        assert_eq!(shrinks(&core), shrinks(&fresh), "{name}");
    }
}
