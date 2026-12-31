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
    elements(&crate::abi::of_items(file.items).expect("describes")).expect("writes")
}

#[test]
fn a_property_is_a_field_with_what_reads_and_sets_it() {
    let all = written(syn::parse_quote! {
        /// Sets the text.
        #[unsafe(no_mangle)]
        #[cfg_attr(abi, element(set))]
        pub unsafe extern "C" fn ruin_document_set_text(doc: *mut RuinDocument, node: RuinNode, text: RuinStr) -> RuinChange { todo!() }
        /// The text. Valid until the next call that takes the document.
        #[unsafe(no_mangle)]
        #[cfg_attr(abi, element(get = text))]
        pub unsafe extern "C" fn ruin_document_text_content(doc: *mut RuinDocument, node: RuinNode) -> RuinStr { todo!() }
        #[unsafe(no_mangle)]
        #[cfg_attr(abi, out(x, y), element(get))]
        pub unsafe extern "C" fn ruin_document_offset(doc: *mut RuinDocument, node: RuinNode, x: *mut f32, y: *mut f32) -> RuinStatus { todo!() }
    });
    for part in [
        "--- The text. In C: `ruin_document_text_content` and `ruin_document_set_text`.\n---@field text string\n",
        "    function get:text()\n        local r = C.ruin_document_text_content(h.ask(self), self.node)\n",
        "    function set:text(text)\n        text = h.string(text, \"text\", false)\n",
        "        local r = C.ruin_document_set_text(h.raw(self), self.node, h.view(text))\n        h.changed(r)\n",
        "---@field offset { x: number, y: number }\n",
        "        return { x = x[0], y = y[0] }\n",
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
        #[unsafe(no_mangle)]
        #[cfg_attr(abi, out(across, down), element(method))]
        pub unsafe extern "C" fn ruin_document_at(doc: *mut RuinDocument, node: RuinNode, across: *mut f32, down: *mut RuinRect) -> RuinStatus { todo!() }
    });
    for part in [
        "    ---@param end_ number\n    ---@param invoker? ruin.Element\n    ---@param user? integer whose doing",
        "    ---@return boolean changed\n    function method:show(end_, invoker, user)\n        h.check(end_, \"end\", \"number\")\n",
        "C.ruin_document_show(h.raw(self), user or 1, self.node, h.other(self, invoker, \"invoker\", true), end_)\n",
        "    ---@return number?\n    function method:number(name)\n",
        "        if r then\n            return out[0]\n        end\n",
        "    ---@return number across\n    ---@return ffi.cdata* down\n    function method:at()\n        local across = ffi.new \"float[1]\"\n        \
         local down = ffi.new \"RuinRect\"\n",
        "        return across[0], down\n",
    ] {
        assert!(all.contains(part), "no {part} in {all}");
    }
}
