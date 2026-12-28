#![cfg(feature = "im")]
#![allow(unsafe_code)]
use ruin_capi::ffi::RUIN_CHANGED;
use ruin_capi::{
    classes::*, document::*, ffi::*, immediate::*, immediate_dock::*, immediate_widgets::*, input::*, markup::*,
    strings::*, tree::*,
};
use std::ffi::{CStr, c_void};

fn s(value: &CStr) -> RuinStr {
    RuinStr {
        ptr: value.as_ptr(),
        len: RUIN_NUL,
    }
}

/// What the frame builds from, and what it saw.
struct State {
    layout: *mut RuinString,
    names: Vec<String>,
    response: RuinUiResponse,
}

unsafe extern "C" fn panel(ui: *mut RuinUi, name: RuinStr, data: *mut c_void) {
    // SAFETY: data is the live State, and name is readable for its length and NUL-terminated.
    unsafe {
        let state = data.cast::<State>();
        let bytes = std::slice::from_raw_parts(name.ptr.cast::<u8>(), name.len);
        assert_eq!(*name.ptr.add(name.len), 0);
        (*state).names.push(String::from_utf8(bytes.to_vec()).unwrap());
        ruin_ui_text(ui, name);
    }
}

unsafe extern "C" fn build(ui: *mut RuinUi, data: *mut c_void) {
    // SAFETY: data is the live State; the dock borrows only the layout string, which the panels don't touch.
    unsafe {
        let state = data.cast::<State>();
        (*state).response = ruin_ui_dock(ui, s(c"dock"), (*state).layout, Some(panel), data);
    }
}

unsafe fn text(layout: *mut RuinString) -> String {
    // SAFETY: the caller gives a live string; the view is copied before the next call.
    unsafe {
        let v = ruin_string_get(layout);
        String::from_utf8(std::slice::from_raw_parts(v.ptr.cast::<u8>(), v.len).to_vec()).unwrap()
    }
}

#[test]
fn a_dock_builds_its_shown_panels_and_writes_back_what_the_user_changes() {
    // SAFETY: the document, context, string and state stay live for all the calls below.
    unsafe {
        let doc = ruin_document_from_html(c"<body></body>".as_ptr(), RUIN_NUL);
        let im = ruin_im_new(doc, 0);
        let start = c"h0.5([A|B],[C])";
        let layout = ruin_string_new(start.as_ptr(), RUIN_NUL);
        let mut state = State {
            layout,
            names: Vec::new(),
            response: RuinUiResponse::default(),
        };
        let data = (&raw mut state).cast();
        let frame = |state: *mut State| {
            (*state).names.clear();
            assert_eq!(ruin_im_frame(im, doc, Some(build), data), RUIN_OK);
            assert_ne!(ruin_document_update(doc, 800, 600, 1.0), RUIN_DAMAGE_ERROR);
        };
        frame(&raw mut state);
        frame(&raw mut state);
        assert_eq!(state.names, ["A", "C"], "only the shown panels are built");
        assert!(!state.response.changed);

        // Tab A, at the dock's top left, dragged onto the right edge of C's stack.
        let mut r = RuinRect::default();
        assert_eq!(
            ruin_document_element_rect(doc, state.response.node, &raw mut r),
            RUIN_OK
        );
        let (from, to) = ((r.x + 12.0, r.y + 10.0), (r.x + r.width - 10.0, r.y + r.height * 0.5));
        ruin_document_pointer_down(doc, from.0, from.1, 0);
        frame(&raw mut state);
        ruin_document_pointer_move(doc, (from.0 + to.0) / 2.0, to.1);
        frame(&raw mut state);
        ruin_document_pointer_move(doc, to.0, to.1);
        frame(&raw mut state);
        ruin_document_pointer_up(doc, to.0, to.1, 0);
        frame(&raw mut state);
        assert!(state.response.changed);
        assert_eq!(text(layout), "h0.5([B],h0.5([C],[A]))");
        frame(&raw mut state);
        assert_eq!(state.names, ["B", "C", "A"]);

        // The host sets a layout of its own.
        let reset = c"v0.3([*A|B|C],[D])";
        assert_eq!(ruin_string_set(layout, reset.as_ptr(), RUIN_NUL), RUIN_CHANGED);
        frame(&raw mut state);
        assert_eq!(state.names, ["A", "D"]);

        // A string that isn't a layout fails, saying so.
        let bad = c"h0.5([A]";
        assert_eq!(ruin_string_set(layout, bad.as_ptr(), RUIN_NUL), RUIN_CHANGED);
        assert_eq!(ruin_im_frame(im, doc, Some(build), data), RUIN_ERROR_FORMAT);
        ruin_string_free(layout);
        ruin_im_free(im);
        ruin_document_free(doc);
    }
}

/// What a dock with options builds from, and what its callbacks saw.
struct Hosted {
    layout: *mut RuinString,
    options: RuinDockOptions,
    asked: Vec<String>,
    menus: Vec<String>,
    response: RuinUiResponse,
}

unsafe fn name_of(name: RuinStr) -> String {
    // SAFETY: the caller gives a view readable for its length.
    unsafe { String::from_utf8(std::slice::from_raw_parts(name.ptr.cast::<u8>(), name.len).to_vec()).unwrap() }
}

unsafe extern "C" fn hosted_panel(ui: *mut RuinUi, name: RuinStr, _: *mut c_void) {
    // SAFETY: ui is the scoped builder; name is readable.
    unsafe {
        ruin_ui_text(ui, name);
    }
}

unsafe extern "C" fn tab_menu(ui: *mut RuinUi, name: RuinStr, data: *mut c_void) {
    // SAFETY: data is the live Hosted; ui is the scoped builder.
    unsafe {
        (*data.cast::<Hosted>()).menus.push(name_of(name));
        ruin_ui_menu_item(ui, s(c"Host item"), s(c""));
    }
}

unsafe extern "C" fn may_close(name: RuinStr, data: *mut c_void) -> bool {
    // SAFETY: data is the live Hosted.
    unsafe {
        let name = name_of(name);
        let keep = name == "D";
        (*data.cast::<Hosted>()).asked.push(name);
        !keep
    }
}

unsafe extern "C" fn build_hosted(ui: *mut RuinUi, data: *mut c_void) {
    // SAFETY: data is the live Hosted; the dock borrows only the layout string and options.
    unsafe {
        let h = data.cast::<Hosted>();
        (*h).response = ruin_ui_dock_with(
            ui,
            s(c"dock"),
            (*h).layout,
            &raw const (*h).options,
            Some(hosted_panel),
            data,
        );
    }
}

/// The elements under `root` with class `class` (and text `text`, when given), in document order.
unsafe fn find(doc: *mut RuinDocument, root: RuinNode, class: &CStr, text: Option<&str>) -> Vec<RuinNode> {
    // SAFETY: doc is live; every view read is copied before the next call.
    unsafe {
        let id = ruin_document_class(doc, class.as_ptr(), RUIN_NUL);
        let mut found = Vec::new();
        let mut stack = vec![root];
        while let Some(n) = stack.pop() {
            let mut has = false;
            if ruin_document_has_class_id(doc, n, id, &raw mut has) == RUIN_OK
                && has
                && text.is_none_or(|t| name_of(ruin_document_text_content(doc, n)) == t)
            {
                found.push(n);
            }
            let mut children = Vec::new();
            let mut c = ruin_document_first_child(doc, n);
            while c != RUIN_NO_NODE {
                children.push(c);
                c = ruin_document_next_sibling(doc, c);
            }
            stack.extend(children.into_iter().rev());
        }
        found
    }
}

/// Where menu item `item` is drawn in a context menu opened at `at`: element rects are laid out, and a popup is
/// laid out at the page's top left, then moved where it opens.
unsafe fn item_at(doc: *mut RuinDocument, item: RuinNode, at: (f32, f32)) -> (f32, f32) {
    // SAFETY: doc is live.
    let (x, y) = unsafe { center_of(doc, item) };
    (at.0 + x, at.1 + y)
}

unsafe fn center_of(doc: *mut RuinDocument, n: RuinNode) -> (f32, f32) {
    // SAFETY: doc is live.
    unsafe {
        let mut r = RuinRect::default();
        assert_eq!(ruin_document_element_rect(doc, n, &raw mut r), RUIN_OK);
        (r.x + r.width / 2.0, r.y + r.height / 2.0)
    }
}

#[test]
fn a_hosts_options_choose_what_closes_and_its_tab_menu_items() {
    // SAFETY: the document, context, string, options and state stay live for all the calls below.
    unsafe {
        let doc = ruin_document_from_html(c"<body></body>".as_ptr(), RUIN_NUL);
        let im = ruin_im_new(doc, 0);
        let layout = ruin_string_new(c"[A|B|C|D|E]".as_ptr(), RUIN_NUL);
        let b = [RuinDockPanelOptions {
            name: s(c"B"),
            flags: RUIN_DOCK_DEFAULT,
            groups: s(c""),
        }];
        let mut state = Hosted {
            layout,
            options: RuinDockOptions {
                defaults: RuinDockPanelOptions {
                    name: s(c""),
                    flags: RUIN_DOCK_DEFAULT | RUIN_DOCK_CLOSABLE,
                    groups: s(c""),
                },
                panels: b.as_ptr(),
                panel_count: b.len(),
                locked: false,
                no_tab_menu: false,
                hidden_actions: RUIN_DOCK_ACTION_CLOSE_ALL,
                tab_menu: Some(tab_menu),
                may_close: Some(may_close),
            },
            asked: Vec::new(),
            menus: Vec::new(),
            response: RuinUiResponse::default(),
        };
        let data = (&raw mut state).cast();
        let frame = || {
            assert_eq!(ruin_im_frame(im, doc, Some(build_hosted), data), RUIN_OK);
            assert_ne!(ruin_document_update(doc, 800, 600, 1.0), RUIN_DAMAGE_ERROR);
        };
        frame();
        frame();
        let dock = state.response.node;
        // Every tab but B's has a close button.
        assert_eq!(find(doc, dock, c"ru-dock-close", None).len(), 4);

        // C's right click opens its menu, with the host's item and without the hidden Close all.
        let c = find(doc, dock, c"ru-dock-tab", Some("C"))[0];
        let at = center_of(doc, c);
        ruin_document_pointer_down(doc, at.0, at.1, RUIN_BUTTON_SECONDARY);
        frame();
        frame();
        // Built each frame it's open, for that tab alone.
        state.menus.dedup();
        assert_eq!(state.menus, ["C"]);
        assert!(find(doc, dock, c"ru-mitem", Some("Host item")).len() == 1);
        assert!(find(doc, dock, c"ru-mitem", Some("Close all")).is_empty());
        // Close all to the left: A goes, and B, which can't close, stays.
        let left = find(doc, dock, c"ru-mitem", Some("Close all to the left"))[0];
        let (x, y) = item_at(doc, left, at);
        ruin_document_pointer_down(doc, x, y, RUIN_BUTTON_PRIMARY);
        ruin_document_pointer_up(doc, x, y, RUIN_BUTTON_PRIMARY);
        frame();
        frame();
        assert_eq!(text(layout), "[B|C|D|E]");

        // Close all to the right: the host keeps D.
        let c = find(doc, dock, c"ru-dock-tab", Some("C"))[0];
        let at = center_of(doc, c);
        ruin_document_pointer_down(doc, at.0, at.1, RUIN_BUTTON_SECONDARY);
        frame();
        frame();
        let right = find(doc, dock, c"ru-mitem", Some("Close all to the right"))[0];
        let (x, y) = item_at(doc, right, at);
        ruin_document_pointer_down(doc, x, y, RUIN_BUTTON_PRIMARY);
        ruin_document_pointer_up(doc, x, y, RUIN_BUTTON_PRIMARY);
        frame();
        frame();
        assert_eq!(text(layout), "[B|C|D]");
        assert_eq!(state.asked, ["A", "D", "E"]);

        // Locked, nothing closes: no close buttons.
        state.options.locked = true;
        frame();
        frame();
        assert!(find(doc, dock, c"ru-dock-close", None).is_empty());
        ruin_string_free(layout);
        ruin_im_free(im);
        ruin_document_free(doc);
    }
}
