//! A page's problems read one by one: how bad, their kinds, places and strings.
#![allow(unsafe_code)]
use ruin_capi::{document::*, ffi::*, problems::*};

/// A problem's strings are borrowed from the document: this copies them.
#[derive(Debug, PartialEq)]
struct Read {
    severity: u32,
    at: (u32, u32, u32, u32),
    code: String,
    message: String,
    help: String,
    file: String,
}

unsafe fn text(s: RuinStr) -> String {
    // SAFETY: the callers pass a view that the last check left, which ends with a NUL byte.
    unsafe {
        assert_eq!(*s.ptr.add(s.len), 0);
        String::from_utf8(std::slice::from_raw_parts(s.ptr.cast::<u8>(), s.len).to_vec()).unwrap()
    }
}

unsafe fn problem(doc: *mut RuinDocument, index: u32) -> Option<Read> {
    let mut p = std::mem::MaybeUninit::<RuinProblem>::uninit();
    // SAFETY: the document is live, and `p` is written when the call returns OK.
    unsafe {
        if ruin_document_problem(doc, index, p.as_mut_ptr()) != RUIN_OK {
            return None;
        }
        let p = p.assume_init();
        Some(Read {
            severity: p.severity,
            at: (p.line, p.column, p.end_line, p.end_column),
            code: text(p.code),
            message: text(p.message),
            help: text(p.help),
            file: text(p.file),
        })
    }
}

#[test]
fn a_pages_problems_are_read_one_by_one() {
    // SAFETY: handles are live and strings are copied before the next check.
    unsafe {
        let doc = ruin_document_from_html(
            c"<style>\n.card { colr: red }\n</style>\n<p class=\"crad\">\u{e9}<img src=\"a.png\"></p>".as_ptr(),
            RUIN_NUL,
        );
        assert_eq!(problem(doc, 0), None, "nothing is found before a check");
        let count = ruin_document_check(doc);
        let found: Vec<Read> = (0..count).map(|i| problem(doc, i).unwrap()).collect();
        let codes: Vec<(&str, u32)> = found.iter().map(|p| (p.code.as_str(), p.severity)).collect();
        assert_eq!(
            codes,
            [
                ("unknown-property", RUIN_SEVERITY_ERROR),
                ("file-not-loaded", RUIN_SEVERITY_WARNING),
                ("unknown-class", RUIN_SEVERITY_WARNING),
            ],
            "{found:#?}"
        );
        assert_eq!(found[0].at, (2, 9, 2, 13));
        assert_eq!(found[0].help, "did you mean `color`?");
        assert_eq!(found[1].at.0, 4);
        assert_eq!(found[1].at.1, 18, "columns count characters, not bytes");
        assert!(found[2].message.contains("`crad`"));
        assert!(found.iter().all(|p| !p.file.is_empty()));
        assert_eq!(problem(doc, count), None);
        assert!(text(ruin_last_error()).contains("the last check found 3"));

        // What a check found stays readable while the page changes, until the next one.
        ruin_document_free(doc);
        let doc = ruin_document_from_html(c"<p onclick='go()'>x</p>".as_ptr(), RUIN_NUL);
        assert_eq!(ruin_document_check(doc), 1);
        let before = problem(doc, 0);
        assert_eq!(ruin_document_update(doc, 100, 100, 1.0), RUIN_DAMAGE_FULL);
        ruin_document_diagnostics(doc);
        assert_eq!(problem(doc, 0), before);
        ruin_document_free(doc);

        assert_eq!(ruin_document_check(std::ptr::null_mut()), 0);
        assert_eq!(
            ruin_document_problem(std::ptr::null_mut(), 0, std::ptr::null_mut()),
            RUIN_ERROR_NULL
        );
    }
}

#[cfg(feature = "bind")]
#[test]
fn a_page_that_asks_for_values_is_told_of_once_until_a_model_is_bound() {
    use ruin_capi::model::*;
    // SAFETY: handles are live and strings are copied before the next check.
    unsafe {
        let doc = ruin_document_from_html(c"<p>{{gold}}</p>\n<p>{{gems}}</p>".as_ptr(), RUIN_NUL);
        assert_eq!(ruin_document_check(doc), 1);
        let found = problem(doc, 0).unwrap();
        assert_eq!((found.code.as_str(), found.at.0), ("not-bound", 1));
        let model = ruin_model_new(doc);
        for name in ["gold", "gems"] {
            let view = |s: &'static str| RuinStr {
                ptr: s.as_ptr().cast(),
                len: s.len(),
            };
            let three = RuinModelValue {
                kind: RUIN_VALUE_NUMBER,
                boolean: false,
                number: 3.0,
                text: view(""),
            };
            assert_eq!(ruin_model_set(model, view(name), three), RUIN_CHANGED);
        }
        assert_eq!(ruin_model_bind(model, doc, 0), RUIN_OK);
        assert_eq!(ruin_document_check(doc), 0);
        ruin_model_free(model);
        ruin_document_free(doc);
    }
}
