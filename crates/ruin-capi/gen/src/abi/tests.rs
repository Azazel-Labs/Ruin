use super::*;

/// The description of `file`'s items, as text, or why it has none.
fn described(file: syn::File) -> Result<String, String> {
    of_items(file.items).map(|d| d.line())
}

#[test]
fn what_a_type_says_takes_no_note() {
    let d = described(syn::parse_quote! {
        /// A page.
        pub struct Doc { x: u32 }
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn doc_free(doc: *mut Doc) {}
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn doc_say(doc: *mut Doc, text: *const c_char, len: usize, out: *mut f32) -> bool { todo!() }
    })
    .expect("describes");
    for part in [
        r#""kind": "handle", "name": "Doc", "docs": "A page.", "free": "doc_free", "threads": "one_at_a_time""#,
        r#"{"name": "doc", "type": {"pointer": "Doc"}, "is": "handle", "null": "ignored"}"#,
        r#"{"name": "doc", "type": {"pointer": "Doc"}, "is": "handle", "null": "refused"}"#,
        r#""is": "string", "count": "len", "null": "empty"}"#,
        r#"{"name": "len", "type": "usize", "is": "count", "of": ["text"]}"#,
        r#"{"name": "out", "type": {"pointer": "f32"}, "is": "value", "direction": "out", "null": "skipped"}"#,
        r#""returns": {"type": "bool", "failure": false}"#,
    ] {
        assert!(d.contains(part), "no {part} in {d}");
    }
}

#[test]
fn what_nothing_says_is_an_error_that_names_the_note() {
    let handle: syn::File = syn::parse_quote! {
        pub struct Doc { x: u32 }
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn doc_free(doc: *mut Doc) {}
    };
    let with = |f: ItemFn| {
        let mut file = handle.clone();
        file.items.push(f.into());
        described(file).expect_err("is an error")
    };
    let e = with(syn::parse_quote! {
        #[unsafe(no_mangle)]
        pub extern "C" fn doc_new() -> *mut Doc { todo!() }
    });
    assert!(e.contains("doc_new") && e.contains("returns(owned)"), "{e}");
    let e = with(syn::parse_quote! {
        #[unsafe(no_mangle)]
        pub extern "C" fn doc_edit(doc: *mut Doc, number: *mut f32) {}
    });
    assert!(e.contains("inout(number)"), "{e}");
    let e = with(syn::parse_quote! {
        #[unsafe(no_mangle)]
        pub extern "C" fn doc_version() -> RuinStr { todo!() }
    });
    assert!(e.contains("RuinStr"), "{e}");
    let e = with(syn::parse_quote! {
        #[unsafe(no_mangle)]
        #[cfg_attr(abi, optional(gone))]
        pub extern "C" fn doc_draw(doc: *mut Doc) {}
    });
    assert!(e.contains("gone"), "{e}");
    let e = described(syn::parse_quote! { pub struct Alone { x: u32 } }).expect_err("nothing frees it");
    assert!(e.contains("scoped"), "{e}");
    let e = described(syn::parse_quote! { pub type Call = Option<unsafe extern "C" fn(data: *mut c_void)>; })
        .expect_err("doesn't say when");
    assert!(e.contains("called(during)"), "{e}");
}

#[test]
fn notes_say_the_rest() {
    let d = described(syn::parse_quote! {
        pub struct Doc { x: u32 }
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn doc_free(doc: *mut Doc) {}
        #[unsafe(no_mangle)]
        #[cfg_attr(abi, returns(owned), free_before(from))]
        pub extern "C" fn doc_copy(from: *const Doc) -> *mut Doc { todo!() }
        #[unsafe(no_mangle)]
        #[cfg_attr(abi, count(pixels = width * 4), inout(pixels), fails(-1))]
        pub extern "C" fn doc_fill(doc: *mut Doc, pixels: *mut u8, width: u32) -> i32 { todo!() }
    })
    .expect("describes");
    for part in [
        r#""is": "handle", "free": "doc_free", "free_before": "from", "failure": null"#,
        r#""is": "array", "count": "width * 4", "direction": "inout", "null": "empty""#,
        r#""returns": {"type": "i32", "failure": -1}"#,
    ] {
        assert!(d.contains(part), "no {part} in {d}");
    }
}

#[test]
fn structs_are_laid_out_as_c_does_on_both_widths() {
    let d = described(syn::parse_quote! {
        #[repr(C)]
        pub struct Rec { pub on: bool, pub at: *const f32, pub count: usize, pub four: [u16; 4], pub last: bool }
        const _: () = assert!(size_of::<Rec>() == 40);
    })
    .expect("describes");
    assert!(
        d.contains(r#""size": {"64": 40, "32": 24}, "align": {"64": 8, "32": 4}, "size_asserted": true"#),
        "{d}"
    );
    assert!(d.contains(r#""is": "array", "count": "count""#), "{d}");
    let wrong = described(syn::parse_quote! {
        #[repr(C)]
        pub struct Rec { pub on: bool }
        const _: () = assert!(size_of::<Rec>() == 4);
    });
    assert!(wrong.is_err());
}

#[test]
fn docs_keep_their_markdown_but_not_rustdocs_links() {
    let lines: Vec<String> = ["See [`RUIN_OK`](crate::RUIN_OK).", "# Safety", "```c", "a[0];", "```"]
        .map(String::from)
        .to_vec();
    assert_eq!(text(&lines), "See `RUIN_OK`.\n# Safety\n```c\na[0];\n```".into());
}

#[test]
fn a_function_that_takes_an_element_says_what_it_is_to_one() {
    let with = |f: ItemFn| {
        let mut file: syn::File = syn::parse_quote! {
            pub type RuinNode = u64;
            pub struct RuinDocument { x: u32 }
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn ruin_document_free(doc: *mut RuinDocument) {}
        };
        file.items.push(f.into());
        described(file)
    };
    let d = with(syn::parse_quote! {
        #[unsafe(no_mangle)]
        #[cfg_attr(abi, optional(before), element(method = move_into))]
        pub extern "C" fn ruin_document_move(doc: *mut RuinDocument, node: RuinNode, parent: RuinNode, before: RuinNode) {}
    })
    .expect("describes");
    assert!(
        d.contains(r#""element": {"param": "node", "method": "move_into"}"#),
        "{d}"
    );
    assert!(
        d.contains(r#"{"name": "before", "type": "RuinNode", "null": "none"}"#),
        "{d}"
    );
    let d = with(syn::parse_quote! {
        #[unsafe(no_mangle)]
        #[cfg_attr(abi, element(set))]
        pub extern "C" fn ruin_document_set_checked(doc: *mut RuinDocument, node: RuinNode, checked: bool) {}
    })
    .expect("describes");
    assert!(d.contains(r#""element": {"param": "node", "set": "checked"}"#), "{d}");
    let d = with(syn::parse_quote! {
        #[unsafe(no_mangle)]
        #[cfg_attr(abi, element(no = "the model's own"))]
        pub extern "C" fn ruin_model_bind(doc: *mut RuinDocument, node: RuinNode) {}
    })
    .expect("describes");
    assert!(!d.contains(r#""element""#), "{d}");
    // Nothing is left out by accident, and a note that says nothing is wrong.
    let e = with(syn::parse_quote! {
        #[unsafe(no_mangle)]
        pub extern "C" fn ruin_document_shake(doc: *mut RuinDocument, node: RuinNode) {}
    })
    .expect_err("has no note");
    assert!(
        e.contains("ruin_document_shake") && e.contains("element(method)"),
        "{e}"
    );
    let e = with(syn::parse_quote! {
        #[unsafe(no_mangle)]
        #[cfg_attr(abi, element(method))]
        pub extern "C" fn ruin_document_shake(doc: *mut RuinDocument) {}
    })
    .expect_err("takes no element");
    assert!(e.contains("RuinNode"), "{e}");
}
