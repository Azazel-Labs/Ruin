//! The glyph and path atlas lets pages go when it's full: the least recently used, an animation's, and never a
//! slot of a table it kept from before it was emptied. A page whose shapes would fill it keeps its text.

use super::*;

#[test]
fn a_full_atlas_lets_its_least_recently_used_pages_go() {
    let uv = |(u, v): (u32, u32)| u | v << 16;
    // Four pages, at its limit; a mask a page big fills one (with its texel of padding).
    let mut atlas = Atlas::sized(512, 8192, 512);
    let mut corners = Vec::new();
    for _ in 0..4 {
        atlas.begin();
        corners.push(atlas.allocate(255, 255, false).unwrap());
    }
    atlas.begin();
    assert_eq!(atlas.allocate(255, 255, false), None, "full");
    // This build drew from the oldest page, so of the others the least recently used goes: a quarter of them.
    let epoch = atlas.epoch;
    assert!(atlas.evict([uv(corners[0])].into_iter()));
    assert_ne!(atlas.epoch, epoch, "what found a slot in the page looks it up again");
    assert_eq!(atlas.allocate(255, 255, false), Some(corners[1]));
    assert_eq!(atlas.stats().evicted_pages, 1);
    // A mask four pages big: every page but the one in use this build may go, but they're no block.
    assert_eq!(atlas.allocate(300, 300, false), None);
    assert!(atlas.evict([uv(corners[1])].into_iter()));
    assert_eq!(atlas.allocate(300, 300, false), None);
    // Next build, nothing drawn yet: they all go, for one block.
    atlas.begin();
    assert!(atlas.evict(std::iter::empty()));
    assert_eq!(atlas.allocate(300, 300, false), Some((0, 0)));
    // Its pages go together.
    atlas.begin();
    assert_eq!(atlas.allocate(10, 10, false), None);
    assert!(atlas.evict(std::iter::empty()));
    assert_eq!(atlas.stats().used_pages, 0);
}

#[test]
fn a_full_atlas_shrunk_for_a_new_page_ignores_the_glyph_tables_it_kept() {
    // Grown to 16 pages a row, a face's table holds a glyph far down it.
    let mut atlas = Atlas::sized(4096, 8192, 4096);
    atlas.begin();
    let face = atlas.face(FontId::from_bits(0), 12.0, [0.0; 3]);
    let far = AtlasSlot {
        uv: 512 | (11 * 256) << 16,
        x: 0.0,
        y: 0.0,
        w: 8.0,
        h: 8.0,
    };
    atlas.dense[face].push(Some(Box::new([Some(Some(far)); DENSE * 4])));
    // A new page starts it again at 8 pages a row, keeping the table for a face to come; full, it lets pages go.
    atlas.limit = 2048;
    atlas.resize(2048);
    atlas.begin();
    while atlas.allocate(255, 255, false).is_some() {}
    atlas.begin();
    assert!(atlas.evict(std::iter::empty()));
}

#[test]
fn below_its_limit_the_atlas_lets_only_an_animations_pages_go() {
    let mut atlas = Atlas::sized(512, 8192, 1024);
    atlas.begin();
    for _ in 0..3 {
        atlas.allocate(255, 255, false).unwrap();
    }
    // A patch's new paths go on pages of their own.
    atlas.stable_paths = false;
    let churn = atlas.allocate(10, 10, true).unwrap();
    atlas.paths.insert((8, [0; 4], [0; 2], 0), None);
    atlas.paths.insert(
        (7, [0; 4], [0; 2], 0),
        Some(AtlasSlot {
            uv: churn.0 | churn.1 << 16,
            x: 0.0,
            y: 0.0,
            w: 10.0,
            h: 10.0,
        }),
    );
    atlas.begin();
    atlas.stable_paths = true;
    assert_eq!(atlas.allocate(255, 255, false), None);
    assert!(atlas.evict(std::iter::empty()), "the animation's page goes");
    assert_eq!(
        atlas.paths.len(),
        1,
        "and its masks with it, but not a path with nothing to draw"
    );
    assert!(atlas.allocate(255, 255, false).is_some());
    atlas.begin();
    assert_eq!(atlas.allocate(255, 255, false), None);
    assert!(!atlas.evict(std::iter::empty()), "glyphs stay: it grows instead");
}

#[test]
fn text_after_shapes_that_would_fill_the_atlas_is_drawn() {
    // A map's countries, each of its own outline and with a picture clipped to it, in a transform that shrinks them, as
    // a map on a phone is, then text: 0.215.0 gave the countries' masks the whole atlas and left the text out.
    let mut html = String::from(
        r#"<html><body style="margin:0"><div style="transform:scale(0.2);transform-origin:0 0;width:900px;height:900px">
           <svg width="900" height="900" viewBox="0 0 900 900"><defs>"#,
    );
    let outline = |k: usize| {
        let ring: Vec<String> = (0..90)
            .map(|i| {
                let a = i as f32 * std::f32::consts::TAU / 90.0;
                let r = 400.0 + ((i * 7 + k * 13) % 11) as f32 * 4.0;
                format!("{:.1} {:.1}", 450.0 + r * a.cos(), 450.0 + r * a.sin())
            })
            .collect();
        format!("M{}Z", ring.join("L"))
    };
    for k in 0..6 {
        html += &format!(r#"<clipPath id="c{k}"><path d="{}"/></clipPath>"#, outline(k + 100));
    }
    html += "</defs>";
    for k in 0..24 {
        html += &format!(
            r##"<g clip-path="url(#c{})"><path d="{}" fill="#4{:x}6"/></g>"##,
            k % 6,
            outline(k),
            k % 16
        );
    }
    html += "</svg></div><p style='font-size:13px'>The quick brown fox jumps over the lazy dog, 0123456789.</p></body></html>";
    let mut doc = Document::from_html("countries.html", &html);
    doc.update(Viewport {
        width: 400.0,
        height: 700.0,
        auto_height: false,
    });
    let glyphs = |core: &RenderCore| core.cpu_hot.iter().filter(|h| h.kind & KIND == BARE_GLYPH).count();
    let letters = "Thequickbrownfoxjumpsoverthelazydog,0123456789.".len();
    let list = doc.current().unwrap().display_list.scaled(1.1);
    // With all the atlas it may have, and with a sixteenth and a 64th of it.
    for (budget, squeezed) in [
        (ATLAS_BUDGET, false),
        (ATLAS_BUDGET / 16, true),
        (ATLAS_BUDGET / 64, true),
    ] {
        let mut core = RenderCore::new(8192);
        core.set_atlas_budget(budget);
        for _ in 0..2 {
            core.prepare(&list, doc.engine_mut());
            assert!(!core.left_out(), "{budget}: {:?}", core.atlas_stats());
            assert_eq!(core.squeeze > 0, squeezed, "{budget}: {}", core.squeeze);
            assert!(glyphs(&core) >= letters, "{budget}: {} glyphs", glyphs(&core));
        }
        // Another page has the whole atlas again.
        let mut plain = Document::from_html("plain.html", "<html><body><p>Plain words</p></body></html>");
        plain.update(Viewport {
            width: 400.0,
            height: 700.0,
            auto_height: false,
        });
        core.forget_glyphs();
        core.prepare(&plain.current().unwrap().display_list.scaled(1.1), plain.engine_mut());
        assert_eq!(core.squeeze, 0);
    }
}
