#![cfg(feature = "im")]
#![allow(unsafe_code)]
use ruin_capi::{
    document::*, ffi::*, immediate::*, immediate_collections::*, immediate_layout::*, immediate_widgets::*,
};
use std::ffi::{CStr, c_void};
fn s(value: &CStr) -> RuinStr {
    RuinStr {
        ptr: value.as_ptr(),
        len: RUIN_NUL,
    }
}
struct State {
    columns: [RuinColumn; 2],
    sort: RuinSort,
    selected: usize,
    cells: usize,
    flags: [bool; 2],
    lines: Vec<RuinLogLine>,
}
unsafe extern "C" fn cell(ui: *mut RuinUi, row: usize, column: usize, data: *mut c_void) {
    // SAFETY: State remains live for the callback; the borrowed column/sort/selection fields are not accessed.
    unsafe {
        // Access only the disjoint cell counter, since the table borrows other State fields during callbacks.
        let state = data.cast::<State>();
        (*state).cells += 1;
        let text = format!("{row}/{column}");
        ruin_ui_text(
            ui,
            RuinStr {
                ptr: text.as_ptr().cast(),
                len: text.len(),
            },
        );
    }
}
unsafe extern "C" fn build(ui: *mut RuinUi, data: *mut c_void) {
    // SAFETY: data points to a live State, all arrays/strings are initialized, and callbacks retain nothing.
    unsafe {
        let state = data.cast::<State>();
        let items = [s(c"one"), s(c"two")];
        ruin_ui_list_box_multi(ui, s(c"choices"), (*state).flags.as_mut_ptr(), items.as_ptr(), 2);
        ruin_ui_class(ui, s(c"limited"));
        ruin_ui_table(
            ui,
            s(c"table"),
            (*state).columns.as_mut_ptr(),
            2,
            &raw mut (*state).sort,
            100_000,
            &raw mut (*state).selected,
            Some(cell),
            data,
        );
        ruin_ui_class(ui, s(c"limited"));
        ruin_ui_log(ui, s(c"log"), (*state).lines.as_ptr(), (*state).lines.len());
    }
}
#[test]
fn large_collections_stay_virtualized_and_roundtrip_host_state() {
    // SAFETY: the document, context, buffers and callback state remain live for all calls below.
    unsafe {
        // The immediate context owns and clears the body; document styles belong outside it.
        let doc = ruin_document_from_html(
            c"<head><style>.limited { height: 120px; width: 300px }</style></head><body></body>".as_ptr(),
            RUIN_NUL,
        );
        let im = ruin_im_new(doc, 0);
        let mut state = State {
            columns: [
                RuinColumn {
                    name: s(c"Name"),
                    width: 140.0,
                    sortable: true,
                },
                RuinColumn {
                    name: s(c"Value"),
                    width: 100.0,
                    sortable: true,
                },
            ],
            sort: RuinSort {
                column: RUIN_NO_SELECTION,
                descending: false,
            },
            selected: RUIN_NO_SELECTION,
            cells: 0,
            flags: [true, false],
            lines: vec![
                RuinLogLine {
                    level: RUIN_LOG_INFO,
                    text: s(c"Log entry")
                };
                40_000
            ],
        };
        let data = (&raw mut state).cast();
        for _ in 0..3 {
            assert_eq!(ruin_im_frame(im, doc, Some(build), data), RUIN_OK);
            assert_ne!(ruin_document_update(doc, 800, 600, 1.0), RUIN_DAMAGE_ERROR);
        }
        assert!(
            state.cells > 0 && state.cells < 1000,
            "{} cells should be only visible rows",
            state.cells
        );
        assert_eq!(state.flags, [true, false]);
        assert_eq!(state.selected, RUIN_NO_SELECTION);
        assert_eq!(state.sort.column, RUIN_NO_SELECTION);
        for line in &mut state.lines {
            line.level = 99;
        }
        assert_eq!(ruin_im_frame(im, doc, Some(build), data), RUIN_ERROR_RANGE);
        ruin_im_free(im);
        ruin_document_free(doc);
    }
}
