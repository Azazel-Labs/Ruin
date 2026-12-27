//! `ruin_core_runs`: a pass's instances cut into runs, each with the fragment function to draw it with.
#![cfg(feature = "gpu")]
#![allow(unsafe_code)]
use std::collections::BTreeSet;

use ruin_capi::{document::*, ffi::*, records::*, render::*};

/// The runs of instances `first` to `end`, or `None` for an error.
unsafe fn runs(core: *mut RuinCore, first: u32, end: u32) -> Option<Vec<RuinRun>> {
    let mut count = usize::MAX;
    // SAFETY: the caller promises `core` is live, and the array is copied before the next call.
    unsafe {
        let runs = ruin_core_runs(core, first, end, &mut count);
        if runs.is_null() {
            assert_eq!(count, 0);
            return None;
        }
        Some(std::slice::from_raw_parts(runs, count).to_vec())
    }
}

#[test]
fn runs_cover_every_item_and_name_each_shader() {
    let html = c"<style>body{margin:0;background:#123} div,svg{position:absolute;width:60px;height:40px} div{background:#def} \
        #big{width:390px;height:180px} #blur{top:200px;filter:blur(3px)} #edge{top:200px;left:100px;border:2px solid red;box-shadow:0 0 4px red} \
        #cut{top:300px;width:80px;height:60px;transform:rotate(5deg) scale(1.1);clip-path:path('M0 0L80 0Q60 30 40 60Z')} \
        #cut div{height:30px} #cut div+div{top:30px;filter:blur(12px)} \
        svg{top:300px;left:200px;transform:scale(1.5)}</style>\
        <body><div id='big'></div><div id='blur'></div><div id='edge'></div><div id='cut'><div></div><div></div></div>\
        <svg><path d='M2 2C40 2 40 38 2 38Z' fill='red'/></svg></body>";
    // SAFETY: the handles are live until freed.
    unsafe {
        let doc = ruin_document_from_html(html.as_ptr(), RUIN_NUL);
        assert_ne!(ruin_document_update(doc, 400, 400, 1.0), RUIN_DAMAGE_ERROR);
        let core = ruin_core_new(4096);
        assert_eq!(ruin_core_update(core, doc), RUIN_OK);
        let mut seen = BTreeSet::new();
        for p in 0..ruin_core_pass_count(core) {
            let mut count = 0;
            let items = ruin_core_pass_items(core, p, &mut count);
            let items = std::slice::from_raw_parts(items, count).to_vec();
            for item in items
                .iter()
                .filter(|i| matches!(i.kind, RUIN_ITEM_INSTANCES | RUIN_ITEM_LAYER))
            {
                let runs = runs(core, item.first, item.end).expect("runs");
                assert_eq!(runs.first().map(|r| r.first), Some(item.first), "{runs:?}");
                assert_eq!(runs.last().map(|r| r.end), Some(item.end), "{runs:?}");
                assert!(runs.iter().all(|r| r.first < r.end), "{runs:?}");
                assert!(runs.windows(2).all(|w| w[0].end == w[1].first), "{runs:?}");
                seen.extend(runs.iter().map(|r| r.shading));
            }
        }
        for (shading, what) in [
            (RUIN_SHADING_PLAIN, "the canvas and the big box"),
            (RUIN_SHADING_PAGE, "the border and its shadow"),
            (RUIN_SHADING_PATH, "the svg's path"),
            (RUIN_SHADING_FILTER, "the blur"),
            (RUIN_SHADING_CLIPPED, "the box in a curved clip path"),
            (RUIN_SHADING_CLIPPED_FILTER, "the blur in one"),
        ] {
            assert!(seen.contains(&shading), "{what} should draw with {shading}: {seen:?}");
        }

        let n = ruin_core_instance_count(core);
        assert_eq!(runs(core, n, n), Some(Vec::new()), "none of them");
        assert_eq!(runs(core, 0, n + 1), None, "past the last");
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(runs(core, 1, 0), None, "backwards");
        ruin_core_free(core);
        ruin_document_free(doc);
    }
}
