//! Native list numbering and layout are available through ordinary C markup and mutations.
#![allow(unsafe_code)]
use sprig_capi::{document::*, ffi::*};
use std::ffi::CString;

fn page(class: &str, start: &str) -> CString {
    CString::new(format!(
        r#"<style>
@counter-style tally{{system:extends upper-roman;prefix:'[';suffix:'] '}}
.named{{list-style:tally inside}}
.arabic{{list-style:arabic-indic inside}}.ethiopic{{list-style:ethiopic-numeric inside}}
.arrow{{list-style:disclosure-closed inside}}
body{{margin:0;padding:32px;font-size:16px;line-height:24px}}ol{{margin:0;padding-left:40px}}
li::marker{{font-size:24px}}.symbols{{list-style:symbols(numeric "0" "1") inside}}.fixed{{list-style:symbols(fixed "X") outside}}.images{{list-style:inside linear-gradient(red,blue)}}.inside{{list-style-position:inside}}.rtl{{direction:rtl;padding-right:40px}}
</style><body><ol id="list" reversed start="{start}" class="{class}"><li>First</li><li value="3">Three</li><li>Two</li></ol></body>"#
    ))
    .unwrap()
}

unsafe fn pixels(doc: *mut SprigDocument) -> Vec<u8> {
    // SAFETY: the caller retains this live document; output pixels are copied before their allocation is freed.
    unsafe {
        sprig_document_update(doc, 320, 160, 1.0);
        assert_eq!(sprig_document_diagnostics(doc).len, 0);
        let mut image = SprigImage {
            width: 0,
            height: 0,
            pixels: std::ptr::null_mut(),
            len: 0,
        };
        assert_eq!(sprig_document_render_cpu(doc, &mut image), SPRIG_OK);
        let result = std::slice::from_raw_parts(image.pixels, image.len).to_vec();
        sprig_image_free(&mut image);
        result
    }
}

#[test]
fn c_list_edits_render_like_fresh_markup() {
    // SAFETY: strings remain live across each call and every document/image allocation is freed exactly once.
    unsafe {
        let html = page("", "10");
        let doc = sprig_document_from_html(html.as_ptr(), SPRIG_NUL);
        assert!(!doc.is_null());
        let list = sprig_document_element(doc, c"list".as_ptr(), SPRIG_NUL);
        let mut previous = None;
        for (class, start) in [
            ("", "10"),
            ("inside", "40"),
            ("rtl", "-3"),
            ("images", "8"),
            ("symbols", "-3"),
            ("fixed", "8"),
            ("named", "7"),
            ("arabic", "15"),
            ("ethiopic", "100"),
            ("arrow", "7"),
            ("arrow rtl", "7"),
            ("", "8"),
        ] {
            for (name, value) in [(c"class", class), (c"start", start)] {
                let value = CString::new(value).unwrap();
                assert_eq!(
                    sprig_document_set_attr(doc, list, name.as_ptr(), SPRIG_NUL, value.as_ptr(), SPRIG_NUL),
                    SPRIG_OK
                );
            }
            let html = page(class, start);
            let fresh = sprig_document_from_html(html.as_ptr(), SPRIG_NUL);
            assert!(!fresh.is_null());
            let actual = pixels(doc);
            assert_eq!(actual, pixels(fresh));
            if let Some(old) = previous {
                assert_ne!(actual, old);
            }
            previous = Some(actual);
            sprig_document_free(fresh);
        }
        sprig_document_free(doc);
    }
}

#[test]
fn c_marker_animation_events_identify_the_list_item_and_marker() {
    use sprig_capi::events::*;
    let html = r#"<style>li::marker{animation:mark 2s linear infinite}
@keyframes mark{to{color:red}}.gone::marker{content:none}</style><ol><li id="item">Row</li></ol>"#;
    // SAFETY: all input/output buffers live through each call; the document is freed exactly once.
    unsafe {
        let doc = sprig_document_from_html(html.as_ptr().cast(), html.len());
        assert!(!doc.is_null());
        sprig_document_set_event_log(doc, true);
        sprig_document_update(doc, 200, 120, 1.);
        let owner = sprig_document_element(doc, c"item".as_ptr(), SPRIG_NUL);
        assert_eq!(sprig_document_animation_event_count(doc), 1);
        let mut event = std::mem::zeroed::<SprigAnimationEvent>();
        assert!(sprig_document_animation_event(doc, 0, &mut event));
        assert_eq!(
            (event.node, event.pseudo, event.kind),
            (owner, SPRIG_PSEUDO_MARKER, SPRIG_ANIMATION_START)
        );
        sprig_document_set_time(doc, 0.5);
        sprig_document_set_attr(doc, owner, c"class".as_ptr(), SPRIG_NUL, c"gone".as_ptr(), SPRIG_NUL);
        sprig_document_update(doc, 200, 120, 1.);
        assert_eq!(sprig_document_animation_event_count(doc), 1);
        assert!(sprig_document_animation_event(doc, 0, &mut event));
        assert_eq!(
            (event.node, event.pseudo, event.kind),
            (owner, SPRIG_PSEUDO_MARKER, SPRIG_ANIMATION_CANCEL)
        );
        assert_eq!(event.elapsed, 0.5);
        sprig_document_free(doc);
    }
}

#[test]
fn c_nested_marker_events_keep_the_authored_owner_after_removal() {
    use sprig_capi::events::*;
    for (pseudo, kind) in [
        ("before", SPRIG_PSEUDO_BEFORE_MARKER),
        ("after", SPRIG_PSEUDO_AFTER_MARKER),
    ] {
        let html = CString::new(format!(
            r#"<style>
#item::{pseudo}{{content:'Generated';display:list-item}}
#item::{pseudo}::marker{{animation:mark 2s linear infinite}}
@keyframes mark{{to{{color:red}}}}#item.gone::{pseudo}{{content:none}}
</style><div id="item">Row</div>"#
        ))
        .unwrap();
        // SAFETY: input strings and output storage live through calls; each document is freed once.
        unsafe {
            let doc = sprig_document_from_html(html.as_ptr(), SPRIG_NUL);
            assert!(!doc.is_null());
            sprig_document_set_event_log(doc, true);
            sprig_document_update(doc, 200, 120, 1.);
            let owner = sprig_document_element(doc, c"item".as_ptr(), SPRIG_NUL);
            let mut event = std::mem::zeroed::<SprigAnimationEvent>();
            assert_eq!(sprig_document_animation_event_count(doc), 1);
            assert!(sprig_document_animation_event(doc, 0, &mut event));
            assert_eq!(
                (event.node, event.pseudo, event.kind),
                (owner, kind, SPRIG_ANIMATION_START)
            );
            sprig_document_set_time(doc, 0.5);
            sprig_document_set_attr(doc, owner, c"class".as_ptr(), SPRIG_NUL, c"gone".as_ptr(), SPRIG_NUL);
            sprig_document_update(doc, 200, 120, 1.);
            assert_eq!(sprig_document_animation_event_count(doc), 1);
            assert!(sprig_document_animation_event(doc, 0, &mut event));
            assert_eq!(
                (event.node, event.pseudo, event.kind),
                (owner, kind, SPRIG_ANIMATION_CANCEL)
            );
            assert_eq!(event.elapsed, 0.5);
            assert_eq!(sprig_document_diagnostics(doc).len, 0);
            sprig_document_free(doc);
        }
    }
}
