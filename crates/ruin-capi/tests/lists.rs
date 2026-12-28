//! Native list numbering and layout are available through ordinary C markup and mutations.
#![allow(unsafe_code)]
use ruin_capi::ffi::RUIN_CHANGE_FAILED;
use ruin_capi::{document::*, ffi::*};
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

unsafe fn pixels(doc: *mut RuinDocument) -> Vec<u8> {
    // SAFETY: the caller retains this live document; output pixels are copied before their allocation is freed.
    unsafe {
        ruin_document_update(doc, 320, 160, 1.0);
        assert_eq!(ruin_document_diagnostics(doc).len, 0);
        let mut image = RuinImage {
            width: 0,
            height: 0,
            pixels: std::ptr::null_mut(),
            len: 0,
        };
        assert_eq!(ruin_document_render_cpu(doc, &mut image), RUIN_OK);
        let result = std::slice::from_raw_parts(image.pixels, image.len).to_vec();
        ruin_image_free(&mut image);
        result
    }
}

#[test]
fn c_list_edits_render_like_fresh_markup() {
    // SAFETY: strings remain live across each call and every document/image allocation is freed exactly once.
    unsafe {
        let html = page("", "10");
        let doc = ruin_document_from_html(html.as_ptr(), RUIN_NUL);
        assert!(!doc.is_null());
        let list = ruin_document_element(doc, c"list".as_ptr(), RUIN_NUL);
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
                assert_ne!(
                    ruin_document_set_attr(doc, list, name.as_ptr(), RUIN_NUL, value.as_ptr(), RUIN_NUL),
                    RUIN_CHANGE_FAILED
                );
            }
            let html = page(class, start);
            let fresh = ruin_document_from_html(html.as_ptr(), RUIN_NUL);
            assert!(!fresh.is_null());
            let actual = pixels(doc);
            assert_eq!(actual, pixels(fresh));
            if let Some(old) = previous {
                assert_ne!(actual, old);
            }
            previous = Some(actual);
            ruin_document_free(fresh);
        }
        ruin_document_free(doc);
    }
}

#[test]
fn c_marker_animation_events_identify_the_list_item_and_marker() {
    use ruin_capi::events::*;
    let html = r#"<style>li::marker{animation:mark 2s linear infinite}
@keyframes mark{to{color:red}}.gone::marker{content:none}</style><ol><li id="item">Row</li></ol>"#;
    // SAFETY: all input/output buffers live through each call; the document is freed exactly once.
    unsafe {
        let doc = ruin_document_from_html(html.as_ptr().cast(), html.len());
        assert!(!doc.is_null());
        ruin_document_set_event_log(doc, true);
        ruin_document_update(doc, 200, 120, 1.);
        let owner = ruin_document_element(doc, c"item".as_ptr(), RUIN_NUL);
        assert_eq!(ruin_document_animation_event_count(doc), 1);
        let mut event = std::mem::zeroed::<RuinAnimationEvent>();
        assert!(ruin_document_animation_event(doc, 0, &mut event));
        assert_eq!(
            (event.node, event.pseudo, event.kind),
            (owner, RUIN_PSEUDO_MARKER, RUIN_ANIMATION_START)
        );
        ruin_document_set_time(doc, 0.5);
        ruin_document_set_attr(doc, owner, c"class".as_ptr(), RUIN_NUL, c"gone".as_ptr(), RUIN_NUL);
        ruin_document_update(doc, 200, 120, 1.);
        assert_eq!(ruin_document_animation_event_count(doc), 1);
        assert!(ruin_document_animation_event(doc, 0, &mut event));
        assert_eq!(
            (event.node, event.pseudo, event.kind),
            (owner, RUIN_PSEUDO_MARKER, RUIN_ANIMATION_CANCEL)
        );
        assert_eq!(event.elapsed, 0.5);
        ruin_document_free(doc);
    }
}

#[test]
fn c_nested_marker_events_keep_the_authored_owner_after_removal() {
    use ruin_capi::events::*;
    for (pseudo, kind) in [
        ("before", RUIN_PSEUDO_BEFORE_MARKER),
        ("after", RUIN_PSEUDO_AFTER_MARKER),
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
            let doc = ruin_document_from_html(html.as_ptr(), RUIN_NUL);
            assert!(!doc.is_null());
            ruin_document_set_event_log(doc, true);
            ruin_document_update(doc, 200, 120, 1.);
            let owner = ruin_document_element(doc, c"item".as_ptr(), RUIN_NUL);
            let mut event = std::mem::zeroed::<RuinAnimationEvent>();
            assert_eq!(ruin_document_animation_event_count(doc), 1);
            assert!(ruin_document_animation_event(doc, 0, &mut event));
            assert_eq!(
                (event.node, event.pseudo, event.kind),
                (owner, kind, RUIN_ANIMATION_START)
            );
            ruin_document_set_time(doc, 0.5);
            ruin_document_set_attr(doc, owner, c"class".as_ptr(), RUIN_NUL, c"gone".as_ptr(), RUIN_NUL);
            ruin_document_update(doc, 200, 120, 1.);
            assert_eq!(ruin_document_animation_event_count(doc), 1);
            assert!(ruin_document_animation_event(doc, 0, &mut event));
            assert_eq!(
                (event.node, event.pseudo, event.kind),
                (owner, kind, RUIN_ANIMATION_CANCEL)
            );
            assert_eq!(event.elapsed, 0.5);
            assert_eq!(ruin_document_diagnostics(doc).len, 0);
            ruin_document_free(doc);
        }
    }
}
