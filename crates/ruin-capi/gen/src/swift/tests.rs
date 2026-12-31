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
        pub struct RuinDocument { x: u32 }
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn ruin_document_free(doc: *mut RuinDocument) {}
    };
    file.items.extend(more.items);
    element(&crate::abi::of_items(file.items).expect("describes"), None).expect("writes")
}

#[test]
fn a_property_is_set_where_it_can_be() {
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
        "    /// The text.\n    ///\n    /// In C: `ruin_document_text_content`.\n    ///\n    /// To set it:\n    /// Sets the text.\n",
        "    public var text: String {\n        get {\n            ruin_clear_last_error()\n",
        "        nonmutating set {\n            ruin_clear_last_error()\n            \
         _ = changed(Self.with(newValue) { text in ruin_document_set_text(document, node, text) })\n",
        "    public var offset: (x: Float, y: Float) {\n",
        "        worked(ruin_document_offset(document, node, &x, &y))\n        return (x: x, y: y)\n",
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
        #[cfg_attr(abi, element(method = has_class_id))]
        pub unsafe extern "C" fn ruin_document_has(doc: *mut RuinDocument, node: RuinNode, id: u32, name: RuinStr) -> bool { todo!() }
        #[unsafe(no_mangle)]
        #[cfg_attr(abi, element(method))]
        pub unsafe extern "C" fn ruin_document_scroll(doc: *mut RuinDocument, node: RuinNode, x: f32, y: f32) -> RuinStatus { todo!() }
        #[unsafe(no_mangle)]
        #[cfg_attr(abi, element(method))]
        pub unsafe extern "C" fn ruin_document_number(doc: *mut RuinDocument, node: RuinNode, name: RuinStr, out: *mut f32) -> bool { todo!() }
    });
    for part in [
        "    @discardableResult\n    public func show(_ end: Float, invoker: RuinElement? = nil, user: UInt32 = 1) -> Bool {\n",
        "        guard ready(\"show\", invoker, \"invoker\") else { return false }\n",
        "ruin_document_show(document, user, node, invoker?.node ?? RUIN_NO_NODE, end)",
        // What's only asked has to be used.
        "`.\n    public func hasClassID(_ id: UInt32, name: String) -> Bool {\n",
        "    public func scroll(x: Float, y: Float) {\n",
        "    public func number(_ name: String) -> Float? {\n",
        "        return answered() && r ? out : nil\n",
    ] {
        assert!(all.contains(part), "no {part} in {all}");
    }
}
