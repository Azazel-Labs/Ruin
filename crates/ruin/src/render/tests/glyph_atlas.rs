//! The glyph and path atlas lets pages go when it's full: the least recently used, an animation's, and never a
//! slot of a table it kept from before it was emptied. A page whose shapes would fill it keeps its text.

use super::*;

#[test]
fn a_clip_scale_lives_only_as_long_as_its_slot() {
    use crate::paint::{ClipPart, ExactShape};
    let clip = |x| ClipPath {
        parts: Arc::from([ClipPart::exact(
            ExactShape::Ellipse {
                center: [x, 10.0],
                radii: [9.0, 8.0],
            },
            vector::FillRule::NonZero,
        )]),
        transform: vector::IDENTITY,
    };
    let mut atlas = Atlas::sized(512, 8192, 1024 * 1024);
    atlas.begin();
    let kept = clip(15.0);
    atlas.clip_shrink = 3;
    let (stable, scale) = atlas.clip(&kept, [0; 2]).unwrap().unwrap();
    assert_eq!(scale, 3);
    for _ in 0..2 {
        atlas.allocate(255, 255, false).unwrap();
    }
    atlas.stable_paths = false;
    atlas.clip_shrink = 2;
    atlas.allocate(255, 255, true).unwrap();
    assert!(atlas.clip(&clip(20.0), [0; 2]).is_err());
    assert_eq!(atlas.shrunk.len(), 1);
    for i in 0..8 {
        atlas.begin();
        assert!(atlas.evict(std::iter::empty()));
        assert_eq!(atlas.shrunk.len(), 1);
        let (slot, scale) = atlas.clip(&kept, [0; 2]).unwrap().unwrap();
        assert_eq!((slot.uv, scale), (stable.uv, 3));
        atlas.stable_paths = false;
        let moving = clip(20.0 + i as f32);
        assert_eq!(atlas.clip(&moving, [0; 2]).unwrap().unwrap().1, 2);
        assert_eq!(atlas.shrunk.len(), 2);
    }
}

#[test]
fn freeing_a_block_stops_at_neighboring_blocks_and_layer_edges() {
    use crate::render::atlas::{Class, Packer};
    let mut p = Packer::new(1024);
    p.add_layer();
    let mut heads = Vec::new();
    for _ in 0..8 {
        let (x, y) = p.allocate(500, 500, Class::Stable).unwrap();
        heads.push(p.page_at(x, y));
    }
    assert_eq!(p.used_pages(), 32);
    p.gone.resize(32, false);
    for (i, &head) in heads.iter().enumerate().rev() {
        p.gone.fill(false);
        assert_eq!(p.free_page(head + 5), 4);
        assert_eq!(p.used_pages(), i * 4);
        for (j, &gone) in p.gone.iter().enumerate() {
            assert_eq!(gone, [head, head + 1, head + 4, head + 5].contains(&j));
        }
    }
}

#[test]
fn a_full_atlas_lets_its_least_recently_used_pages_go() {
    let uv = |(u, v): (u32, u32)| u | v << 16;
    // Four pages, at its limit; a mask a page big fills one (with its texel of padding).
    let mut atlas = Atlas::sized(512, 8192, 512 * 512);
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
    let mut atlas = Atlas::sized(4096, 8192, 4096 * 4096);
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
    atlas.budget = 2048 * 2048;
    atlas.resize(2048);
    atlas.begin();
    while atlas.allocate(255, 255, false).is_some() {}
    atlas.begin();
    assert!(atlas.evict(std::iter::empty()));
}

#[test]
fn below_its_limit_the_atlas_lets_only_an_animations_pages_go() {
    let mut atlas = Atlas::sized(512, 8192, 1024 * 1024);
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
    // With all the atlas it may have, and with a megabyte and a quarter of one.
    for (budget, squeezed) in [(ATLAS_BUDGET, false), (1 << 20, true), (1 << 18, true)] {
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

#[test]
fn a_layer_more_moves_nothing_and_a_mask_bigger_than_one_starts_it_again() {
    let mut atlas = Atlas::sized(512, 8192, 1024 * 1024);
    atlas.start_build();
    atlas.begin();
    let mut corners = Vec::new();
    let mut fill = |atlas: &mut Atlas| {
        while let Some(at) = atlas.allocate(255, 255, false) {
            assert!(!corners.contains(&at), "{at:?} given twice");
            corners.push(at);
        }
        corners.len()
    };
    assert_eq!(fill(&mut atlas), 4);
    for layers in 2..=4 {
        assert!(atlas.add_layer());
        assert_eq!((atlas.layers(), atlas.size(), atlas.clears), (layers, 512, 0));
        assert_eq!(fill(&mut atlas), 4 * layers as usize);
    }
    assert!(!atlas.add_layer(), "its budget holds four");
    // Each corner is where its page is, whatever its layer.
    assert_eq!(corners[4], (0, ATLAS_LAYER_ROWS));
    assert_eq!(corners[15], (256, 3 * ATLAS_LAYER_ROWS + 256));
    for (page, &(u, v)) in corners.iter().enumerate() {
        assert_eq!(atlas.packer.page_at(u + 255, v + 255), page);
    }
    // A mask of six pages, with free pages enough in two layers but in neither alone, isn't split between them.
    atlas.begin();
    assert!(atlas.evict(corners[..14].iter().map(|&(u, v)| u | v << 16)));
    assert_eq!(atlas.stats().used_pages, 14);
    assert_eq!(atlas.allocate(700, 300, false), None);
    assert!(atlas.grow(), "it needs a bigger layer");
    assert_eq!((atlas.layers(), atlas.size(), atlas.clears), (1, 1024, 1));
    assert_eq!(atlas.allocate(700, 300, false), Some((0, 0)));
}

#[test]
fn a_page_that_needs_more_than_the_usual_atlas_grows_it_and_a_smaller_one_after_gives_it_back() {
    // Of its own masks a page may need any number of layers: it gets them, whole, with nothing left out or squeezed, and
    // draws what a fresh core does. Then a page that needs little, for a while: it goes back. Six shapes, each in a
    // clip of its own whose mask takes a few pages, and text, in an atlas of small layers that usually has four.
    let outline = |k: u32| {
        let ring: Vec<String> = (0..90)
            .map(|i| {
                let a = i as f32 * std::f32::consts::TAU / 90.0;
                let r = 110.0 + ((i * 7 + k * 13) % 11) as f32;
                format!("{:.1} {:.1}", 125.0 + r * a.cos(), 125.0 + r * a.sin())
            })
            .collect();
        format!("M{}Z", ring.join("L"))
    };
    let mut html = String::from(
        r#"<html><body style="margin:0"><div style="width:250px;height:250px">
           <svg width="250" height="250" viewBox="0 0 250 250"><defs>"#,
    );
    for k in 0..6 {
        html += &format!(r#"<clipPath id="c{k}"><path d="{}"/></clipPath>"#, outline(k + 100));
    }
    html += "</defs>";
    for k in 0..6 {
        html += &format!(
            r##"<g clip-path="url(#c{k})"><path d="{}" fill="#4{k:x}6"/></g>"##,
            outline(k)
        );
    }
    html += "</svg></div><p style='font-size:13px'>The quick brown fox jumps over the lazy dog.</p></body></html>";
    let mut doc = Document::from_html("outlines.html", &html);
    doc.update(Viewport {
        width: 400.0,
        height: 400.0,
        auto_height: false,
    });
    let core_of = || {
        let mut core = RenderCore::new(8192);
        core.atlas = Atlas::sized(512, 8192, 1 << 24);
        core.atlas.usual = 1 << 20;
        core
    };
    let mut core = core_of();
    let (mut replay, mut atlas) = (Replay::default(), AtlasReplay::default());
    let mut layers = Vec::new();
    let mut draw = |core: &mut RenderCore, scale: f32, frame: u32| {
        let name = format!("@{scale}x, frame {frame}");
        let list = doc.current().unwrap().display_list.scaled(scale);
        core.prepare(&list, doc.engine_mut());
        atlas.apply(core);
        replay.apply(core, &name);
        let stats = core.atlas_stats();
        assert!(!core.left_out() && core.squeeze == 0, "{name}: {stats:?}");
        let mut fresh = core_of();
        let mut fresh_atlas = AtlasReplay::default();
        fresh.prepare(&list, doc.engine_mut());
        fresh_atlas.apply(&fresh);
        fresh.clear_writes();
        assert!(
            drawn_with(core, Some(&atlas)) == drawn_with(&fresh, Some(&fresh_atlas)),
            "{name} isn't what a fresh core draws: {stats:?}"
        );
        (stats, fresh.atlas_stats())
    };
    for scale in [1.0, 1.9, 1.95, 2.0] {
        // What the frames before drew goes before it takes more than this frame needs.
        let (stats, alone) = draw(&mut core, scale, 0);
        assert!(stats.layers <= alone.layers.max(4) + 1, "{stats:?}, alone {alone:?}");
        layers.push(stats.layers);
    }
    let stats = core.atlas_stats();
    assert!(stats.layers > 4 && stats.size == 512, "{layers:?}: {stats:?}");
    assert_eq!(stats.clears, 0, "growing empties nothing: {stats:?}");
    for frame in 0..ATLAS_IDLE {
        assert!(core.atlas_stats().layers > 4, "frame {frame}");
        draw(&mut core, 0.3, frame);
    }
    let stats = core.atlas_stats();
    assert_eq!((stats.layers, stats.clears), (1, 1), "{stats:?}");
    draw(&mut core, 0.3, ATLAS_IDLE);
}
