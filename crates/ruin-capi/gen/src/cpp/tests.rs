use super::*;

/// What's written for a page's functions `more`.
fn written(more: syn::File) -> String {
    let mut file: syn::File = syn::parse_quote! {
        pub type RuinNode = u64;
        pub type RuinStatus = u32;
        pub const RUIN_OK: RuinStatus = 0;
        pub type RuinChange = u32;
        #[repr(C)]
        pub struct RuinStr { pub ptr: *const u8, pub len: usize }
        #[repr(C)]
        pub struct RuinRect { pub x: f32 }
        pub struct RuinDocument { x: u32 }
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn ruin_document_free(doc: *mut RuinDocument) {}
    };
    file.items.extend(more.items);
    element(&crate::abi::of_items(file.items).expect("describes"), None).expect("writes")
}

#[test]
fn a_property_is_read_by_its_name_and_set_by_set() {
    let all = written(syn::parse_quote! {
        /// Sets the text.
        #[unsafe(no_mangle)]
        #[cfg_attr(abi, element(set))]
        pub unsafe extern "C" fn ruin_document_set_text(doc: *mut RuinDocument, node: RuinNode, text: RuinStr) -> RuinChange { todo!() }
        /// The text.
        #[unsafe(no_mangle)]
        #[cfg_attr(abi, element(get = text))]
        pub unsafe extern "C" fn ruin_document_text_content(doc: *mut RuinDocument, node: RuinNode) -> RuinStr { todo!() }
        #[unsafe(no_mangle)]
        #[cfg_attr(abi, out(x, y), element(get))]
        pub unsafe extern "C" fn ruin_document_offset(doc: *mut RuinDocument, node: RuinNode, x: *mut f32, y: *mut f32) -> RuinStatus { todo!() }
    });
    for part in [
        "    /// The text.\n    ///\n    /// In C: `ruin_document_text_content`.\n    std::string text() const {\n",
        "    bool set_text(RuinText text) const {\n        RuinDocument *doc = page(\"set_text\");\n        if (!doc) return false;\n        \
         return changed(ruin_document_set_text(doc, node_, text));\n    }\n",
        "    struct Offset {\n        float x;\n        float y;\n    };\n",
        "    Offset offset() const {\n",
        "        worked(ruin_document_offset(doc, node_, &at.x, &at.y));\n        return at;\n",
    ] {
        assert!(all.contains(part), "no {part} in {all}");
    }
}

#[test]
fn a_method_says_what_it_takes_and_gives() {
    let all = written(syn::parse_quote! {
        #[unsafe(no_mangle)]
        #[cfg_attr(abi, optional(invoker), element(method))]
        pub unsafe extern "C" fn ruin_document_show(doc: *mut RuinDocument, user: u32, node: RuinNode, invoker: RuinNode, end: f32) -> RuinChange { todo!() }
        #[unsafe(no_mangle)]
        #[cfg_attr(abi, element(method))]
        pub unsafe extern "C" fn ruin_document_number(doc: *mut RuinDocument, node: RuinNode, name: RuinStr, out: *mut f32) -> bool { todo!() }
    });
    for part in [
        "    bool show(float end, Element invoker = {}, uint32_t user = 1) const {\n",
        "        if (!doc || !other(invoker, \"show\", \"invoker\", true)) return false;\n",
        "ruin_document_show(doc, user, node_, invoker, end)",
        "    std::optional<float> number(RuinText name) const {\n",
        "        if (!answered() || !r) return std::nullopt;\n        return out;\n",
    ] {
        assert!(all.contains(part), "no {part} in {all}");
    }
}
