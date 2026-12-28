//! A C-style custom effect: CSS inputs, animation, CPU/GPU data, lifetime and callback failures.
#![cfg(feature = "gpu")]
#![allow(unsafe_code)]
use ruin_capi::ffi::{RUIN_CHANGE_FAILED, RUIN_CHANGED, ruin_last_status};
use ruin_capi::{document::*, effect_shapes::*, effects::*, ffi::*, records::*, render::*};
use std::ffi::{CStr, c_void};
use std::ptr;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

#[derive(Default)]
struct Audit {
    paints: AtomicUsize,
    releases: AtomicUsize,
    bad_inputs: AtomicUsize,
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

unsafe extern "C" fn reach(_: *const RuinEffectValue, _: usize, _: *mut c_void) -> f32 {
    8.0
}
unsafe extern "C" fn paint(fx: *mut RuinFx, frame: *const RuinEffectFrame, data: *mut c_void) -> RuinStatus {
    // SAFETY: registration owns State and supplies the frame/builder for the duration of this call.
    unsafe {
        let state = &*data.cast::<State>();
        let f = &*frame;
        let inputs = std::slice::from_raw_parts(f.inputs, f.input_count);
        state.audit.paints.fetch_add(1, Ordering::Relaxed);
        if inputs.len() != 3 || inputs[0].number != 2.0 || inputs[1].number != 6.0 || inputs[2].color != 0xff332211 {
            state.audit.bad_inputs.fetch_add(1, Ordering::Relaxed);
            return RUIN_ERROR_RANGE;
        }
        let center = RuinFxPoint {
            x: f.rect.x + 15.0 + f.time as f32 * inputs[0].number,
            y: f.rect.y + 12.0,
        };
        let paint = RuinFxPaint {
            color: inputs[2].color,
            ..Default::default()
        };
        // A deliberate invalid shape must be caught even if the host ignores the status and returns OK.
        let radius = if state.fail { f32::NAN } else { inputs[1].number };
        ruin_fx_disc(fx, center, radius, paint);
        RUIN_OK
    }
}
unsafe extern "C" fn release(data: *mut c_void) {
    // SAFETY: this is the one final release of the Box transferred to registration.
    let state = unsafe { Box::from_raw(data.cast::<State>()) };
    state.audit.releases.fetch_add(1, Ordering::Relaxed);
}
const PAGE: &CStr = c"<body style='margin:0'><div style='width:80px;height:40px;effect:custom;--custom-speed:2;--custom-radius:6px;--custom-color:#112233'></div><div style='width:80px;height:40px;effect:custom;--custom-speed:2;--custom-radius:6px;--custom-color:#112233'></div></body>";

#[test]
fn typed_inputs_reach_c_callbacks_and_validate_kinds() {
    // SAFETY: strings and callback data live through their calls; the document is used exclusively.
    unsafe {
        let doc = ruin_document_from_html(
            c"<div id='x' style='width:80px;height:40px;effect:custom'></div>".as_ptr(),
            RUIN_NUL,
        );
        let audit = Arc::new(Audit::default());
        assert_eq!(register(doc, audit.clone(), false), RUIN_OK);
        let node = ruin_document_element(doc, c"x".as_ptr(), RUIN_NUL);
        for (param, kind, value) in [
            (c"speed", RUIN_EFFECT_NUMBER, RuinEffectValue { number: 2.0, color: 0 }),
            (c"radius", RUIN_EFFECT_LENGTH, RuinEffectValue { number: 6.0, color: 0 }),
            (
                c"color",
                RUIN_EFFECT_COLOR,
                RuinEffectValue {
                    number: 0.0,
                    color: 0xff332211,
                },
            ),
        ] {
            assert_eq!(
                ruin_document_set_effect_input(doc, node, s(c"custom"), s(param), kind, value),
                RUIN_CHANGED
            );
        }
        assert_eq!(
            ruin_document_set_effect_input(
                doc,
                node,
                s(c"custom"),
                s(c"radius"),
                RUIN_EFFECT_NUMBER,
                RuinEffectValue { number: 10.0, color: 0 }
            ),
            RUIN_CHANGE_FAILED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(
            ruin_document_set_effect_input(
                doc,
                node,
                s(c"custom"),
                s(c"speed"),
                RUIN_EFFECT_NUMBER,
                RuinEffectValue {
                    number: f32::INFINITY,
                    color: 0
                }
            ),
            RUIN_CHANGE_FAILED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_ne!(ruin_document_update(doc, 100, 60, 1.0), RUIN_DAMAGE_ERROR);
        let mut image = RuinImage {
            width: 0,
            height: 0,
            pixels: ptr::null_mut(),
            len: 0,
        };
        assert_eq!(ruin_document_render_cpu_over(doc, 0xff000000, &mut image), RUIN_OK);
        assert!(audit.paints.load(Ordering::Relaxed) > 0);
        assert_eq!(audit.bad_inputs.load(Ordering::Relaxed), 0);
        assert_eq!(
            ruin_document_clear_effect_input(doc, node, s(c"custom"), s(c"speed")),
            RUIN_OK
        );
        assert_eq!(
            ruin_document_clear_effect_input(doc, node, s(c"custom"), s(c"missing")),
            RUIN_ERROR_RANGE
        );
        ruin_image_free(&mut image);
        ruin_document_free(doc);
        assert_eq!(audit.releases.load(Ordering::Relaxed), 1);
    }
}

unsafe extern "C" fn additive(fx: *mut RuinFx, _: *const RuinEffectFrame, _: *mut c_void) -> RuinStatus {
    // SAFETY: the host lends this builder during the paint callback.
    unsafe {
        ruin_fx_disc(
            fx,
            RuinFxPoint { x: 10.0, y: 10.0 },
            4.0,
            RuinFxPaint {
                color: 0x80224466,
                additive: true,
                ..Default::default()
            },
        )
    }
}

#[test]
fn cpu_backdrop_is_composed_before_additive_light() {
    // SAFETY: all borrowed strings and outputs live through their calls; no callback retains anything.
    unsafe {
        let doc = ruin_document_from_html(
            c"<body style='margin:0'><div style='width:20px;height:20px;effect:light'></div></body>".as_ptr(),
            RUIN_NUL,
        );
        assert_eq!(
            ruin_document_register_effect(
                doc,
                s(c"light"),
                ptr::null(),
                0,
                Some(reach),
                Some(additive),
                None,
                ptr::null_mut()
            ),
            RUIN_OK
        );
        assert_ne!(ruin_document_update(doc, 20, 20, 1.0), RUIN_DAMAGE_ERROR);
        let mut image = RuinImage {
            width: 0,
            height: 0,
            pixels: ptr::null_mut(),
            len: 0,
        };
        assert_eq!(ruin_document_render_cpu_over(doc, 0xff100000, &mut image), RUIN_OK);
        let bytes = std::slice::from_raw_parts(image.pixels, image.len);
        assert_eq!(&bytes[..4], &[0, 0, 16, 255]);
        let center = (10 * 20 + 10) * 4;
        assert_eq!(&bytes[center..center + 4], &[51, 34, 33, 255]);
        ruin_image_free(&mut image);
        ruin_document_free(doc);
    }
}

unsafe fn register(doc: *mut RuinDocument, audit: Arc<Audit>, fail: bool) -> RuinStatus {
    let params = [
        RuinEffectParam {
            name: s(c"speed"),
            kind: RUIN_EFFECT_NUMBER,
            default_value: RuinEffectValue { number: 1.0, color: 0 },
        },
        RuinEffectParam {
            name: s(c"radius"),
            kind: RUIN_EFFECT_LENGTH,
            default_value: RuinEffectValue { number: 3.0, color: 0 },
        },
        RuinEffectParam {
            name: s(c"color"),
            kind: RUIN_EFFECT_COLOR,
            default_value: RuinEffectValue {
                number: 0.0,
                color: 0xffffffff,
            },
        },
    ];
    let data = Box::into_raw(Box::new(State { audit, fail })).cast();
    // SAFETY: the document is live, definitions last through registration, callbacks own thread-safe State.
    unsafe {
        ruin_document_register_effect(
            doc,
            s(c"custom"),
            params.as_ptr(),
            params.len(),
            Some(reach),
            Some(paint),
            Some(release),
            data,
        )
    }
}

unsafe fn pixels(doc: *mut RuinDocument) -> Vec<u8> {
    let mut image = RuinImage {
        width: 0,
        height: 0,
        pixels: ptr::null_mut(),
        len: 0,
    };
    // SAFETY: live document and writable image, copied before freeing.
    unsafe {
        assert_eq!(ruin_document_render_cpu(doc, &mut image), RUIN_OK);
        let pixels = std::slice::from_raw_parts(image.pixels, image.len).to_vec();
        ruin_image_free(&mut image);
        pixels
    }
}
unsafe fn instances(core: *mut RuinCore) -> u32 {
    let mut total = 0;
    // SAFETY: live prepared core; each returned list is consumed before the next call reuses it.
    unsafe {
        for p in 0..ruin_core_pass_count(core) {
            let mut count = 0;
            let items = ruin_core_pass_items(core, p, &mut count);
            for i in 0..count {
                let item = *items.add(i);
                if item.kind == RUIN_ITEM_EFFECT {
                    let mut place = RuinEffectPlace::default();
                    assert_eq!(ruin_core_effect_place(core, p, item.index, &mut place), RUIN_OK);
                    if place.visible != 0 {
                        total += place.end - place.first;
                    }
                }
            }
        }
    }
    total
}

#[test]
fn custom_effects_animate_reload_and_release_after_the_last_reference() {
    let audit = Arc::new(Audit::default());
    // SAFETY: all handles are live until freed; callbacks and their shared data satisfy the contract.
    unsafe {
        let old = ruin_document_from_html(PAGE.as_ptr(), RUIN_NUL);
        assert_eq!(register(old, audit.clone(), false), RUIN_OK);
        assert_ne!(ruin_document_update(old, 200, 200, 2.0), RUIN_DAMAGE_ERROR);
        let core = ruin_core_new(1024);
        assert_eq!(ruin_core_update(core, old), RUIN_OK);
        assert_eq!(instances(core), 2);
        let before = pixels(old);
        assert_eq!(ruin_document_set_time(old, 2.0), RUIN_CHANGED);
        assert_ne!(ruin_document_update(old, 200, 200, 2.0), RUIN_DAMAGE_ERROR);
        assert_eq!(ruin_core_update(core, old), RUIN_OK);
        assert_eq!(instances(core), 2);
        assert_ne!(before, pixels(old), "time updates must repaint custom effects");
        let new = ruin_document_from_html(PAGE.as_ptr(), RUIN_NUL);
        assert_eq!(ruin_document_keep_state_from(new, old), RUIN_OK);
        ruin_document_free(old);
        assert_eq!(audit.releases.load(Ordering::Relaxed), 0);
        // Move exclusive use to another thread. Registrations must not tie host callbacks to their creator.
        let address = new as usize;
        std::thread::spawn(move || {
            let doc = address as *mut RuinDocument;
            assert_ne!(ruin_document_update(doc, 200, 200, 2.0), RUIN_DAMAGE_ERROR);
            assert!(pixels(doc).iter().any(|&v| v != 0));
        })
        .join()
        .unwrap();
        assert!(ruin_document_unregister_effect(new, c"custom".as_ptr(), RUIN_NUL));
        assert_ne!(ruin_document_update(new, 200, 200, 2.0), RUIN_DAMAGE_ERROR);
        assert_eq!(ruin_core_update(core, new), RUIN_OK);
        assert_eq!(instances(core), 0);
        ruin_document_free(new);
        ruin_core_free(core);
        assert_eq!(audit.releases.load(Ordering::Relaxed), 1);
        assert_eq!(audit.bad_inputs.load(Ordering::Relaxed), 0);
        assert!(audit.paints.load(Ordering::Relaxed) >= 4);
    }
}

#[test]
fn callback_errors_do_not_cross_c_and_rejected_registration_keeps_host_ownership() {
    let audit = Arc::new(Audit::default());
    // SAFETY: all arguments remain valid; failed registration does not take ownership of data.
    unsafe {
        let doc = ruin_document_from_html(PAGE.as_ptr(), RUIN_NUL);
        let state = Box::into_raw(Box::new(State {
            audit: audit.clone(),
            fail: false,
        }));
        assert_eq!(
            ruin_document_register_effect(
                doc,
                s(c"custom"),
                ptr::null(),
                0,
                None,
                Some(paint),
                Some(release),
                state.cast()
            ),
            RUIN_ERROR_NULL
        );
        assert_eq!(audit.releases.load(Ordering::Relaxed), 0);
        drop(Box::from_raw(state));
        assert_eq!(register(doc, audit.clone(), true), RUIN_OK);
        // Shape generation happens during CPU rendering or core preparation, not layout.
        assert_ne!(ruin_document_update(doc, 200, 200, 1.0), RUIN_DAMAGE_ERROR);
        let core = ruin_core_new(1024);
        assert_eq!(ruin_core_update(core, doc), RUIN_ERROR_PANIC);
        assert_eq!(ruin_core_update(core, doc), RUIN_ERROR_STATE);
        ruin_core_free(core);
        ruin_document_free(doc);
        assert_eq!(audit.releases.load(Ordering::Relaxed), 1);
    }
}

#[test]
fn owned_frames_retain_effect_callbacks_until_render_consumption_finishes() {
    use ruin_capi::frames::*;
    let audit = Arc::new(Audit::default());
    // SAFETY: handles are exclusively owned, and registered callback state uses shared atomics.
    unsafe {
        let doc = ruin_document_from_html(PAGE.as_ptr(), RUIN_NUL);
        assert_eq!(register(doc, audit.clone(), false), RUIN_OK);
        ruin_document_update(doc, 200, 120, 1.0);
        let recorder = ruin_frame_recorder_new();
        let frame = ruin_frame_new();
        assert_eq!(
            ruin_document_record_frame(doc, recorder, frame, RUIN_FRAME_KIND_CHANGES),
            RUIN_OK
        );
        ruin_document_free(doc);
        ruin_frame_recorder_free(recorder);
        assert_eq!(audit.releases.load(Ordering::Relaxed), 0);
        let packet = Box::from_raw(frame);
        let paints = audit.paints.load(Ordering::Relaxed);
        std::thread::spawn(move || {
            let core = ruin_core_new(1024);
            assert_eq!(ruin_core_apply_frame(core, &*packet), RUIN_OK);
            drop(packet);
            assert!(ruin_core_pass_count(core) > 0);
            ruin_core_free(core);
        })
        .join()
        .unwrap();
        assert!(audit.paints.load(Ordering::Relaxed) > paints);
        assert_eq!(audit.bad_inputs.load(Ordering::Relaxed), 0);
        assert_eq!(audit.releases.load(Ordering::Relaxed), 1);
    }
}
