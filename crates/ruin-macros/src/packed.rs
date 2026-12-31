//! The macro behind `ruin::__packed!`: a text file put in the program, packed as it compiles.

use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::quote;
use syn::LitByteStr;

use crate::page::Input;

pub fn expand(input: TokenStream) -> TokenStream {
    let Input { krate, path } = syn::parse_macro_input!(input as Input);
    // An editor that expands macros by itself may not know the file.
    let Some(source) = path.span().unwrap().local_file() else {
        return quote!(#krate::packed::Packed::plain(include_str!(#path))).into();
    };
    let file = source.parent().unwrap_or(std::path::Path::new("")).join(path.value());
    let text = match std::fs::read_to_string(&file) {
        Ok(text) => text,
        Err(e) => {
            let wrong = syn::Error::new(path.span(), format!("can't read {}: {e}", file.display()));
            return wrong.to_compile_error().into();
        }
    };
    let (len, bytes) = (
        text.len(),
        LitByteStr::new(&ruin_css::packed::pack(&text), Span::call_site()),
    );
    // The constant has it compiled again when the file changes. Nothing reads it, so it isn't in the program.
    quote!({
        const _: &[u8] = include_bytes!(#path);
        #krate::packed::Packed::new(#len, #bytes)
    })
    .into()
}
