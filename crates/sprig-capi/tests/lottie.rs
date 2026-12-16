//! Lottie animations through C: loaded from JSON a host read, and each element played on its own.
#![allow(unsafe_code)]
use sprig_capi::{document::*, ffi::*, lottie::*};

/// A 10 fps, 10 frame animation of a square sliding across, with a marker on its second half.
const SLIDE: &std::ffi::CStr = cr#"{"v":"5.7.0","fr":10,"ip":0,"op":10,"w":100,"h":100,
    "markers":[{"cm":"end","tm":5,"dr":5}],"layers":[{"ty":4,"ind":1,"ip":0,"op":10,"st":0,"ks":{},"shapes":[
    {"ty":"rc","p":{"a":1,"k":[{"t":0,"s":[10,50]},{"t":10,"s":[90,50]}]},"s":{"a":0,"k":[20,20]},"r":{"a":0,"k":0}},
    {"ty":"fl","c":{"a":0,"k":[1,0,0,1]},"o":{"a":0,"k":100}}]}]}"#;

#[test]
fn c_lottie_loads_and_plays_each_element() {
    // SAFETY: the document, literals and node handles stay live for each call.
    unsafe {
        let html = c"<lottie id='a' src='slide.json' width='100' height='100'></lottie><p id='p'>text</p>";
        let d = sprig_document_from_html(html.as_ptr(), SPRIG_NUL);
        assert!(!d.is_null());
        let (a, p) = (
            sprig_document_element(d, c"a".as_ptr(), SPRIG_NUL),
            sprig_document_element(d, c"p".as_ptr(), SPRIG_NUL),
        );
        // Nothing plays until it's loaded; what isn't Lottie fails to load.
        assert!(sprig_document_lottie_frame(d, a).is_nan());
        assert_eq!(sprig_document_lottie_pause(d, a), SPRIG_ERROR_STATE);
        let src = c"slide.json";
        assert_eq!(
            sprig_document_load_animation(d, src.as_ptr(), SPRIG_NUL, c"{}".as_ptr(), SPRIG_NUL),
            SPRIG_ERROR_FORMAT
        );
        assert_eq!(
            sprig_document_load_animation(d, src.as_ptr(), SPRIG_NUL, SLIDE.as_ptr(), SPRIG_NUL),
            SPRIG_OK
        );
        sprig_document_update(d, 200, 200, 1.0);
        let near = |f: f32, want: f32| (f - want).abs() < 1e-3;
        assert_eq!(sprig_document_set_time(d, 0.3), SPRIG_OK);
        assert!(near(sprig_document_lottie_frame(d, a), 3.0));
        assert_eq!(sprig_document_lottie_pause(d, a), SPRIG_OK);
        sprig_document_set_time(d, 0.6);
        assert!(near(sprig_document_lottie_frame(d, a), 3.0));
        assert!(!sprig_document_is_animating(d));
        assert_eq!(sprig_document_lottie_set_speed(d, a, 2.0), SPRIG_OK);
        assert_eq!(sprig_document_lottie_play(d, a), SPRIG_OK);
        sprig_document_set_time(d, 0.7);
        assert!(near(sprig_document_lottie_frame(d, a), 5.0));
        assert_eq!(sprig_document_lottie_seek(d, a, 1.0), SPRIG_OK);
        assert!(near(sprig_document_lottie_frame(d, a), 1.0));
        assert_eq!(sprig_document_lottie_play_segment(d, a, 2.0, 4.0), SPRIG_OK);
        assert!(near(sprig_document_lottie_frame(d, a), 2.0));
        assert_eq!(
            sprig_document_lottie_play_marker(d, a, c"end".as_ptr(), SPRIG_NUL),
            SPRIG_OK
        );
        assert!(near(sprig_document_lottie_frame(d, a), 5.0));
        assert_eq!(
            sprig_document_lottie_play_marker(d, a, c"none".as_ptr(), SPRIG_NUL),
            SPRIG_ERROR_STATE
        );
        assert_eq!(sprig_document_lottie_play_all(d, a), SPRIG_OK);
        assert!(near(sprig_document_lottie_frame(d, a), 0.0));
        assert_eq!(sprig_document_lottie_play(d, p), SPRIG_ERROR_STATE);
        assert_eq!(sprig_document_lottie_play(d, SPRIG_NO_NODE), SPRIG_ERROR_RANGE);
        sprig_document_free(d);
    }
}
