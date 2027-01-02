//! `#[derive(Bind)]` and `#[calls]`: a struct whose fields and methods a page names (`ruin::bind::PageOf`).

use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::ext::IdentExt as _;
use syn::{Data, DeriveInput, Error, Fields, FnArg, Ident, ImplItem, ImplItemFn, ItemImpl, Result, ReturnType, Type};

pub(crate) fn expand(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    syn::parse(input)
        .and_then(|input| derive(&input))
        .unwrap_or_else(|e| e.to_compile_error())
        .into()
}

/// The `impl`, as it was, with what a page can call of it after.
pub(crate) fn calls(args: proc_macro::TokenStream, input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let whole = TokenStream::from(input.clone());
    let found = if args.is_empty() {
        syn::parse(input).and_then(|i| found(&i))
    } else {
        Err(Error::new(Span::call_site(), "`#[calls]` takes nothing"))
    };
    let found = found.unwrap_or_else(|e| e.to_compile_error());
    quote!(#whole #found).into()
}

/// Ruin, as the crate being compiled has it: its own dependency, or an engine integration's.
fn ruin() -> TokenStream {
    let manifest = std::env::var_os("CARGO_MANIFEST_DIR")
        .and_then(|dir| std::fs::read_to_string(std::path::Path::new(&dir).join("Cargo.toml")).ok())
        .unwrap_or_default();
    match through(&manifest) {
        Some(by) => {
            let by = Ident::new(by, Span::call_site());
            quote!(::#by::ruin)
        }
        None => quote!(::ruin),
    }
}

/// The integration a crate with this `Cargo.toml` has Ruin through, when it has no `ruin` of its own.
fn through(manifest: &str) -> Option<&'static str> {
    let has = |name: &str| {
        // Whether these lines are dependencies: `ruin` under `[patch.crates-io]` isn't one.
        let mut listed = false;
        let lines = manifest.lines().map(|l| l.split('#').next().unwrap_or(l).trim());
        lines.into_iter().any(|line| {
            if let Some(table) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                listed = table.ends_with("dependencies") && !table.starts_with("workspace.");
                // `[dependencies.ruin]`.
                return table
                    .strip_suffix(name)
                    .is_some_and(|t| t.ends_with("dependencies.") && !t.starts_with("workspace."));
            }
            // `ruin = "1"`, `ruin.workspace = true`.
            listed
                && line
                    .strip_prefix(name)
                    .is_some_and(|rest| rest.trim_start().starts_with(['=', '.']))
        })
    };
    if has("ruin") {
        return None;
    }
    ["bevy_ruin", "macroquad_ruin"].into_iter().find(|by| has(by))
}

fn derive(input: &DeriveInput) -> Result<TokenStream> {
    let ruin = ruin();
    let name = &input.ident;
    if let Some(p) = input.generics.params.first() {
        return Err(Error::new_spanned(p, "`Bind` is for a type without parameters"));
    }
    let methods = match &input.data {
        Data::Struct(data) => match &data.fields {
            // A wrapper is what's in it.
            Fields::Unnamed(f) if f.unnamed.len() == 1 => quote! {
                fn data(&self) -> #ruin::bind::Data { #ruin::bind::Bind::data(&self.0) }
                fn is(&self, data: &#ruin::bind::Data) -> bool { #ruin::bind::Bind::is(&self.0, data) }
                fn take(&mut self, value: &#ruin::bind::Value) -> bool { #ruin::bind::Bind::take(&mut self.0, value) }
            },
            Fields::Unnamed(f) => {
                return Err(Error::new_spanned(
                    f,
                    "a page reads fields by their names: give them names",
                ));
            }
            fields => struct_methods(fields),
        },
        Data::Enum(data) => {
            if let Some(v) = data.variants.iter().find(|v| !matches!(v.fields, Fields::Unit)) {
                return Err(Error::new_spanned(
                    v,
                    "a page reads an enum as its variant's name, which has no fields",
                ));
            }
            let variants: Vec<_> = data.variants.iter().map(|v| &v.ident).collect();
            let names: Vec<_> = variants.iter().map(|v| v.unraw().to_string()).collect();
            quote! {
                fn data(&self) -> #ruin::bind::Data {
                    #ruin::bind::Bind::data(match self { #(Self::#variants => &#names,)* })
                }
                fn is(&self, data: &#ruin::bind::Data) -> bool {
                    #ruin::bind::Bind::is(match self { #(Self::#variants => &#names,)* }, data)
                }
                fn take(&mut self, value: &#ruin::bind::Value) -> bool {
                    match value.to_string().as_str() {
                        #(#names => *self = Self::#variants,)*
                        _ => return false,
                    }
                    true
                }
                fn made_of(value: &#ruin::bind::Value) -> ::std::option::Option<Self> {
                    match value.to_string().as_str() {
                        #(#names => ::std::option::Option::Some(Self::#variants),)*
                        _ => ::std::option::Option::None,
                    }
                }
            }
        }
        Data::Union(data) => return Err(Error::new(data.union_token.span, "`Bind` is for a struct or an enum")),
    };
    let called = name.unraw().to_string();
    let game = matches!(&input.data, Data::Struct(_)).then(|| {
        quote! {
            #[automatically_derived]
            impl #ruin::bind::Game for #name {
                const NAME: &'static str = #called;
                fn calls() -> &'static [#ruin::bind::Call<Self>] {
                    #[allow(unused_imports)]
                    use #ruin::bind::probe::NoCalls as _;
                    #ruin::bind::probe::Type::<#name>(::std::marker::PhantomData).calls()
                }
            }
        }
    });
    // What markup has of an enum is its name, `mood('Angry')`, so a method can take one made of that.
    let named = match &input.data {
        Data::Enum(data) => {
            let variants: Vec<_> = data.variants.iter().map(|v| &v.ident).collect();
            let names = variants.iter().map(|v| v.unraw().to_string());
            Some(quote! {
                #[automatically_derived]
                impl #ruin::bind::Argument for #name {
                    fn from_data(value: &#ruin::bind::Data) -> ::std::option::Option<Self> {
                        let #ruin::bind::Data::Str(name) = value else { return ::std::option::Option::None };
                        match name.as_str() {
                            #(#names => ::std::option::Option::Some(Self::#variants),)*
                            _ => ::std::option::Option::None,
                        }
                    }
                }
            })
        }
        _ => None,
    };
    Ok(quote! {
        #[automatically_derived]
        impl #ruin::bind::Bind for #name {
            #methods
            fn own(&self) -> ::std::option::Option<::std::boxed::Box<dyn ::std::any::Any>> {
                #[allow(unused_imports)]
                use #ruin::bind::probe::NotCloned as _;
                #ruin::bind::probe::Of(self).cloned()
            }
        }
        #game
        #named
    })
}

fn struct_methods(fields: &Fields) -> TokenStream {
    let ruin = ruin();
    let fields: Vec<&Ident> = fields.iter().filter_map(|f| f.ident.as_ref()).collect();
    let names = fields.iter().map(|f| f.unraw().to_string());
    let at: Vec<usize> = (0..fields.len()).collect();
    quote! {
        fn data(&self) -> #ruin::bind::Data { #ruin::bind::record(self) }
        fn is(&self, data: &#ruin::bind::Data) -> bool { #ruin::bind::is_record(self, data) }
        fn fields(&self) -> &'static [&'static str] { &[#(#names),*] }
        fn field(&self, i: usize) -> ::std::option::Option<&dyn #ruin::bind::Bind> {
            #[allow(unused_imports)]
            use #ruin::bind::probe::NotBound as _;
            match i {
                #(#at => #ruin::bind::probe::Of(&self.#fields).bound(),)*
                _ => ::std::option::Option::None,
            }
        }
        fn field_mut(&mut self, i: usize) -> ::std::option::Option<&mut dyn #ruin::bind::Bind> {
            #[allow(unused_imports)]
            use #ruin::bind::probe::NotBound as _;
            match i {
                #(#at => #ruin::bind::probe::Of(&mut self.#fields).bound_mut(),)*
                _ => ::std::option::Option::None,
            }
        }
    }
}

fn found(input: &ItemImpl) -> Result<TokenStream> {
    let ruin = ruin();
    if let Some((_, path, _)) = &input.trait_ {
        return Err(Error::new_spanned(
            path,
            "`#[calls]` is for a type's own `impl`, not a trait's",
        ));
    }
    if let Some(p) = input.generics.params.first() {
        return Err(Error::new_spanned(p, "`#[calls]` is for a type without parameters"));
    }
    let name = &input.self_ty;
    let calls = input.items.iter().filter_map(|item| match item {
        ImplItem::Fn(f) => call(f, &ruin),
        _ => None,
    });
    Ok(quote! {
        #[automatically_derived]
        impl #ruin::bind::HasCalls for #name {
            const CALLS: &'static [#ruin::bind::Call<Self>] = &[#(#calls),*];
        }
    })
}

/// What a page can do with a method: nothing, for one that's generic, `async`, `unsafe` or uses its `self` up.
fn call(f: &ImplItemFn, ruin: &TokenStream) -> Option<TokenStream> {
    let sig = &f.sig;
    if !sig.generics.params.is_empty() || sig.asyncness.is_some() || sig.unsafety.is_some() || sig.variadic.is_some() {
        return None;
    }
    let mut inputs = sig.inputs.iter().peekable();
    let receiver = match inputs.peek() {
        Some(FnArg::Receiver(r)) => {
            // `&self` and `&mut self`, and no other type of self.
            if r.reference.is_none() || r.colon_token.is_some() {
                return None;
            }
            inputs.next();
            Some(r.mutability.is_some())
        }
        _ => None,
    };
    let method = &sig.ident;
    let name = method.unraw().to_string();
    let (mut takes, mut given, mut written) = (Vec::new(), Vec::new(), Vec::new());
    match receiver {
        Some(true) => written.push("&mut self".to_owned()),
        Some(false) => written.push("&self".to_owned()),
        None => {}
    }
    for (i, arg) in inputs.enumerate() {
        let FnArg::Typed(arg) = arg else { return None };
        let a = Ident::new(&format!("a{i}"), Span::mixed_site());
        let (ty, pass) = match &*arg.ty {
            Type::ImplTrait(_) => return None,
            // Text is made for the call.
            Type::Reference(r) if r.mutability.is_none() && is_str(&r.elem) => {
                (quote!(::std::string::String), quote!(&#a))
            }
            // One of the program's own, `&Item`.
            Type::Reference(r) if r.mutability.is_none() && matches!(&*r.elem, Type::Path(_)) => {
                let elem = &r.elem;
                (quote!(::std::boxed::Box<#elem>), quote!(&#a))
            }
            Type::Reference(_) => return None,
            ty => (quote!(#ty), quote!(#a)),
        };
        let asked = match &*arg.ty {
            Type::Reference(r) if !is_str(&r.elem) => {
                let elem = &r.elem;
                quote!(#ruin::bind::probe::Borrowed::<#elem>)
            }
            _ => quote!(#ruin::bind::probe::Type::<#ty>),
        };
        let said = tidy(&arg.ty);
        written.push(format!("{}: {said}", tidy(&arg.pat)));
        takes.push(quote! {
            let #a: #ty = match #asked(::std::marker::PhantomData).argument(args.get(#i)) {
                ::std::option::Option::Some(v) => v,
                ::std::option::Option::None => {
                    return ::std::result::Result::Err(#ruin::bind::wrong(args.get(#i), #said));
                }
            };
        });
        given.push(pass);
    }
    let gives = match &sig.output {
        ReturnType::Default => None,
        ReturnType::Type(_, ty) => Some(&**ty),
    };
    let written = format!(
        "fn {name}({}){}",
        written.join(", "),
        gives.map_or(String::new(), |g| format!(" -> {}", tidy(g)))
    );
    let uses = quote! {
        #[allow(unused_imports)]
        use #ruin::bind::probe::{NoAnswer as _, NoOutcome as _, NotArgument as _, NotBound as _, NotSized as _};
    };
    let count = takes.len();
    let handler = quote! {
        |of, args| {
            #uses
            let _ = args;
            #(#takes)*
            #ruin::bind::probe::Of(of.#method(#(#given),*)).outcome()
        }
    };
    let run = match (receiver, gives) {
        (Some(false), Some(_)) if takes.is_empty() => {
            quote! {
                Value(|of, to| {
                    #uses
                    let value = of.#method();
                    if let ::std::option::Option::Some(value) = #ruin::bind::probe::Of(&value).bound() {
                        to(value);
                    }
                })
            }
        }
        (Some(false), Some(_)) => quote! {
            Asked(
                |of, args| {
                    #uses
                    #(#takes)*
                    #ruin::bind::probe::Of(of.#method(#(#given),*)).answer()
                },
                #handler,
            )
        },
        (Some(_), _) => quote! { Handler(#handler) },
        (None, _) => quote! {
            Function(|args| {
                #uses
                let _ = args;
                #(#takes)*
                #ruin::bind::probe::Of(Self::#method(#(#given),*)).answer()
            })
        },
    };
    let cfgs = f.attrs.iter().filter(|a| a.path().is_ident("cfg"));
    Some(quote! {
        #(#cfgs)*
        #ruin::bind::Call { name: #name, written: #written, takes: #count, run: #ruin::bind::CallRun::#run }
    })
}

fn is_str(ty: &Type) -> bool {
    matches!(ty, Type::Path(p) if p.path.is_ident("str"))
}

/// Code as people write it: `Vec<Item>`, and not `Vec < Item >`.
fn tidy(code: &impl quote::ToTokens) -> String {
    let mut out = String::new();
    for word in quote!(#code).to_string().split(' ') {
        let names = |c: char| c.is_alphanumeric() || c == '_' || c == '\'';
        if out.ends_with(',') || (out.ends_with(names) && word.starts_with(names)) {
            out.push(' ');
        }
        out.push_str(word);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::through;

    #[test]
    fn ruin_is_found_through_an_engines_crate() {
        assert_eq!(through("[dependencies]\nruin = \"1\"\nbevy_ruin = \"1\""), None);
        assert_eq!(through("[dependencies]\nruin.workspace = true"), None);
        assert_eq!(through("[dependencies.ruin]\nversion = \"1\""), None);
        assert_eq!(
            through("[dependencies]\nbevy_ruin = { path = \"crates/bevy_ruin\" }"),
            Some("bevy_ruin")
        );
        assert_eq!(
            through("[package]\nname = \"ruin-like\"\n[dependencies.macroquad_ruin]"),
            Some("macroquad_ruin")
        );
        // Which Ruin `macroquad_ruin` is built with isn't a dependency of the game's own.
        assert_eq!(
            through("[dependencies]\nmacroquad_ruin = \"1\"\n[patch.crates-io]\nruin = { path = \"ruin\" }"),
            Some("macroquad_ruin")
        );
        assert_eq!(
            through("[workspace.dependencies]\nruin = \"1\"\n[dependencies]\nbevy_ruin = \"1\""),
            Some("bevy_ruin")
        );
        assert_eq!(
            through("[target.'cfg(windows)'.dependencies]\nruin = \"1\"\nbevy_ruin = \"1\""),
            None
        );
        assert_eq!(through(""), None);
    }
}
