//! The `page!` macro: a page's file and its style sheets put in the program, cooked as it compiles.

use std::path::Path;

use crate::dom::diag::{Severity, render_text};
use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::{LitByteStr, LitStr, Token};

/// `$crate; "path"`
pub(crate) struct Input {
    pub krate: proc_macro2::TokenStream,
    pub path: LitStr,
}

impl Parse for Input {
    fn parse(input: ParseStream<'_>) -> syn::Result<Input> {
        let mut krate = proc_macro2::TokenStream::new();
        while !input.peek(Token![;]) {
            krate.extend([input.parse::<proc_macro2::TokenTree>()?]);
        }
        input.parse::<Token![;]>()?;
        Ok(Input {
            krate,
            path: input.parse()?,
        })
    }
}

pub fn expand(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as Input);
    page(&input).unwrap_or_else(|e| e.to_compile_error()).into()
}

fn page(Input { krate, path }: &Input) -> syn::Result<proc_macro2::TokenStream> {
    let wrong = |message: String| syn::Error::new(path.span(), message);
    let name = path.value();
    // An editor that expands macros by itself may not know the file: the page is parsed then.
    let Some(source) = path.span().unwrap().local_file() else {
        return Ok(quote!(#krate::cook::embedded(#path, include_str!(#path), &[], &[])));
    };
    let folder = source.parent().unwrap_or(Path::new("")).join(&name);
    let html = std::fs::read_to_string(&folder).map_err(|e| wrong(format!("can't read {}: {e}", folder.display())))?;
    let folder = folder.parent().unwrap_or(Path::new(""));
    // The sheets' files, as the source would name them.
    let beside = Path::new(&name).parent().unwrap_or(Path::new(""));
    let mut sheets = Vec::new();
    let made = ruin_css::cook::page(&name, &html, |href| {
        let css = std::fs::read_to_string(folder.join(href)).map_err(|e| e.to_string())?;
        if !sheets.iter().any(|(h, _)| h == href) {
            let file = beside.join(href).display().to_string().replace('\\', "/");
            sheets.push((href.to_owned(), LitStr::new(&file, path.span())));
        }
        Ok(css)
    });
    let is_error = |d: &&crate::dom::Diagnostic| d.severity == Severity::Error;
    let errors: Vec<_> = made.diagnostics.iter().filter(is_error).cloned().collect();
    if !errors.is_empty() {
        return Err(wrong(render_text(&errors, &made.sources).trim_end().to_owned()));
    }
    let cooked = LitByteStr::new(&made.bytes, Span::call_site());
    let sheets = sheets.iter().map(|(href, file)| quote!((#href, include_str!(#file))));
    Ok(quote!(#krate::cook::embedded(#path, include_str!(#path), &[#(#sheets),*], #cooked)))
}
