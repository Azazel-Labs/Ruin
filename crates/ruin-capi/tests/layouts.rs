//! A C-style custom layout: CSS inputs for the box and its items, measuring and placing, the radial layout,
//! lifetime and callback failures.
#![allow(unsafe_code)]
use ruin_capi::{document::*, effects::*, ffi::*, layouts::*};
use std::ffi::{CStr, c_void};
use std::ptr;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

#[derive(Default)]
struct Audit {
    calls: AtomicUsize,
    releases: AtomicUsize,
}
struct State {
    audit: Arc<Audit>,
    fail: bool,
}
fn s(s: &CStr) -> RuinStr {
    RuinStr {
        ptr: s.as_ptr(),
        len: RUIN_NUL,
    }
}

/// A row: each item `--step-gap` after the last, and `--step-drop` lower.
unsafe extern "C" fn row(
    items: *mut RuinLayoutItems,
    room: *const RuinLayoutRoom,
    out: *mut RuinExtent,
    data: *mut c_void,
) -> RuinStatus {
    // SAFETY: registration owns State; the items, room and answer are lent for this call.
    unsafe {
        let state = &*data.cast::<State>();
        state.audit.calls.fetch_add(1, Ordering::Relaxed);
        let mut gap = RuinEffectValue::default();
        let status = ruin_layout_items_input(items, 0, &mut gap);
        if status != RUIN_OK {
            return status;
        }
        let (mut x, mut height) = (0.0f32, 0.0f32);
        for i in 0..ruin_layout_items_count(items) {
            let mut drop = RuinEffectValue::default();
            ruin_layout_items_item_input(items, i, 0, &mut drop);
            let mut size = RuinExtent::default();
            ruin_layout_items_measure(items, i, f32::NAN, &mut size);
            ruin_layout_items_place(items, i, x, drop.number, f32::NAN);
            x += size.width + gap.number;
            height = height.max(drop.number + size.height);
        }
        if state.fail {
            // Placing an item that isn't there fails, and the layout with it, whatever the callback returns.
            ruin_layout_items_place(items, 99, 0.0, 0.0, f32::NAN);
        }
        let room = &*room;
        *out = RuinExtent {
            width: if room.width.is_nan() {
                (x - gap.number).max(0.0)
            } else {
                room.width
            },
            height,
        };
        RUIN_OK
    }
}
unsafe extern "C" fn release(data: *mut c_void) {
    // SAFETY: this is the one final release of the Box transferred to registration.
    let state = unsafe { Box::from_raw(data.cast::<State>()) };
    state.audit.releases.fetch_add(1, Ordering::Relaxed);
}

unsafe fn define(doc: *mut RuinDocument, audit: Arc<Audit>, fail: bool) -> RuinStatus {
    let params = [RuinEffectParam {
        name: s(c"gap"),
        kind: RUIN_EFFECT_LENGTH,
        default_value: RuinEffectValue::default(),
    }];
    let item_params = [RuinEffectParam {
        name: s(c"drop"),
        kind: RUIN_EFFECT_LENGTH,
        default_value: RuinEffectValue::default(),
    }];
    let data = Box::into_raw(Box::new(State { audit, fail })).cast();
    // SAFETY: the document is live, definitions last through the call, the callback owns thread-safe State.
    unsafe {
        ruin_document_define_layout(
            doc,
            s(c"step"),
            params.as_ptr(),
            params.len(),
            item_params.as_ptr(),
            item_params.len(),
            Some(row),
            Some(release),
            data,
        )
    }
}

const PAGE: &CStr = c"<body style='margin:0'><div id='r' style='display:layout(step);--step-gap:8px;width:fit-content'><p id='a' style='margin:0;width:30px;height:10px'></p><p id='b' style='margin:0;width:30px;height:10px;--step-drop:5px'></p></div></body>";

unsafe fn rect(doc: *mut RuinDocument, id: &CStr) -> RuinRect {
    let mut r = RuinRect {
        x: 0.0,
        y: 0.0,
        width: 0.0,
        height: 0.0,
    };
    // SAFETY: live document, readable id and a writable rect.
    unsafe {
        let node = ruin_document_element(doc, id.as_ptr(), RUIN_NUL);
        assert_eq!(ruin_document_element_rect(doc, node, &mut r), RUIN_OK);
    }
    r
}

#[test]
fn a_c_layout_reads_its_inputs_and_places_items() {
    // SAFETY: strings and callback data live through their calls; the document is used exclusively.
    unsafe {
        let doc = ruin_document_from_html(PAGE.as_ptr(), RUIN_NUL);
        let audit = Arc::new(Audit::default());
        assert_eq!(define(doc, audit.clone(), false), RUIN_OK);
        assert_ne!(ruin_document_update(doc, 200, 100, 1.0), RUIN_DAMAGE_ERROR);
        assert!(audit.calls.load(Ordering::Relaxed) > 0);
        let (r, b) = (rect(doc, c"r"), rect(doc, c"b"));
        assert_eq!((b.x - r.x, b.y - r.y), (38.0, 5.0));
        assert_eq!((r.width, r.height), (68.0, 15.0));
        // Defining it again releases the first definition's data once nothing lays out with it.
        assert_eq!(define(doc, audit.clone(), false), RUIN_OK);
        assert_ne!(ruin_document_update(doc, 200, 100, 1.0), RUIN_DAMAGE_ERROR);
        assert_eq!(audit.releases.load(Ordering::Relaxed), 1);
        assert!(ruin_document_remove_layout(doc, c"step".as_ptr(), RUIN_NUL));
        assert!(!ruin_document_remove_layout(doc, c"step".as_ptr(), RUIN_NUL));
        ruin_document_free(doc);
        assert_eq!(audit.releases.load(Ordering::Relaxed), 2);
    }
}

#[test]
fn definitions_are_checked() {
    // SAFETY: as above; rejected definitions don't take the data, so it's freed here.
    unsafe {
        let doc = ruin_document_from_html(PAGE.as_ptr(), RUIN_NUL);
        let both = [RuinEffectParam {
            name: s(c"gap"),
            kind: RUIN_EFFECT_LENGTH,
            default_value: RuinEffectValue::default(),
        }];
        // A name used by the layout and an item both.
        let status = ruin_document_define_layout(
            doc,
            s(c"step"),
            both.as_ptr(),
            1,
            both.as_ptr(),
            1,
            Some(row),
            None,
            ptr::null_mut(),
        );
        assert_eq!(status, RUIN_ERROR_RANGE);
        assert_eq!(
            ruin_document_define_layout(
                doc,
                s(c"none"),
                ptr::null(),
                0,
                ptr::null(),
                0,
                Some(row),
                None,
                ptr::null_mut()
            ),
            RUIN_ERROR_RANGE
        );
        assert_eq!(
            ruin_document_define_layout(
                doc,
                s(c"step"),
                ptr::null(),
                0,
                ptr::null(),
                0,
                None,
                None,
                ptr::null_mut()
            ),
            RUIN_ERROR_NULL
        );
        ruin_document_free(doc);
    }
}

#[test]
fn a_failed_call_on_the_items_fails_the_update() {
    // SAFETY: as above.
    unsafe {
        let doc = ruin_document_from_html(PAGE.as_ptr(), RUIN_NUL);
        let audit = Arc::new(Audit::default());
        assert_eq!(define(doc, audit.clone(), true), RUIN_OK);
        assert_eq!(ruin_document_update(doc, 200, 100, 1.0), RUIN_DAMAGE_ERROR);
        ruin_document_free(doc);
        assert_eq!(audit.releases.load(Ordering::Relaxed), 1);
    }
}

#[test]
fn the_radial_layout_sets_items_around_a_circle() {
    // SAFETY: borrowed strings and outputs live through their calls.
    unsafe {
        let doc = ruin_document_from_html(
            c"<body style='margin:0'><div id='w' style='display:layout(wheel);--wheel-radius:50px;width:200px;height:200px'><p id='a' style='margin:0;width:20px;height:20px'></p><p id='b' style='margin:0;width:20px;height:20px'></p></div></body>".as_ptr(),
            RUIN_NUL,
        );
        assert_eq!(
            ruin_document_define_radial_layout(doc, c"wheel".as_ptr(), RUIN_NUL),
            RUIN_OK
        );
        assert_ne!(ruin_document_update(doc, 300, 300, 1.0), RUIN_DAMAGE_ERROR);
        // Two items: one at the top, one at the bottom.
        let (a, b) = (rect(doc, c"a"), rect(doc, c"b"));
        assert!((a.x - 90.0).abs() < 0.01 && (a.y - 40.0).abs() < 0.01, "{a:?}");
        assert!((b.x - 90.0).abs() < 0.01 && (b.y - 140.0).abs() < 0.01, "{b:?}");
        ruin_document_free(doc);
    }
}
