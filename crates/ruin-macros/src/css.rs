//! The `css!` macro: a style sheet written as CSS in Rust, read back to its text, checked and parsed as it compiles;
//! and `include_css!`, the same of a file.
//!
//! Rust splits CSS into tokens of its own (`--ru-accent` is four), so the text is put back together from where
//! each token was written: tokens that touched in the source touch in the sheet, and the rest are a space or a
//! line apart, as they were. The sheet is then parsed as Ruin parses it at run time, and whatever Ruin would
//! leave out (a property it doesn't know, a selector it refuses) is a compile error on the token it starts at. The
//! parsed rules go into the program as bytes the document reads (`ruin::style::compiled`), beside the text.
//!
//! Some CSS doesn't lex as Rust: `2em` and `0.5ex` (a number whose `e` starts an exponent with no digits) and
//! colors like `#3ecf8e` (the same, after the `#`). Those are written with a space, `2 em` and `# "3ecf8e"`,
//! which CSS never means, and joined again. A sheet that's one string literal is taken as it is, and checked.

use crate::dom::{Atoms, Diagnostic, SourceId};
use crate::style::sheet::{Origin, parse_sheet};
use crate::style::{compiled, inline};
use proc_macro::{Delimiter, Span, TokenStream, TokenTree};
use proc_macro2::{Literal, TokenStream as TokenStream2};
use quote::{quote, quote_spanned};

/// `krate; the sheet`: a `&'static CompiledSheet` of the crate at `krate`.
pub fn expand(input: TokenStream) -> TokenStream {
    let (krate, input) = split_crate(input);
    let sheet = Sheet::of(input);
    let text = &sheet.text;
    let (value, diags) = compile(&krate, text, quote!(#text));
    sheet.finish(value, &diags)
}

/// `krate; declarations`: a `&'static CompiledStyle` of the crate at `krate`.
pub fn expand_style(input: TokenStream) -> TokenStream {
    let (krate, input) = split_crate(input);
    let sheet = Sheet::of(input);
    let text = &sheet.text;
    let mut diags = Vec::new();
    let (extra, declarations, version) = match inline::write_inline(text, &mut diags) {
        Ok(w) if diags.is_empty() => (w.extra, w.rules, w.version),
        _ => (String::new(), Vec::new(), ""),
    };
    let declarations = Literal::byte_string(&declarations);
    let value = quote! {{
        static STYLE: #krate::style::CompiledStyle =
            #krate::style::CompiledStyle::new(#text, #extra, #declarations, #version);
        &STYLE
    }};
    sheet.finish(value, &diags)
}

/// `krate; "a.css", "b.css"`: [`expand`] of files, found from the one the macro is called in, one after another.
pub fn expand_files(input: TokenStream) -> TokenStream {
    let (krate, input) = split_crate(input);
    let paths = syn::parse::Parser::parse(
        syn::punctuated::Punctuated::<syn::LitStr, syn::Token![,]>::parse_terminated,
        input,
    );
    let paths = match paths {
        Ok(paths) if !paths.is_empty() => paths,
        Ok(_) => return error(proc_macro2::Span::call_site(), "expected the path of a CSS file"),
        Err(e) => return e.into_compile_error().into(),
    };
    // The literal's file: the call is in `ruin::include_css!`.
    let here = paths[0].span().unwrap().local_file();
    let folder = here.as_deref().and_then(|f| f.parent()).unwrap_or("".as_ref());
    let mut text = String::new();
    // Each file's first byte in `text`, its path as written, and the text it has.
    let mut files = Vec::new();
    let mut names = Vec::new();
    for lit in &paths {
        let path = folder.join(lit.value());
        let css = match std::fs::read_to_string(&path) {
            Ok(css) => css,
            // An editor's analyzer can't say where the file is: the document parses the text there.
            Err(_) if here.is_none() => {
                let paths = paths.iter();
                let text = quote!(::core::concat!(#(::core::include_str!(#paths)),*));
                return constant(&krate, quote!(#text, "", b"", "")).into();
            }
            Err(e) => return error(lit.span(), &format!("can't read `{}`: {e}", path.display())),
        };
        files.push((text.len(), lit));
        text += &css;
        // The path as written, which Rust finds as this did: the program is built again when the file changes.
        names.push(lit);
    }
    let (value, diags) = compile(
        &krate,
        &text,
        quote!(::core::concat!(#(::core::include_str!(#names)),*)),
    );
    let errors = diags.iter().map(|d| {
        let at = d.span.start as usize;
        let (start, lit) = files[files.partition_point(|f| f.0 <= at).saturating_sub(1)];
        let before = &text[start..at];
        let line = before.matches('\n').count() + 1;
        let column = before.rsplit('\n').next().unwrap_or("").chars().count() + 1;
        let message = format!("{}:{line}:{column}: {}", lit.value(), message(d));
        quote_spanned!(lit.span()=> ::core::compile_error!(#message);)
    });
    quote_spanned!(proc_macro2::Span::call_site()=> { #(#errors)* #value }).into()
}

fn error(span: proc_macro2::Span, message: &str) -> TokenStream {
    quote_spanned!(span=> ::core::compile_error!(#message)).into()
}

/// The crate's path, up to the first `;`, and what's after it.
fn split_crate(input: TokenStream) -> (TokenStream2, TokenStream) {
    let mut tokens = input.into_iter();
    let krate: TokenStream = tokens
        .by_ref()
        .take_while(|t| !matches!(t, TokenTree::Punct(p) if p.as_char() == ';'))
        .collect();
    (krate.into(), tokens.collect())
}

/// `text` as the document parses it, as the expression of a `&'static CompiledSheet` whose text is the expression
/// `written`; and what it would leave out.
fn compile(krate: &TokenStream2, text: &str, written: TokenStream2) -> (TokenStream2, Vec<Diagnostic>) {
    let mut diags = Vec::new();
    let mut atoms = Atoms::default();
    let sheet = parse_sheet(text, SourceId(0), 0, Origin::Author, &mut atoms, &mut diags);
    let (extra, rules, version) = match compiled::write(text, &sheet, &atoms) {
        Ok(w) if diags.is_empty() => (w.extra, w.rules, w.version),
        // No version reads these: the document parses the text.
        _ => (String::new(), Vec::new(), ""),
    };
    let rules = Literal::byte_string(&rules);
    (constant(krate, quote!(#written, #extra, #rules, #version)), diags)
}

/// The sheet `CompiledSheet::new` makes of `parts`. As a constant's value and not a `const` block, so that where a
/// `&str` is wanted it's dereferenced after, as the program runs: that can't be done in a constant.
fn constant(krate: &TokenStream2, parts: TokenStream2) -> TokenStream2 {
    quote! {{
        const SHEET: &#krate::style::CompiledSheet = &#krate::style::CompiledSheet::new(#parts);
        SHEET
    }}
}

pub(crate) fn message(d: &Diagnostic) -> String {
    match &d.help {
        Some(help) => format!("{} ({})\nhelp: {help}", d.message, d.code),
        None => format!("{} ({})", d.message, d.code),
    }
}

/// The sheet's text as it's put back together, and where in the source each piece of it came from.
#[derive(Default)]
struct Sheet {
    text: String,
    /// Each piece's first byte in `text`, in order, and the token it was.
    pieces: Vec<(u32, Span)>,
    /// Where the last piece ended in the source.
    end: Option<Span>,
}

impl Sheet {
    /// What a macro was given: CSS as Rust's tokens, or as one string.
    fn of(input: TokenStream) -> Sheet {
        let mut sheet = Sheet::default();
        match syn::parse::<syn::LitStr>(input.clone()) {
            Ok(lit) => {
                sheet.text = lit.value();
                sheet.pieces.push((0, lit.span().unwrap()));
            }
            Err(_) => sheet.stream(input),
        }
        sheet
    }

    /// `value`, with an error for each of `diags` where it was written.
    fn finish(&self, value: TokenStream2, diags: &[Diagnostic]) -> TokenStream {
        let text = &self.text;
        let errors = diags.iter().map(|d| {
            let span = proc_macro2::Span::from(self.span_at(d.span.start));
            let mut message = message(d);
            if self.pieces.len() == 1 {
                // One string: say where in it.
                let line = text[..d.span.start as usize].matches('\n').count() + 1;
                message = format!("line {line} of the sheet: {message}");
            }
            quote_spanned!(span=> ::core::compile_error!(#message);)
        });
        quote_spanned!(proc_macro2::Span::call_site()=> { #(#errors)* #value }).into()
    }

    fn stream(&mut self, input: TokenStream) {
        let tokens: Vec<TokenTree> = input.into_iter().collect();
        let mut i = 0;
        while i < tokens.len() {
            match &tokens[i] {
                TokenTree::Group(g) => {
                    let (open, close) = match g.delimiter() {
                        Delimiter::Parenthesis => ("(", ")"),
                        Delimiter::Brace => ("{", "}"),
                        Delimiter::Bracket => ("[", "]"),
                        Delimiter::None => ("", ""),
                    };
                    if !open.is_empty() {
                        self.piece(open, g.span_open());
                    }
                    self.stream(g.stream());
                    if !close.is_empty() {
                        self.piece(close, g.span_close());
                    }
                }
                TokenTree::Ident(id) => {
                    let text = id.to_string();
                    // `2 em`: a length Rust can't read as tokens.
                    let number = matches!(i.checked_sub(1).and_then(|j| tokens.get(j)),
                        Some(TokenTree::Literal(n)) if n.to_string().starts_with(|c: char| c.is_ascii_digit()));
                    if number && matches!(text.as_str(), "em" | "ex") {
                        self.glue(&text, id.span());
                    } else {
                        self.piece(&text, id.span());
                    }
                }
                TokenTree::Punct(p) => {
                    // `# "3ecf8e"`: a color Rust can't read as tokens (a digit, then an `e` that isn't an exponent).
                    // The space is Rust 2024's, which keeps `#"..."` for itself; CSS has no `#` before a string.
                    if let (Some(TokenTree::Literal(lit)), '#') = (tokens.get(i + 1), p.as_char()) {
                        let s = lit.to_string();
                        if let Some(hex) = s.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
                            self.piece("#", p.span());
                            self.glue(hex, lit.span());
                            i += 2;
                            continue;
                        }
                    }
                    self.piece(&p.as_char().to_string(), p.span());
                }
                TokenTree::Literal(lit) => {
                    let text = lit.span().source_text().unwrap_or_else(|| lit.to_string());
                    self.piece(&text, lit.span());
                }
            }
            i += 1;
        }
    }

    /// Adds a token's text: right after the last one if they touched in the source, else after a space, or a line
    /// break if it was on a later line.
    fn piece(&mut self, text: &str, span: Span) {
        if let Some(end) = self.end {
            if span.start().line() > end.line() {
                self.text.push('\n');
            } else if !touch(end, span) {
                self.text.push(' ');
            }
        }
        self.pieces.push((self.text.len() as u32, span));
        self.text.push_str(text);
        self.end = Some(span.end());
    }

    /// Adds a token's text right after the last one's, wherever it was written.
    fn glue(&mut self, text: &str, span: Span) {
        self.pieces.push((self.text.len() as u32, span));
        self.text.push_str(text);
        self.end = Some(span.end());
    }

    /// The token the byte at `at` of the text came from.
    fn span_at(&self, at: u32) -> Span {
        let i = self.pieces.partition_point(|&(start, _)| start <= at);
        self.pieces
            .get(i.saturating_sub(1))
            .map_or_else(Span::call_site, |&(_, span)| span)
    }
}

/// Whether `b` starts where `a` ends.
fn touch(a: Span, b: Span) -> bool {
    let (a, b) = (a.end(), b.start());
    a.line() == b.line() && a.column() == b.column()
}
