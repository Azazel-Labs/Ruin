//! The accessibility tree through the C API: what a screen reader's host reads, and what the reader asks for.
#![allow(unsafe_code)]
use std::ffi::CStr;

use ruin_capi::ffi::RUIN_CHANGED;
use ruin_capi::{access::*, controls::*, document::*, events::*, ffi::*, tree::*};

/// The string at `s`, or `None` when it isn't there.
fn text(s: RuinStr) -> Option<String> {
    // SAFETY: a view of the document's is NUL-terminated and lives till the next call on it.
    (!s.ptr.is_null()).then(|| unsafe { CStr::from_ptr(s.ptr) }.to_str().unwrap().to_owned())
}

/// Copies what an array function gives.
unsafe fn copied<T: Copy>(
    doc: *mut RuinDocument,
    f: unsafe extern "C" fn(*mut RuinDocument, u32, *mut usize) -> *const T,
) -> Vec<T> {
    let mut count = 99;
    // SAFETY: the test's document is live, and the array has as many as its count says.
    unsafe {
        let p = f(doc, 1, &mut count);
        if count == 0 {
            return Vec::new();
        }
        std::slice::from_raw_parts(p, count).to_vec()
    }
}

#[test]
fn a_host_reads_the_tree_and_acts_on_it() {
    // SAFETY: the test owns the document, and reads what it lends before the next call.
    unsafe {
        let html = c"<title>Audio</title><body style='margin:0'><h2>Sound</h2>
            <input type=range id=v aria-label=Volume min=0 max=10 value=4 style='display:block;width:100px;height:20px'>
            <input type=checkbox id=m aria-label=Mute>
            <button id=b disabled>Save</button><p role=status id=s>Idle</p></body>";
        let doc = ruin_document_from_html(html.as_ptr(), RUIN_NUL);
        let find = |id: &CStr| ruin_document_element(doc, id.as_ptr(), RUIN_NUL);
        // Nothing before the first update, and no user 9.
        assert!(copied(doc, ruin_document_access_nodes).is_empty());
        assert_eq!(
            ruin_document_access_update(doc, 9, std::ptr::null_mut()),
            RUIN_ERROR_RANGE
        );
        ruin_document_update(doc, 400, 300, 2.0);
        let mut up = RuinAccessUpdate::default();
        assert_eq!(ruin_document_access_update(doc, 1, &mut up), RUIN_OK);
        let nodes = copied(doc, ruin_document_access_nodes);
        assert_eq!((up.nodes, up.changed), (nodes.len(), nodes.len()));
        assert_eq!((up.removed, up.announcements, up.focus), (0, 0, RUIN_NO_NODE));
        assert_eq!((nodes[0].role, nodes[0].parent), (RUIN_ROLE_DOCUMENT, RUIN_NO_NODE));
        assert_eq!(text(nodes[0].name).as_deref(), Some("Audio"));
        for (i, n) in nodes.iter().enumerate().skip(1) {
            assert!((n.parent_index as usize) < i);
            assert_eq!(nodes[n.parent_index as usize].node, n.parent);
        }
        let at = |node| nodes.iter().find(|n| n.node == node).unwrap();
        let v = at(find(c"v"));
        assert_eq!(
            (v.role, v.number, v.min, v.max, v.step),
            (RUIN_ROLE_SLIDER, 4.0, 0.0, 10.0, 1.0)
        );
        assert_eq!(text(v.name).as_deref(), Some("Volume"));
        assert_eq!(text(v.value).as_deref(), Some("4"));
        assert_eq!(text(v.placeholder), None);
        // In target pixels.
        assert_eq!((v.width, v.height), (200.0, 40.0));
        assert_ne!(v.actions & RUIN_ACCESS_CAN_INCREMENT, 0);
        let m = at(find(c"m"));
        assert_eq!((m.checked, m.pressed), (RUIN_TRISTATE_FALSE, RUIN_TRISTATE_NONE));
        assert!(m.number.is_nan());
        let b = at(find(c"b"));
        assert_ne!(b.states & RUIN_ACCESS_STATE_DISABLED, 0);
        assert_eq!(b.actions & RUIN_ACCESS_CAN_CLICK, 0);

        // Nothing changed.
        ruin_document_update(doc, 400, 300, 2.0);
        assert_eq!(ruin_document_access_update(doc, 1, &mut up), RUIN_OK);
        assert_eq!((up.nodes, up.changed, up.focus_moved), (nodes.len(), 0, false));

        // The reader checks the box, steps the slider and sets it; the disabled button and a node that's none do nothing.
        ruin_document_set_event_log(doc, true);
        let (vol, mute) = (v.node, m.node);
        let act =
            |node, action, value: &CStr| ruin_document_access_action(doc, 1, node, action, value.as_ptr(), RUIN_NUL);
        assert_eq!(act(mute, RUIN_ACCESS_ACTION_CLICK, c""), RUIN_OUTCOME_EDITED);
        assert_eq!(ruin_document_event_count(doc), 1);
        assert_eq!(ruin_document_checked(doc, mute), 1);
        assert_eq!(act(vol, RUIN_ACCESS_ACTION_SET_VALUE, c"7"), RUIN_OUTCOME_EDITED);
        assert_eq!(act(vol, RUIN_ACCESS_ACTION_INCREMENT, c""), RUIN_OUTCOME_EDITED);
        assert_eq!(act(vol, RUIN_ACCESS_ACTION_FOCUS, c""), RUIN_OUTCOME_FOCUSED);
        assert_eq!(act(b.node, RUIN_ACCESS_ACTION_CLICK, c""), RUIN_OUTCOME_IGNORED);
        assert_eq!(act(12345, RUIN_ACCESS_ACTION_CLICK, c""), RUIN_OUTCOME_IGNORED);
        assert_eq!(act(vol, 99, c""), RUIN_OUTCOME_IGNORED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(
            ruin_document_set_text(doc, find(c"s"), c"Saved".as_ptr(), RUIN_NUL),
            RUIN_CHANGED
        );
        ruin_document_update(doc, 400, 300, 2.0);
        assert_eq!(ruin_document_access_update(doc, 1, &mut up), RUIN_OK);
        assert_eq!((up.focus, up.focus_moved), (vol, true));
        let nodes = copied(doc, ruin_document_access_nodes);
        let changed: Vec<_> = (copied(doc, ruin_document_access_changed).iter())
            .map(|&i| nodes[i as usize])
            .collect();
        assert!(
            changed
                .iter()
                .any(|n| n.node == mute && n.checked == RUIN_TRISTATE_TRUE)
        );
        assert!(changed.iter().any(|n| n.node == vol && n.number == 8.0));
        let said = copied(doc, ruin_document_access_announcements);
        assert_eq!(said.len(), 1);
        assert_eq!(
            (said[0].node, said[0].live, said[0].removed),
            (find(c"s"), RUIN_LIVE_POLITE, false)
        );
        let mut n = 0;
        let said = ruin_document_access_announcements(doc, 1, &mut n);
        assert_eq!(text((*said).text).as_deref(), Some("Saved"));

        // What goes is named, and the reader off lets go of it all.
        assert_eq!(ruin_document_remove(doc, mute), RUIN_OK);
        ruin_document_update(doc, 400, 300, 2.0);
        assert_eq!(ruin_document_access_update(doc, 1, &mut up), RUIN_OK);
        assert_eq!(copied(doc, ruin_document_access_removed), [mute]);
        // Another scale: every place is another.
        ruin_document_update(doc, 400, 300, 1.0);
        assert_eq!(ruin_document_access_update(doc, 1, &mut up), RUIN_OK);
        assert_eq!(up.changed, up.nodes);
        assert_eq!(ruin_document_access_stop(doc, 1), RUIN_OK);
        assert!(copied(doc, ruin_document_access_nodes).is_empty());
        ruin_document_free(doc);
    }
}

#[test]
fn a_host_reads_what_a_node_controls() {
    // SAFETY: the test owns the document, and reads what it lends before the next call.
    unsafe {
        let html = c"<body><button id=b aria-controls='p q nothing gone'>More</button><p id=p>One</p><p id=q>Two</p>
            <p id=gone style='display:none'>Three</p><input id=f aria-label=Name value=Ann lang=fr></body>";
        let doc = ruin_document_from_html(html.as_ptr(), RUIN_NUL);
        let find = |id: &CStr| ruin_document_element(doc, id.as_ptr(), RUIN_NUL);
        assert!(copied(doc, ruin_document_access_controls).is_empty());
        ruin_document_update(doc, 400, 300, 1.0);
        assert_eq!(ruin_document_access_update(doc, 1, std::ptr::null_mut()), RUIN_OK);
        let node = find(c"b");
        assert_eq!(
            copied(doc, ruin_document_access_controls),
            [find(c"p"), find(c"q")].map(|controls| RuinAccessControl { node, controls })
        );
        // Only the actions a host here can ask for.
        let nodes = copied(doc, ruin_document_access_nodes);
        let field = nodes.iter().find(|n| n.node == find(c"f")).unwrap();
        assert_eq!(text(field.language).as_deref(), Some("fr"));
        assert_eq!(text(nodes[0].language), None);
        assert_eq!(
            field.actions,
            RUIN_ACCESS_CAN_FOCUS | RUIN_ACCESS_CAN_SET_VALUE | RUIN_ACCESS_CAN_SCROLL_INTO_VIEW
        );
        ruin_document_free(doc);
    }
}

#[test]
fn a_tables_parts_have_their_places() {
    // SAFETY: the test owns the document, and reads what it lends before the next call.
    unsafe {
        let html = c"<body><table><tr><th colspan=2>Runs</th></tr><tr><td>1</td><td>2</td></tr></table></body>";
        let doc = ruin_document_from_html(html.as_ptr(), RUIN_NUL);
        ruin_document_update(doc, 400, 300, 1.0);
        ruin_document_access_update(doc, 1, std::ptr::null_mut());
        let places: Vec<_> = copied(doc, ruin_document_access_nodes)
            .iter()
            .filter(|n| n.role != RUIN_ROLE_STATIC_TEXT)
            .map(|n| (n.role, n.row, n.column, n.row_count, n.column_count))
            .collect();
        assert_eq!(
            places,
            [
                (RUIN_ROLE_DOCUMENT, 0, 0, 0, 0),
                (RUIN_ROLE_TABLE, 0, 0, 2, 2),
                (RUIN_ROLE_ROW, 1, 0, 0, 0),
                (RUIN_ROLE_COLUMN_HEADER, 1, 1, 1, 2),
                (RUIN_ROLE_ROW, 2, 0, 0, 0),
                (RUIN_ROLE_CELL, 2, 1, 1, 1),
                (RUIN_ROLE_CELL, 2, 2, 1, 1),
            ]
        );
        ruin_document_free(doc);
    }
}
