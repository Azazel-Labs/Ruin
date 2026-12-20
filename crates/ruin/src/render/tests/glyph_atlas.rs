//! The glyph and path atlas lets pages go when it's full: the least recently used, an animation's, and never a
//! slot of a table it kept from before it was emptied.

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
