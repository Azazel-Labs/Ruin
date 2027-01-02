//! Pictures' textures: icons share the image atlas, bigger pictures have one each, let go of once nothing draws them.
use super::*;

const VIEWPORT: Viewport = Viewport {
    width: 1000.0,
    height: 800.0,
    auto_height: false,
};

/// Brings `core` and `list` up to `doc`, and returns what the core did.
fn follow(core: &mut RenderCore, list: &mut DisplayList, doc: &mut Document) -> RenderPath {
    match doc.update(VIEWPORT) {
        Damage::None => return RenderPath::None,
        Damage::Paint(ranges) => {
            list.patch_scaled(&doc.current().unwrap().display_list, &ranges, 1.0);
            core.patch(list, &ranges, doc.engine_mut());
        }
        Damage::Splice(edit) => {
            list.splice_scaled(&doc.current().unwrap().display_list, &edit, 1.0);
            core.splice(list, &edit, doc.engine_mut());
        }
        Damage::Full => {
            *list = doc.current().unwrap().display_list.clone();
            core.prepare(list, doc.engine_mut());
        }
    }
    core.last_update().path
}

/// The sizes of the textures `core` draws from or keeps, smallest first.
fn textures(core: &RenderCore) -> Vec<(u32, u32)> {
    let mut sizes: Vec<_> = core.textures().map(|t| (t.width, t.height)).collect();
    sizes.sort_unstable();
    sizes
}

/// Checks that `core`, with what `atlas` was sent, draws what a fresh one does.
fn check_fresh(core: &RenderCore, atlas: &AtlasReplay, list: &DisplayList, doc: &mut Document, step: &str) {
    let (mut fresh, mut fresh_atlas) = (RenderCore::new(8192), AtlasReplay::default());
    fresh.prepare(list, doc.engine_mut());
    fresh_atlas.apply(&fresh);
    assert!(
        drawn_with(core, Some(atlas)) == drawn_with(&fresh, Some(&fresh_atlas)),
        "{step} isn't what a fresh core draws"
    );
}

#[test]
fn a_picture_has_a_texture_of_the_size_it_is_drawn_from_and_an_icon_none() {
    let html = "<style>body { margin: 0 } img { display: block }</style>
        <img src='photo' style='width: 500px; height: 375px'><img src='photo' style='width: 480px; height: 360px'>
        <img src='icon' style='width: 32px; height: 32px'>";
    let mut doc = Document::from_html("photo.html", html);
    doc.set_image("photo", solid(2000, 1500, [200, 30, 30]));
    doc.set_image("icon", solid(64, 64, [30, 160, 30]));
    let (mut core, mut list) = (RenderCore::new(8192), DisplayList::default());
    follow(&mut core, &mut list, &mut doc);
    // Both draws of the photo are from one level, so from one texture.
    assert_eq!(textures(&core), [(500, 375)]);
    let writes: Vec<_> = core.texture_writes().map(|w| (w.level, w.bytes().len())).collect();
    assert_eq!(writes, [(2, 500 * 375 * 4)]);
    assert_eq!(core.image_writes().count(), 1, "the icon is in the image atlas");
    // They draw together, and the icon with them: the image atlas is bound beside the photo.
    let id = core.textures().next().unwrap().id;
    let items: Vec<_> = core.whole_draw_items(0).collect();
    assert!(
        matches!(&items[..], [PassItem::Textured(t, r)] if *t == id && r.len() >= 3),
        "{items:?}"
    );
}

#[test]
fn a_texture_goes_with_its_picture_and_a_few_stay_while_their_pictures_do() {
    let mut doc = Document::from_html(
        "goes.html",
        "<style>body { margin: 0 } img { display: block }</style><p>Words</p><div id='box'></div><p>More</p>",
    );
    let holder = doc.element_by_id("box").unwrap();
    let (a, b) = (solid(300, 200, [200, 30, 30]), solid(320, 200, [30, 30, 200]));
    doc.set_image("a", a.clone());
    doc.set_image("b", b);
    let (mut core, mut list) = (RenderCore::new(8192), DisplayList::default());
    let mut atlas = AtlasReplay::default();
    follow(&mut core, &mut list, &mut doc);
    assert_eq!(textures(&core), []);
    let shown = doc.insert_html(holder, None, "<img src='a'><img src='b'>").unwrap();
    follow(&mut core, &mut list, &mut doc);
    atlas.apply(&core);
    core.clear_writes();
    assert_eq!(textures(&core), [(300, 200), (320, 200)]);
    check_fresh(&core, &atlas, &list, &mut doc, "shown");
    // Taken off the page, they stay: their pictures are still loaded, and small beside the budget.
    for img in shown {
        doc.remove(img).unwrap();
    }
    follow(&mut core, &mut list, &mut doc);
    atlas.apply(&core);
    core.clear_writes();
    assert_eq!((textures(&core).len(), core.image_stats().spare), (2, 2));
    // Shown again, one isn't sent again.
    let again = doc.insert_html(holder, None, "<img src='a'>").unwrap();
    follow(&mut core, &mut list, &mut doc);
    assert_eq!(core.texture_writes().count(), 0);
    atlas.apply(&core);
    core.clear_writes();
    check_fresh(&core, &atlas, &list, &mut doc, "shown again");
    // Once nothing has them loaded, they go at the next change.
    doc.remove(again[0]).unwrap();
    doc.remove_image("a");
    doc.remove_image("b");
    drop(a);
    follow(&mut core, &mut list, &mut doc);
    list = doc.frame(VIEWPORT).display_list.clone();
    core.prepare(&list, doc.engine_mut());
    atlas.apply(&core);
    assert_eq!(textures(&core), []);
    assert_eq!(core.image_stats().bytes, 0);
}

/// Each frame of an animated picture is another texture, in place of the last: however long it plays, they don't add up, and
/// only what draws it is sent again.
#[test]
fn an_animated_picture_keeps_no_more_than_a_frame_or_two() {
    let gif = include_bytes!("../../../../ruin-paint/tests/image/fixtures/animated.gif");
    let html = "<style>body { margin: 0 } img { width: 300px } div { height: 90px; background: url(a.gif) }</style>
        <p>Words</p><img src='a.gif'><div></div>";
    let mut doc = Document::from_html("film.html", html);
    doc.load_image("a.gif", gif).unwrap();
    let (mut core, mut list) = (RenderCore::new(8192), DisplayList::default());
    let mut atlas = AtlasReplay::default();
    follow(&mut core, &mut list, &mut doc);
    atlas.apply(&core);
    core.clear_writes();
    let mut played = 0;
    for step in 0..60 {
        let Some(next) = doc.next_frame_at() else { break };
        doc.set_time(next);
        let path = follow(&mut core, &mut list, &mut doc);
        assert_ne!(path, RenderPath::None, "frame {step} changes nothing");
        atlas.apply(&core);
        let (kept, bytes) = (textures(&core).len(), core.image_stats().bytes);
        assert!(kept <= 2, "{kept} textures, {bytes} bytes at frame {step}");
        check_fresh(&core, &atlas, &list, &mut doc, "a frame");
        core.clear_writes();
        played += 1;
    }
    assert!(played > 1);
}

/// How big the levels `core` draws its pictures from are, in the order it draws them.
fn drawn_from(core: &RenderCore) -> Vec<u32> {
    let drawn = core.cpu_hot.iter().filter(|h| h.kind & KIND == IMAGE);
    drawn
        .map(|h| core.cpu_colds[h.more as usize].aux1[1] & 0xffff)
        .collect()
}

/// Only the transform's record changes while an animation runs, so a picture that grows from nothing has the level it
/// needs at its biggest from the start: not its last, a flat square of its average color.
#[test]
fn a_picture_that_pops_in_is_drawn_from_the_level_it_is_shown_at() {
    let html = "<style>body { margin: 0 } img { display: block; width: 256px; height: 256px }
        #a { animation: in 1s linear both, out 1s linear 9s forwards }
        #b { animation: big 1s linear infinite }
        @keyframes in { from { transform: scale(0) } } @keyframes out { to { opacity: 0 } }
        @keyframes big { to { transform: scale(4) } }</style>
        <img id='a' src='photo'><img id='b' src='photo'><img src='photo'>";
    let mut doc = Document::from_html("pops.html", html);
    doc.set_image("photo", solid(1024, 1024, [200, 30, 30]));
    let (mut core, mut list) = (RenderCore::new(8192), DisplayList::default());
    follow(&mut core, &mut list, &mut doc);
    assert_eq!(drawn_from(&core), [256, 1024, 256]);
}

/// A page scaled by its own code each frame, from nothing: patches rewrite the transform alone while its pictures' levels
/// suit it, and build them again when they don't.
#[test]
fn a_picture_scaled_by_patches_changes_level_as_a_fresh_core_does() {
    let html = "<style>body { margin: 0 } img { display: block; width: 256px; height: 256px }
        .pix { image-rendering: pixelated }</style>
        <div id='box' style='transform: scale(0)'><img src='photo'><img class='pix' src='photo'><img class='pix' src='tiny'></div>";
    let mut doc = Document::from_html("zoom.html", html);
    doc.set_image("photo", solid(1024, 1024, [200, 30, 30]));
    doc.set_image("tiny", solid(16, 16, [30, 160, 30]));
    let holder = doc.element_by_id("box").unwrap();
    let (mut core, mut list, mut patched) = (RenderCore::new(8192), DisplayList::default(), 0);
    follow(&mut core, &mut list, &mut doc);
    for step in 0..60 {
        let scale = if step < 40 {
            step as f32 * 0.13
        } else {
            (60 - step) as f32 * 0.26
        };
        doc.set_attr(holder, "style", Some(&format!("transform: scale({scale})")));
        patched += usize::from(follow(&mut core, &mut list, &mut doc) == RenderPath::Patch);
        let mut fresh = RenderCore::new(8192);
        fresh.prepare(&list, doc.engine_mut());
        if scale > 0.0 {
            assert_eq!(drawn_from(&core), drawn_from(&fresh), "at {scale}");
        }
    }
    assert!(patched > 10, "{patched} patched");
}

#[test]
fn spare_textures_take_a_sixteenth_of_the_budget_at_most() {
    let mut doc = Document::from_html("spare.html", "<style>body { margin: 0 }</style><img id='i' src='0'>");
    let img = doc.element_by_id("i").unwrap();
    // 160 KB each, and room for three of them.
    for i in 0..8 {
        doc.set_image(&i.to_string(), solid(200, 200, [i * 20, 0, 0]));
    }
    let (mut core, mut list) = (RenderCore::new(8192), DisplayList::default());
    core.set_image_budget(16 * 500_000);
    let mut atlas = AtlasReplay::default();
    for i in 0..8 {
        doc.set_attr(img, "src", Some(&i.to_string()));
        follow(&mut core, &mut list, &mut doc);
        atlas.apply(&core);
        core.clear_writes();
        let stats = core.image_stats();
        assert_eq!(
            (stats.textures, stats.spare),
            (i.min(3) + 1, i.min(3)),
            "{i}: {stats:?}"
        );
        check_fresh(&core, &atlas, &list, &mut doc, "another picture");
    }
}

#[test]
fn a_hosts_texture_is_swapped_and_taken_away_without_a_build() {
    let mut doc = Document::from_html(
        "host.html",
        "<style>body { margin: 0 } img { display: block; width: 200px; height: 100px; border-radius: 9px }</style>
        <p>Words</p><img src='view'><img src='photo'><p id='p'>More</p>",
    );
    doc.set_image("view", Arc::new(Image::external(400, 200, 7).unwrap()));
    doc.set_image("photo", solid(400, 200, [200, 30, 30]));
    let (mut core, mut list) = (RenderCore::new(8192), DisplayList::default());
    let mut atlas = AtlasReplay::default();
    follow(&mut core, &mut list, &mut doc);
    atlas.apply(&core);
    core.clear_writes();
    // The host's at its own size, whatever it's drawn at.
    let host = core.textures().find(|t| t.key == Some(7)).unwrap();
    assert_eq!((host.width, host.height), (400, 200));
    assert_eq!(core.image_stats().textures, 1, "the host's isn't counted");
    let id = host.id;
    // Another image of the same texture: the same id, to fill again, and no instance changes.
    doc.set_image("view", Arc::new(Image::external(400, 200, 7).unwrap()));
    assert_eq!(follow(&mut core, &mut list, &mut doc), RenderPath::Patch);
    assert_eq!(core.texture_writes().map(|w| w.id).collect::<Vec<_>>(), [id]);
    atlas.apply(&core);
    core.clear_writes();
    // Another texture, and then a picture in its place.
    for (step, image) in [
        ("another texture", Arc::new(Image::external(400, 200, 8).unwrap())),
        ("a picture", solid(400, 200, [30, 30, 200])),
        ("a texture again", Arc::new(Image::external(400, 200, 7).unwrap())),
    ] {
        doc.set_image("view", image);
        assert_eq!(follow(&mut core, &mut list, &mut doc), RenderPath::Patch, "{step}");
        atlas.apply(&core);
        core.clear_writes();
        check_fresh(&core, &atlas, &list, &mut doc, step);
        let hosts = core.textures().filter(|t| t.key.is_some()).count();
        assert_eq!(
            hosts,
            usize::from(step != "a picture"),
            "{step}: a host's texture isn't kept"
        );
    }
}

#[test]
fn the_image_atlas_keeps_a_level_once_and_lets_unused_pages_go_at_its_limit() {
    // Two pages square at its limit: four pages.
    let mut images = ImageAtlas::new(512);
    assert_eq!(images.size(), 512);
    let (a, b) = (solid(200, 200, [255, 0, 0]), solid(200, 200, [0, 255, 0]));
    images.begin();
    let at = images.slot(&a, 0).unwrap();
    assert_eq!(images.slot(&a, 0), Ok(at), "one slot an image level");
    assert_eq!(images.pending.len(), 1, "copied once");
    assert_ne!(images.slot(&a, 1), Ok(at), "another level, another slot");
    images.slot(&b, 0).unwrap();
    let big = solid(256, 256, [0, 0, 255]);
    images.slot(&big, 0).unwrap();
    // Full: a patch can't make room, and a full build lets go only what it hasn't drawn.
    let c = solid(200, 200, [9, 9, 9]);
    assert_eq!(images.slot(&c, 0), Err(()));
    assert!(!images.evict(), "only a full build lets pages go");
    images.begin();
    images.may_evict = true;
    images.slot(&a, 0).unwrap();
    assert!(images.evict());
    assert!(images.slot(&c, 0).is_ok());
    assert!(images.slots.contains_key(&(a.id(), 0)), "drawn this build, kept");
    assert!(images.stats().evicted_pages >= 1);
    // What went isn't copied.
    assert!(
        images
            .pending
            .iter()
            .all(|p| images.slots.contains_key(&(p.image.id(), p.level)))
    );
}

#[test]
fn images_through_one_core_on_a_small_budget_draw_what_fresh_cores_do() {
    let html = r#"<html><head><style>
        body { margin: 0; background: white }
        img { margin: 4px }
        .round { width: 90px; height: 60px; object-fit: cover; border-radius: 12px }
        .pix { width: 64px; image-rendering: pixelated }
        .tilt { width: 40px; transform: rotate(20deg) }
        #h { background: #eee }
        #h:hover { background: #ddf }
    </style></head><body>
        <div id="h">hover</div>
        <img id="a" src="a.png"><img src="a.png" class="round"><img src="b.png" class="pix">
        <img src="b.png" class="tilt"><img id="big" src="big.png" style="width: 100px">
    </body></html>"#;
    let viewport = Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    };
    let mut doc = Document::from_html("images.html", html);
    doc.set_image("a.png", solid(40, 30, [200, 30, 30]));
    doc.set_image("b.png", solid(16, 16, [30, 30, 200]));
    // Too big for the image atlas: it has a texture of its own.
    doc.set_image("big.png", solid(600, 300, [30, 160, 30]));
    doc.update(viewport);
    let mut core = RenderCore::new(8192);
    // Half of it for the image atlas: two pages square.
    core.set_image_budget(2 * 512 * 512 * 4);
    let (mut replay, mut atlas) = (Replay::default(), AtlasReplay::default());
    let a = doc.element_by_id("a").unwrap();
    let h = doc.element_by_id("h").unwrap();
    let mut list = doc.current().unwrap().display_list.clone();
    core.prepare(&list, doc.engine_mut());
    type Step = (&'static str, Box<dyn Fn(&mut Document)>);
    let steps: Vec<Step> = vec![
        ("first", Box::new(|_| {})),
        ("hover", Box::new(move |d| _ = d.set_hovered(User::FIRST, Some(h)))),
        ("src", Box::new(move |d| _ = d.set_attr(a, "src", Some("c.png")))),
        (
            "loaded",
            Box::new(|d| _ = d.set_image("c.png", solid(120, 90, [200, 200, 30]))),
        ),
        ("leave", Box::new(move |d| _ = d.set_hovered(User::FIRST, None))),
        ("back", Box::new(move |d| _ = d.set_attr(a, "src", Some("a.png")))),
        ("gone", Box::new(|d| d.remove_image("b.png"))),
    ];
    let mut patched = 0;
    for (name, change) in steps {
        change(&mut doc);
        match doc.update(viewport) {
            Damage::None => {}
            Damage::Paint(ranges) => {
                list.patch_scaled(&doc.current().unwrap().display_list, &ranges, 1.0);
                patched += usize::from(core.patch(&list, &ranges, doc.engine_mut()));
            }
            Damage::Splice(edit) => {
                list.splice_scaled(&doc.current().unwrap().display_list, &edit, 1.0);
                core.splice(&list, &edit, doc.engine_mut());
            }
            Damage::Full => {
                list = doc.current().unwrap().display_list.clone();
                core.prepare(&list, doc.engine_mut());
            }
        }
        atlas.apply(&core);
        replay.apply(&mut core, name);
        let mut fresh = RenderCore::new(8192);
        fresh.set_image_budget(2 * 512 * 512 * 4);
        let mut fresh_atlas = AtlasReplay::default();
        fresh.prepare(&list, doc.engine_mut());
        fresh_atlas.apply(&fresh);
        let drawn = drawn_with(&core, Some(&atlas));
        assert!(
            drawn == drawn_with(&fresh, Some(&fresh_atlas)),
            "{name}: {:?}",
            core.image_atlas_stats()
        );
        let images = (0..core.cpu_hot.len())
            .filter(|&i| core.cpu_hot[i].kind & KIND == IMAGE)
            .count();
        assert!(images >= 3, "{name}: {images} images drawn");
    }
    assert!(patched >= 2, "{patched} patched");
    assert!(core.image_atlas_stats().size <= 512);
}

/// More pictures than the budget has room for, as a tall phone's gallery has: every one is drawn, the big ones softer,
/// the small ones as sharp as ever. A page with fewer has them all sharp again.
#[test]
fn pictures_that_do_not_all_fit_are_smaller_rather_than_left_out() {
    let viewport = Viewport {
        width: 2000.0,
        height: 1000.0,
        auto_height: false,
    };
    let mut doc = Document::from_html(
        "gallery.html",
        "<style>body { margin: 0 } img { float: left }</style><div id='most'></div><img src='small.png'><img src='0.png'>",
    );
    let most = doc.element_by_id("most").unwrap();
    let rest: String = (1..9).map(|i| format!("<img src='{i}.png'>")).collect();
    let rest = doc.insert_html(most, None, &rest).unwrap();
    for i in 0..9 {
        doc.set_image(&format!("{i}.png"), solid(300, 300, [20 * i, 90, 200]));
    }
    doc.set_image("small.png", solid(20, 20, [30, 160, 30]));
    let mut core = RenderCore::new(8192);
    core.set_image_budget(2 << 20);
    let sizes = |core: &RenderCore| {
        let drawn = core.cpu_hot.iter().filter(|h| h.kind & KIND == IMAGE);
        let mut sizes: Vec<_> = drawn
            .map(|h| core.cpu_colds[h.more as usize].aux1[1] & 0xffff)
            .collect();
        sizes.sort_unstable();
        sizes
    };
    for _ in 0..2 {
        doc.update(viewport);
        let list = doc.current().unwrap().display_list.clone();
        core.prepare(&list, doc.engine_mut());
        assert!(!core.left_out());
        assert_eq!(sizes(&core), [20, 150, 150, 150, 150, 150, 150, 150, 150, 150]);
        let stats = core.image_stats();
        assert!(stats.bytes + stats.atlas_bytes <= stats.budget, "{stats:?}");
    }
    for img in rest {
        doc.remove(img).unwrap();
    }
    doc.update(viewport);
    let list = doc.current().unwrap().display_list.clone();
    core.prepare(&list, doc.engine_mut());
    assert!(!core.left_out());
    assert_eq!(sizes(&core), [20, 300]);
}
