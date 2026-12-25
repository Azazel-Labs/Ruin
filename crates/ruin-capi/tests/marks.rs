//! Text found, highlighted, marked and followed to through C.
#![allow(unsafe_code)]

use ruin_capi::{controls::*, document::*, ffi::*, marks::*};

const NOTHING: RuinTextRange = RuinTextRange {
    start: 0,
    start_at: 0,
    end: 0,
    end_at: 0,
};

/// How many pixels of the drawn page are `color`.
unsafe fn count(doc: *mut RuinDocument, color: [u8; 3]) -> usize {
    // SAFETY: the caller has a live document; the image is read before it's freed, once.
    unsafe {
        ruin_document_update(doc, 400, 200, 2.0);
        let mut image = RuinImage {
            width: 0,
            height: 0,
            pixels: std::ptr::null_mut(),
            len: 0,
        };
        assert_eq!(ruin_document_render_cpu(doc, &mut image), RUIN_OK);
        let pixels = std::slice::from_raw_parts(image.pixels, image.len);
        let n = pixels.as_chunks::<4>().0.iter().filter(|p| p[..3] == color).count();
        ruin_image_free(&mut image);
        n
    }
}

#[test]
fn text_is_found_highlighted_and_marked() {
    // SAFETY: every pointer lives through its call, and the document is freed once, after use.
    unsafe {
        let html = c"<style>body { margin: 0 } ::highlight(hit) { background: #00ff00 } ::spelling-error { background: #0000ff }\
                     </style><p>A needle, a <b>nee</b>dle and a pin</p>";
        let doc = ruin_document_from_html(html.as_ptr(), RUIN_NUL);
        ruin_document_update(doc, 400, 200, 2.0);
        let mut n = 0;
        let find = |out: *mut RuinTextRange, cap, n: &mut usize| {
            ruin_document_find_text(doc, c"NEEDLE".as_ptr(), RUIN_NUL, out, cap, n)
        };
        assert_eq!(find(std::ptr::null_mut(), 0, &mut n), RUIN_OK);
        assert_eq!(n, 2);
        let mut found = [NOTHING; 3];
        assert_eq!(find(found.as_mut_ptr(), 1, &mut n), RUIN_OK);
        assert_eq!((n, found[1]), (2, NOTHING));
        assert_eq!(find(found.as_mut_ptr(), 3, &mut n), RUIN_OK);
        assert_eq!((found[0].start_at, found[0].end_at, found[2]), (2, 8, NOTHING));
        assert_ne!(found[1].start, found[1].end);

        let hit =
            |ranges: *const RuinTextRange, n| ruin_document_highlight(doc, c"hit".as_ptr(), RUIN_NUL, 0, ranges, n);
        assert_eq!(count(doc, [0, 255, 0]), 0);
        assert!(hit(found.as_ptr(), 1));
        let one = count(doc, [0, 255, 0]);
        assert!(one > 0);
        assert!(!hit(found.as_ptr(), 1));
        assert!(hit(found.as_ptr(), 2));
        assert!(count(doc, [0, 255, 0]) > one);
        assert!(hit(std::ptr::null(), 0));
        assert_eq!(count(doc, [0, 255, 0]), 0);

        assert!(ruin_document_mark_text(doc, RUIN_MARK_MISSPELLED, found.as_ptr(), 1));
        assert!(count(doc, [0, 0, 255]) > 0);
        // What isn't a range, a mark or a node says so.
        assert!(!ruin_document_mark_text(doc, 9, found.as_ptr(), 1));
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert!(!hit(std::ptr::null(), 1));
        assert_eq!(ruin_last_status(), RUIN_ERROR_NULL);
        let gone = RuinTextRange {
            start: 0xffff_ffff,
            ..found[0]
        };
        assert!(!hit(&gone, 1));
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        ruin_document_free(doc);
    }
}

#[test]
fn a_fragment_is_followed_and_found_text_scrolled_to() {
    // SAFETY: every pointer lives through its call, and the document is freed once, after use.
    unsafe {
        let html = c"<style>body { margin: 0 } #box { height: 60px; overflow: auto } p { margin: 0; height: 100px }\
                     </style><div id='box'><p>First</p><p id='two'>Second part</p></div>";
        let doc = ruin_document_from_html(html.as_ptr(), RUIN_NUL);
        ruin_document_update(doc, 400, 200, 2.0);
        let mut at = RuinRect::default();
        let follow =
            |f: &std::ffi::CStr, at: &mut RuinRect| ruin_document_follow_fragment(doc, f.as_ptr(), RUIN_NUL, at);
        assert!(follow(c"two", &mut at));
        assert_eq!(
            ruin_document_target(doc),
            ruin_document_element(doc, c"two".as_ptr(), RUIN_NUL)
        );
        // Scrolled to the top of its box, in target pixels.
        assert_eq!((at.y, at.height), (0.0, 200.0));
        assert!(!follow(c"three", &mut at));
        assert_eq!(ruin_document_target(doc), RUIN_NO_NODE);
        assert!(follow(c":~:text=first", &mut at));
        assert_eq!(at.y, 0.0);

        let mut r = NOTHING;
        ruin_document_find_text(doc, c"part".as_ptr(), RUIN_NUL, &mut r, 1, std::ptr::null_mut());
        assert!(ruin_document_scroll_text_into_view(doc, &r, &mut at));
        assert!(at.x > 0.0 && at.y >= 0.0 && at.y + at.height <= 120.0, "{at:?}");
        ruin_document_free(doc);
    }
}
