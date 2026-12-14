//! The browser through C: requests the host answers, from its own thread too, and a page document that stays
//! the same pointer while the pages it shows change.
#![cfg(feature = "browser")]
#![allow(unsafe_code)]

use sprig_capi::{browser::*, document::*, ffi::*, render::*};

fn text(s: SprigStr) -> String {
    if s.ptr.is_null() {
        return String::new();
    }
    // SAFETY: a returned view is `len` readable bytes until the next call on its handle.
    let bytes = unsafe { std::slice::from_raw_parts(s.ptr.cast::<u8>(), s.len) };
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// The next request, if there is one: its id, kind and address.
///
/// # Safety
///
/// `b` is a live browser.
unsafe fn next(b: *mut SprigBrowser) -> Option<(u64, SprigRequestKind, String)> {
    let mut r = SprigRequest {
        id: 0,
        kind: 0,
        url: SprigStr {
            ptr: std::ptr::null(),
            len: 0,
        },
    };
    // SAFETY: passed on from the caller; `r` is writable.
    unsafe { sprig_browser_next_request(b, &mut r) }.then(|| (r.id, r.kind, text(r.url)))
}

/// What the next poll reports: its kind and address.
///
/// # Safety
///
/// `b` is a live browser.
unsafe fn poll(b: *mut SprigBrowser) -> Option<(SprigNavigationKind, String)> {
    let mut n = SprigNavigation {
        kind: 99,
        url: SprigStr {
            ptr: std::ptr::null(),
            len: 0,
        },
        error: SprigStr {
            ptr: std::ptr::null(),
            len: 0,
        },
    };
    // SAFETY: passed on from the caller; `n` is writable.
    unsafe { sprig_browser_poll(b, &mut n) }.then(|| (n.kind, text(n.url)))
}

#[test]
fn a_host_feeds_the_browser_and_draws_its_page() {
    // SAFETY: the browser, its document, the core and the responder stay live until freed at the end; every string
    // is NUL-terminated or as long as its length says.
    unsafe {
        let b = sprig_browser_new();
        assert!(!b.is_null());
        let page = sprig_browser_document(b);
        assert!(!page.is_null());
        let core = sprig_core_new(4096);
        sprig_document_update(page, 200, 100, 1.0);
        assert_eq!(sprig_core_update(core, page), SPRIG_OK);

        assert_eq!(
            sprig_browser_navigate(b, c"https://a.test/".as_ptr(), SPRIG_NUL),
            SPRIG_OK
        );
        assert!(sprig_browser_is_loading(b));
        let (id, kind, url) = next(b).unwrap();
        assert_eq!((kind, url.as_str()), (SPRIG_REQUEST_PAGE, "https://a.test/"));
        assert!(next(b).is_none());
        let html = "<title>Home</title><link rel=stylesheet href=s.css><p id=p>Hi";
        assert_eq!(
            sprig_browser_respond(b, id, html.as_ptr(), html.len(), std::ptr::null(), 0),
            SPRIG_OK
        );
        // Not shown until its style sheet is in, which a worker thread answers.
        assert!(sprig_browser_is_loading(b));
        let (sheet, kind, url) = next(b).unwrap();
        assert_eq!(
            (kind, url.as_str()),
            (SPRIG_REQUEST_STYLE_SHEET, "https://a.test/s.css")
        );
        let r = sprig_browser_responder(b) as usize;
        std::thread::spawn(move || {
            let css = "#p { width: 50px }";
            // The responder lives until freed below, after this thread is joined.
            let status = sprig_responder_respond(
                r as *const SprigResponder,
                sheet,
                css.as_ptr(),
                css.len(),
                std::ptr::null(),
                0,
            );
            assert_eq!(status, SPRIG_OK);
        })
        .join()
        .unwrap();
        assert_eq!(poll(b), Some((SPRIG_NAVIGATION_LOADED, "https://a.test/".into())));
        assert!(!sprig_browser_is_loading(b));
        assert_eq!(text(sprig_browser_title(b)), "Home");
        assert_eq!(sprig_browser_document(b), page);

        // The same document handle draws the new page, from scratch.
        sprig_document_update(page, 200, 100, 1.0);
        assert_eq!(sprig_core_update(core, page), SPRIG_OK);
        let p = sprig_document_element(page, c"p".as_ptr(), SPRIG_NUL);
        let mut rect = SprigRect::default();
        assert_eq!(sprig_document_element_rect(page, p, &mut rect), SPRIG_OK);
        assert_eq!(rect.width, 50.0);

        // A failure shows an error page, and leaving a page drops what it asked for.
        assert_eq!(sprig_browser_navigate(b, c"gone".as_ptr(), SPRIG_NUL), SPRIG_OK);
        let (gone, _, url) = next(b).unwrap();
        assert_eq!(url, "https://a.test/gone");
        assert_eq!(sprig_browser_fail(b, gone, c"not found".as_ptr(), SPRIG_NUL), SPRIG_OK);
        let mut went = SprigNavigation {
            kind: 99,
            url: SprigStr {
                ptr: std::ptr::null(),
                len: 0,
            },
            error: SprigStr {
                ptr: std::ptr::null(),
                len: 0,
            },
        };
        assert!(sprig_browser_poll(b, &mut went));
        assert_eq!(went.kind, SPRIG_NAVIGATION_FAILED);
        assert!(text(went.error).contains("not found"));
        assert!(sprig_browser_can_go_back(b));
        assert!(!sprig_browser_can_go_forward(b));
        assert_eq!(sprig_browser_back(b), SPRIG_OK);
        let (again, kind, _) = next(b).unwrap();
        assert_eq!(kind, SPRIG_REQUEST_PAGE);
        assert!(sprig_browser_wants(b, again));
        assert_eq!(sprig_browser_forward(b), SPRIG_OK);
        assert!(!sprig_browser_wants(b, again));
        assert_eq!(sprig_browser_forward(b), SPRIG_ERROR_RANGE);

        // Markup the host has: what it links to is asked for, and its images too.
        let html = c"<img src=dot.png>";
        assert_eq!(
            sprig_browser_show_html(b, c"https://a.test/x".as_ptr(), SPRIG_NUL, html.as_ptr(), SPRIG_NUL),
            SPRIG_OK
        );
        let mut kinds = Vec::new();
        while let Some((_, kind, url)) = next(b) {
            kinds.push((kind, url));
        }
        assert!(
            kinds.contains(&(SPRIG_REQUEST_IMAGE, "https://a.test/dot.png".into())),
            "{kinds:?}"
        );
        assert_eq!(text(sprig_browser_url(b)), "https://a.test/x");

        assert_eq!(sprig_browser_navigate(b, std::ptr::null(), 3), SPRIG_ERROR_NULL);
        sprig_responder_free(r as *mut SprigResponder);
        sprig_core_free(core);
        sprig_browser_free(b);
        sprig_browser_free(std::ptr::null_mut());
    }
}
