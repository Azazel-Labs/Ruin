//! The browser through C: requests the host answers, from its own thread too, and a page document that stays
//! the same pointer while the pages it shows change.
#![cfg(all(feature = "browser", feature = "gpu"))]
#![allow(unsafe_code)]

use ruin_capi::{browser::*, document::*, ffi::*, render::*};

fn text(s: RuinStr) -> String {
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
unsafe fn next(b: *mut RuinBrowser) -> Option<(u64, RuinRequestKind, String)> {
    let mut r = RuinRequest {
        id: 0,
        kind: 0,
        url: RuinStr {
            ptr: std::ptr::null(),
            len: 0,
        },
    };
    // SAFETY: passed on from the caller; `r` is writable.
    unsafe { ruin_browser_next_request(b, &mut r) }.then(|| (r.id, r.kind, text(r.url)))
}

/// What the next poll reports: its kind and address.
///
/// # Safety
///
/// `b` is a live browser.
unsafe fn poll(b: *mut RuinBrowser) -> Option<(RuinNavigationKind, String)> {
    let mut n = RuinNavigation {
        kind: 99,
        url: RuinStr {
            ptr: std::ptr::null(),
            len: 0,
        },
        error: RuinStr {
            ptr: std::ptr::null(),
            len: 0,
        },
    };
    // SAFETY: passed on from the caller; `n` is writable.
    unsafe { ruin_browser_poll(b, &mut n) }.then(|| (n.kind, text(n.url)))
}

#[test]
fn a_host_feeds_the_browser_and_draws_its_page() {
    // SAFETY: the browser, its document, the core and the responder stay live until freed at the end; every string
    // is NUL-terminated or as long as its length says.
    unsafe {
        let b = ruin_browser_new();
        assert!(!b.is_null());
        let page = ruin_browser_document(b);
        assert!(!page.is_null());
        let core = ruin_core_new(4096);
        ruin_document_update(page, 200, 100, 1.0);
        assert_eq!(ruin_core_update(core, page), RUIN_OK);

        assert_eq!(ruin_browser_navigate(b, RuinStr::of("https://a.test/")), RUIN_OK);
        assert!(ruin_browser_is_loading(b));
        let (id, kind, url) = next(b).unwrap();
        assert_eq!((kind, url.as_str()), (RUIN_REQUEST_PAGE, "https://a.test/"));
        assert!(next(b).is_none());
        let html = "<title>Home</title><link rel=stylesheet href=s.css><p id=p>Hi";
        assert_eq!(
            ruin_browser_respond(b, id, html.as_ptr(), html.len(), RuinStr::EMPTY),
            RUIN_OK
        );
        // Not shown until its style sheet is in, which a worker thread answers.
        assert!(ruin_browser_is_loading(b));
        let (sheet, kind, url) = next(b).unwrap();
        assert_eq!((kind, url.as_str()), (RUIN_REQUEST_STYLE_SHEET, "https://a.test/s.css"));
        let r = ruin_browser_responder(b) as usize;
        std::thread::spawn(move || {
            let css = "#p { width: 50px }";
            // The responder lives until freed below, after this thread is joined.
            let status = ruin_responder_respond(
                r as *const RuinResponder,
                sheet,
                css.as_ptr(),
                css.len(),
                RuinStr::EMPTY,
            );
            assert_eq!(status, RUIN_OK);
        })
        .join()
        .unwrap();
        assert_eq!(poll(b), Some((RUIN_NAVIGATION_LOADED, "https://a.test/".into())));
        assert!(!ruin_browser_is_loading(b));
        assert_eq!(text(ruin_browser_title(b)), "Home");
        assert_eq!(ruin_browser_document(b), page);

        // The same document handle draws the new page, from scratch.
        ruin_document_update(page, 200, 100, 1.0);
        assert_eq!(ruin_core_update(core, page), RUIN_OK);
        let p = ruin_document_element(page, RuinStr::of("p"));
        let mut rect = RuinRect::default();
        assert_eq!(ruin_document_element_rect(page, p, &mut rect), RUIN_OK);
        assert_eq!(rect.width, 50.0);

        // A failure shows an error page, and leaving a page drops what it asked for.
        assert_eq!(ruin_browser_navigate(b, RuinStr::of("gone")), RUIN_OK);
        let (gone, _, url) = next(b).unwrap();
        assert_eq!(url, "https://a.test/gone");
        assert_eq!(ruin_browser_fail(b, gone, RuinStr::of("not found")), RUIN_OK);
        let mut went = RuinNavigation {
            kind: 99,
            url: RuinStr {
                ptr: std::ptr::null(),
                len: 0,
            },
            error: RuinStr {
                ptr: std::ptr::null(),
                len: 0,
            },
        };
        assert!(ruin_browser_poll(b, &mut went));
        assert_eq!(went.kind, RUIN_NAVIGATION_FAILED);
        assert!(text(went.error).contains("not found"));
        assert!(ruin_browser_can_go_back(b));
        assert!(!ruin_browser_can_go_forward(b));
        assert_eq!(ruin_browser_back(b), RUIN_OK);
        let (again, kind, _) = next(b).unwrap();
        assert_eq!(kind, RUIN_REQUEST_PAGE);
        assert!(ruin_browser_wants(b, again));
        assert_eq!(ruin_browser_forward(b), RUIN_OK);
        assert!(!ruin_browser_wants(b, again));
        assert_eq!(ruin_browser_forward(b), RUIN_ERROR_RANGE);

        // Markup the host has: what it links to is asked for, and its images too.
        let html = "<img src=dot.png>";
        assert_eq!(
            ruin_browser_show_html(b, RuinStr::of("https://a.test/x"), RuinStr::of(html)),
            RUIN_OK
        );
        let mut kinds = Vec::new();
        while let Some((_, kind, url)) = next(b) {
            kinds.push((kind, url));
        }
        assert!(
            kinds.contains(&(RUIN_REQUEST_IMAGE, "https://a.test/dot.png".into())),
            "{kinds:?}"
        );
        assert_eq!(text(ruin_browser_url(b)), "https://a.test/x");

        let nowhere = RuinStr {
            ptr: std::ptr::null(),
            len: 3,
        };
        assert_eq!(ruin_browser_navigate(b, nowhere), RUIN_ERROR_NULL);
        ruin_responder_free(r as *mut RuinResponder);
        ruin_core_free(core);
        ruin_browser_free(b);
        ruin_browser_free(std::ptr::null_mut());
    }
}
