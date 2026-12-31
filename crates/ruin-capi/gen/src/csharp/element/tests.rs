use super::*;

/// What's written for a page's functions `more`.
fn written(more: syn::File) -> Result<String, String> {
    let mut file: syn::File = syn::parse_quote! {
        pub type RuinNode = u64;
        pub const RUIN_NO_NODE: RuinNode = 0;
        pub type RuinStatus = u32;
        pub const RUIN_OK: RuinStatus = 0;
        pub const RUIN_ERROR_NULL: RuinStatus = 1;
        pub type RuinChange = u32;
        pub const RUIN_CHANGE_FAILED: RuinChange = 0;
        pub const RUIN_CHANGED: RuinChange = 1;
        #[repr(C)]
        pub struct RuinStr { pub ptr: *const u8, pub len: usize }
        #[repr(C)]
        pub struct RuinEvent { pub node: RuinNode, pub key: u32, pub id: RuinStr }
        pub struct RuinDocument { x: u32 }
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn ruin_document_free(doc: *mut RuinDocument) {}
    };
    file.items.extend(more.items);
    element(&crate::abi::of_items(file.items).expect("describes"), None)
}

#[test]
fn a_getter_and_its_setter_are_a_property() {
    let all = written(syn::parse_quote! {
        /// Sets the text.
        #[unsafe(no_mangle)]
        #[cfg_attr(abi, element(set))]
        pub unsafe extern "C" fn ruin_document_set_text(doc: *mut RuinDocument, node: RuinNode, text: RuinStr) -> RuinChange { todo!() }
        /// The text. Valid until the next call that takes the document.
        #[unsafe(no_mangle)]
        #[cfg_attr(abi, element(get = text))]
        pub unsafe extern "C" fn ruin_document_text_content(doc: *mut RuinDocument, node: RuinNode) -> RuinStr { todo!() }
    })
    .expect("writes");
    for part in [
        "/// The text.\n",
        "/// To set it: Sets the text.\n",
        "/// In C: `ruin_document_text_content` and `ruin_document_set_text`.\n",
        "        public string Text\n        {\n            get\n            {\n                var doc = Ask();\n",
        "                Answered(\"ruin_document_text_content\");\n                return text;\n",
        "                var textBytes = Utf8.Bytes(value);\n",
        "                    Changed(r, \"ruin_document_set_text\");\n",
        "public readonly partial struct PageEvent\n    {\n        public ulong node => said.node;\n\n        public uint key => said.key;\n",
    ] {
        assert!(all.contains(part), "no {part} in {all}");
    }
    assert!(!all.contains("Valid until"), "the text is a copy: {all}");
}

#[test]
fn what_can_be_left_out_comes_last() {
    let all = written(syn::parse_quote! {
        #[unsafe(no_mangle)]
        #[cfg_attr(abi, optional(invoker), element(method))]
        pub unsafe extern "C" fn ruin_document_show(doc: *mut RuinDocument, user: u32, node: RuinNode, invoker: RuinNode, long: f32) -> RuinChange { todo!() }
        #[unsafe(no_mangle)]
        #[cfg_attr(abi, element(method = move_into))]
        pub unsafe extern "C" fn ruin_document_move(doc: *mut RuinDocument, node: RuinNode, parent: RuinNode) -> RuinStatus { todo!() }
    })
    .expect("writes");
    assert!(
        all.contains("public bool Show(float @long, Element invoker = default, uint user = 1)"),
        "{all}"
    );
    assert!(
        all.contains("RuinNative.ruin_document_show(doc, user, node, OrNone(invoker), @long)"),
        "{all}"
    );
    assert!(all.contains("public void MoveInto(Element parent)"), "{all}");
    assert!(
        all.contains("RuinNative.ruin_document_move(doc, node, Other(parent))"),
        "{all}"
    );
}

#[test]
fn what_is_written_is_the_result() {
    let all = written(syn::parse_quote! {
        #[unsafe(no_mangle)]
        #[cfg_attr(abi, out(x, y), element(get))]
        pub unsafe extern "C" fn ruin_document_offset(doc: *mut RuinDocument, node: RuinNode, x: *mut f32, y: *mut f32) -> RuinStatus { todo!() }
        #[unsafe(no_mangle)]
        #[cfg_attr(abi, element(method))]
        pub unsafe extern "C" fn ruin_document_number(doc: *mut RuinDocument, node: RuinNode, name: RuinStr, out: *mut f32) -> bool { todo!() }
    })
    .expect("writes");
    assert!(all.contains("public (float X, float Y) Offset\n"), "{all}");
    assert!(all.contains("public float? Number(string name)"), "{all}");
    assert!(all.contains("return r ? (float?)@out : null;"), "{all}");
}

#[test]
fn what_it_cant_write_is_an_error() {
    let e = written(syn::parse_quote! {
        #[unsafe(no_mangle)]
        #[cfg_attr(abi, element(method))]
        pub unsafe extern "C" fn ruin_document_fill(doc: *mut RuinDocument, node: RuinNode, names: *const RuinStr, count: usize) -> RuinStatus { todo!() }
    })
    .expect_err("takes an array");
    assert!(e.contains("ruin_document_fill") && e.contains("BY_HAND"), "{e}");
    let e = written(syn::parse_quote! {
        #[unsafe(no_mangle)]
        #[cfg_attr(abi, element(set))]
        pub unsafe extern "C" fn ruin_document_set_size(doc: *mut RuinDocument, node: RuinNode, size: f32) -> RuinChange { todo!() }
    })
    .expect_err("nothing reads it");
    assert!(e.contains("size") && e.contains("element(method)"), "{e}");
}
