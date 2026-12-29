//! A new page's letters drawn ahead of the build, on several threads, are what drawing each as it's come to gives: the
//! same masks and distance fields, in the same places, with room for them all or not.

use super::*;
use crate::jobs::{Pool, Scoped};
use crate::render::atlas::trim;

/// A page of labels in many sizes, a long text, shadows, slanted, stroked and turned text, and text too big for masks.
fn page() -> Document {
    let mut html = String::from(
        "<style>body { margin: 0; font: 15px sans-serif } p { margin: 2px } .s { text-shadow: 1px 2px 3px #000 }
         .i { font-style: italic } .o { -webkit-text-stroke: 1px red } .t { transform: rotate(8deg) scale(1.5) }
         .b { font-size: 70px }</style><body>",
    );
    for i in 0..40 {
        let class = ["", "s", "i", "o", "t", "b"][i % 6];
        html += &format!(
            "<p class='{class}' style='font-size:{}px'>Label {i}: Quartz {}</p>",
            if class == "b" { 70 } else { 9 + i % 13 },
            char::from(b'a' + (i % 26) as u8),
        );
    }
    html +=
        "<p>Sphinx of black quartz, judge my vow; pack my box with five dozen liquor jugs! 0123456789 (THE QUICK BROWN
             FOX) [jumps] {over} the lazy dog &amp; back.</p></body>";
    let mut doc = Document::from_html("letters.html", &html);
    doc.update(VIEW);
    doc
}

const VIEW: Viewport = Viewport {
    width: 500.0,
    height: 900.0,
    auto_height: false,
};

/// What `core` draws `doc`'s page from.
fn drawn(core: &mut RenderCore, doc: &mut Document) -> (Vec<u8>, Vec<u8>, bool) {
    let list = doc.current().unwrap().display_list.clone();
    core.prepare(&list, doc.engine_mut());
    let mut atlas = AtlasReplay::default();
    atlas.apply(core);
    let out = (
        bytemuck::cast_slice(&core.cpu_hot).to_vec(),
        atlas.texels,
        core.left_out(),
    );
    core.clear_writes();
    out
}

#[test]
fn letters_drawn_ahead_are_those_drawn_one_by_one() {
    let mut doc = page();
    // With all the atlas it may have, and with too little for the page.
    for budget in [ATLAS_BUDGET, 256 * 256] {
        let mut plain = RenderCore::new(8192);
        plain.set_atlas_budget(budget);
        plain.atlas.letters.off = true;
        let whole = drawn(&mut plain, &mut doc);
        assert_eq!(plain.atlas.letters.ahead, 0);
        let fields = |core: &RenderCore| {
            let texels = |f: &FieldImage| f.image.as_ref().map(|i| i.pixels(0).to_vec());
            let all = core.atlas.fields.iter();
            let mut all: Vec<_> = all.map(|(k, f)| (*k, (f.x, f.y, f.em.to_bits()), texels(f))).collect();
            all.sort_by_key(|f| f.0);
            all
        };
        let one_by_one = fields(&plain);
        assert!(one_by_one.len() > 20, "{} fields", one_by_one.len());
        for pool in [Pool::serial(), Pool::new(Scoped(4))] {
            let threads = pool.threads();
            let mut core = RenderCore::new(8192);
            core.set_atlas_budget(budget);
            core.set_jobs(pool);
            let ahead = drawn(&mut core, &mut doc);
            assert!(
                core.atlas.letters.ahead > 100,
                "{threads}: {}",
                core.atlas.letters.ahead
            );
            assert!(
                fields(&core) == one_by_one,
                "{threads} threads, {budget} bytes: the letters' fields"
            );
            assert_eq!(whole.2, ahead.2, "{threads} threads, {budget} bytes: what's left out");
            assert!(
                whole.0 == ahead.0,
                "{threads} threads, {budget} bytes: the letters' places"
            );
            assert!(
                whole.1 == ahead.1,
                "{threads} threads, {budget} bytes: the letters' masks"
            );
        }
    }
}

#[test]
fn a_page_drawn_again_draws_no_letter_ahead() {
    let mut doc = page();
    let mut core = RenderCore::new(8192);
    drawn(&mut core, &mut doc);
    let once = (core.atlas.letters.ahead, core.atlas.letters.fields_ahead);
    assert!(once.1 > 20, "{} fields", once.1);
    drawn(&mut core, &mut doc);
    assert_eq!((core.atlas.letters.ahead, core.atlas.letters.fields_ahead), once);
}

#[test]
fn a_mask_is_trimmed_to_its_ink_in_place() {
    let mask = |w: usize, h: usize, cov: &[f32]| GlyphMask {
        x: -2,
        y: 5,
        w,
        h,
        cov: cov.to_vec(),
    };
    // A texel under half of 1/255 draws nothing.
    let mut m = mask(
        4,
        4,
        &[
            0.0, 0.001, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        ],
    );
    trim(&mut m);
    assert_eq!(
        (m.x, m.y, m.w, m.h, &m.cov[..]),
        (-1, 6, 2, 2, &[0.0, 0.5, 1.0, 0.0][..])
    );
    // One with ink to its edges, and one with none, stay as they are.
    for cov in [[1.0, 0.0, 0.0, 1.0], [0.0; 4]] {
        let mut m = mask(2, 2, &cov);
        trim(&mut m);
        assert_eq!(m, mask(2, 2, &cov));
    }
}
