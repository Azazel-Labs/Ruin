//! `#[derive(Inspect)]`: a struct's fields as a property grid's rows, an enum's variants as a picker.

use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::parse::ParseStream;
use syn::spanned::Spanned as _;
use syn::{
    Attribute, Data, DataEnum, DeriveInput, Error, Expr, Field, Fields, Ident, LitInt, LitStr, Member, Result, Token,
};

pub(crate) fn expand(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    syn::parse(input)
        .and_then(|input| derive(&input))
        .unwrap_or_else(|e| e.to_compile_error())
        .into()
}

fn derive(input: &DeriveInput) -> Result<TokenStream> {
    let mut default = false;
    options(&input.attrs, |name, _| {
        default |= name == "default";
        match name.to_string().as_str() {
            "default" => Ok(()),
            _ => Err(Error::new(name.span(), "on a type, `inspect` takes `default`")),
        }
    })?;
    let methods = match &input.data {
        Data::Enum(data) if default => {
            return Err(Error::new(
                data.enum_token.span,
                "`#[inspect(default)]` is for a struct",
            ));
        }
        Data::Enum(data) => picker(data)?,
        Data::Struct(data) => match &data.fields {
            Fields::Unnamed(f) if f.unnamed.len() == 1 && !default && f.unnamed[0].attrs.is_empty() => wrapper(),
            fields => rows(fields, default)?,
        },
        Data::Union(data) => {
            return Err(Error::new(
                data.union_token.span,
                "`Inspect` is for a struct or an enum",
            ));
        }
    };
    let mut generics = input.generics.clone();
    for p in generics.type_params_mut() {
        p.bounds.push(syn::parse_quote!(::ruin::im::Inspect));
    }
    let name = &input.ident;
    let (generics, types, bounds) = generics.split_for_impl();
    Ok(quote! {
        #[automatically_derived]
        impl #generics ::ruin::im::Inspect for #name #types #bounds { #methods }
    })
}

/// Hands each option of the `#[inspect(..)]` attributes to `take`, at its value when it has one.
fn options(attrs: &[Attribute], mut take: impl FnMut(&Ident, ParseStream<'_>) -> Result<()>) -> Result<()> {
    for a in attrs.iter().filter(|a| a.path().is_ident("inspect")) {
        a.parse_args_with(|input: ParseStream<'_>| {
            while !input.is_empty() {
                let name: Ident = input.parse()?;
                take(&name, input)?;
                if !input.is_empty() {
                    input.parse::<Token![,]>()?;
                }
            }
            Ok(())
        })?;
    }
    Ok(())
}

/// The value after an option's `=`.
fn value<T: syn::parse::Parse>(input: ParseStream<'_>) -> Result<T> {
    input.parse::<Token![=]>()?;
    input.parse()
}

/// The first paragraph of a doc comment, on one line.
fn doc_comment(attrs: &[Attribute]) -> Option<String> {
    let mut out = String::new();
    for a in attrs.iter().filter(|a| a.path().is_ident("doc")) {
        let syn::Meta::NameValue(m) = &a.meta else { continue };
        let Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(s), ..
        }) = &m.value
        else {
            continue;
        };
        let text = s.value();
        for line in text.lines().map(str::trim) {
            match (line.is_empty(), out.is_empty()) {
                (true, true) => {}
                (true, false) => return Some(out),
                (false, first) => {
                    if !first {
                        out.push(' ');
                    }
                    // Code's backticks mean nothing in a tooltip.
                    out.extend(line.chars().filter(|&c| c != '`'));
                }
            }
        }
        if text.trim().is_empty() && !out.is_empty() {
            break;
        }
    }
    (!out.is_empty()).then_some(out)
}

/// `shadow_bias` and `ShadowBias` as "Shadow bias".
fn title(name: &str) -> String {
    let name = name.trim_start_matches("r#").trim_matches('_');
    let mut out = String::new();
    let chars: Vec<char> = name.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        let next_lower = chars.get(i + 1).is_some_and(|c| c.is_lowercase());
        let starts = i > 0 && c.is_uppercase() && (chars[i - 1].is_lowercase() || next_lower);
        if c == '_' || starts {
            out.push(' ');
        }
        match c {
            '_' => {}
            // An acronym (`HTTPServer`) stays one.
            _ if i == 0 => out.extend(c.to_uppercase()),
            _ if starts && next_lower => out.extend(c.to_lowercase()),
            _ => out.push(c),
        }
    }
    out
}

/// A struct with one unnamed field: that field.
fn wrapper() -> TokenStream {
    quote! {
        #[track_caller]
        fn inspect(&mut self, ui: &mut ::ruin::im::Ui<'_>) -> ::ruin::im::Response {
            ::ruin::im::Inspect::inspect(&mut self.0, ui)
        }
        #[track_caller]
        fn inspect_with(
            &mut self,
            ui: &mut ::ruin::im::Ui<'_>,
            options: &::ruin::im::InspectOptions,
        ) -> ::ruin::im::Response {
            ::ruin::im::Inspect::inspect_with(&mut self.0, ui, options)
        }
        fn has_rows(&self) -> bool {
            ::ruin::im::Inspect::has_rows(&self.0)
        }
        #[track_caller]
        fn rows(&mut self, ui: &mut ::ruin::im::Ui<'_>) -> bool {
            ::ruin::im::Inspect::rows(&mut self.0, ui)
        }
        fn copies(&self) -> bool {
            ::ruin::im::Inspect::copies(&self.0)
        }
        fn to_text(&self) -> ::std::string::String {
            ::ruin::im::Inspect::to_text(&self.0)
        }
        fn set_text(&mut self, text: &str) -> bool {
            ::ruin::im::Inspect::set_text(&mut self.0, text)
        }
        fn list(&mut self) -> ::std::option::Option<&mut dyn ::ruin::im::InspectList> {
            ::ruin::im::Inspect::list(&mut self.0)
        }
    }
}

/// An enum: a picker of its variants.
fn picker(data: &DataEnum) -> Result<TokenStream> {
    let (mut variants, mut names) = (Vec::new(), Vec::new());
    for v in &data.variants {
        if !matches!(v.fields, Fields::Unit) {
            let why = "`Inspect` makes a picker of an enum, whose variants can't have fields: write the impl by hand";
            return Err(Error::new(v.fields.span(), why));
        }
        let mut name = title(&v.ident.to_string());
        options(&v.attrs, |option, input| match option.to_string().as_str() {
            "name" => value::<LitStr>(input).map(|n| name = n.value()),
            _ => Err(Error::new(
                option.span(),
                "on a variant, `inspect` takes `name = \"...\"`",
            )),
        })?;
        variants.push(&v.ident);
        names.push(name);
    }
    if variants.is_empty() {
        return Err(Error::new(
            data.enum_token.span,
            "an enum with no variants has no value to inspect",
        ));
    }
    let at: Vec<LitInt> = (0..variants.len())
        .map(|i| LitInt::new(&format!("{i}usize"), Span::call_site()))
        .collect();
    Ok(quote! {
        #[track_caller]
        fn inspect(&mut self, ui: &mut ::ruin::im::Ui<'_>) -> ::ruin::im::Response {
            let mut at = match self { #(Self::#variants => #at,)* };
            let r = ui.combo("##value", &mut at, &[#(#names),*]);
            if r.changed() {
                match at {
                    #(#at => *self = Self::#variants,)*
                    _ => {}
                }
            }
            r
        }
        fn copies(&self) -> bool {
            true
        }
        fn to_text(&self) -> ::std::string::String {
            ::std::string::String::from(match self { #(Self::#variants => #names,)* })
        }
        fn set_text(&mut self, text: &str) -> bool {
            *self = match text {
                #(#names => Self::#variants,)*
                _ => return false,
            };
            true
        }
    })
}

/// What `#[inspect(..)]` says of a field.
#[derive(Default)]
struct Shown {
    name: Option<String>,
    tip: Option<String>,
    /// Calls on `InspectOptions`.
    options: TokenStream,
    read_only: bool,
    skip: bool,
    summary: bool,
    group: Option<LitStr>,
    closed: Option<Span>,
    when: Option<Ident>,
}

impl Shown {
    fn read(field: &Field) -> Result<Shown> {
        let mut to = Shown::default();
        options(&field.attrs, |name, input| {
            let options = &mut to.options;
            match name.to_string().as_str() {
                "name" => to.name = Some(value::<LitStr>(input)?.value()),
                "tip" => to.tip = Some(value::<LitStr>(input)?.value()),
                "range" => {
                    let range: syn::ExprRange = value(input)?;
                    let (Some(from), Some(end), syn::RangeLimits::Closed(_)) =
                        (&range.start, &range.end, &range.limits)
                    else {
                        return Err(Error::new(
                            range.span(),
                            "a range has both its ends: `range = 0.0..=1.0`",
                        ));
                    };
                    options.extend(quote!(.range((#from) as f64, (#end) as f64)));
                }
                "speed" => {
                    let speed: Expr = value(input)?;
                    options.extend(quote!(.speed((#speed) as f64)));
                }
                "decimals" => {
                    let decimals: Expr = value(input)?;
                    options.extend(quote!(.decimals(#decimals)));
                }
                "slider" => options.extend(quote!(.slider())),
                "color" => options.extend(quote!(.color())),
                "multiline" => options.extend(quote!(.multiline())),
                "read_only" => to.read_only = true,
                "skip" => to.skip = true,
                "summary" => to.summary = true,
                "group" => to.group = Some(value(input)?),
                "closed" => to.closed = Some(name.span()),
                "when" => to.when = Some(value(input)?),
                _ => {
                    let why = "on a field, `inspect` takes name, tip, range, speed, decimals, slider, color, multiline, \
                               read_only, summary, group, closed, when and skip";
                    return Err(Error::new(name.span(), why));
                }
            }
            Ok(())
        })?;
        if let (Some(at), None) = (to.closed, &to.group) {
            return Err(Error::new(at, "`closed` is for a field with a `group`"));
        }
        Ok(to)
    }
}

/// A struct: a row for each field.
fn rows(fields: &Fields, default: bool) -> Result<TokenStream> {
    let mut shown = Vec::new();
    for (i, f) in fields.iter().enumerate() {
        let member = match &f.ident {
            Some(name) => Member::Named(name.clone()),
            None => Member::Unnamed(i.into()),
        };
        shown.push((member, f, Shown::read(f)?));
    }
    // A field that turns another on is that one's checkbox.
    let mut checks = Vec::new();
    for (member, _, s) in &shown {
        let Some(when) = &s.when else { continue };
        let at = Member::Named(when.clone());
        if at == *member || !shown.iter().any(|(m, ..)| *m == at) {
            return Err(Error::new(when.span(), "`when` names another field, a `bool`"));
        }
        checks.push(at);
    }
    // Each header's rows, or a field outside any, in the order they come.
    let mut parts: Vec<(Option<LitStr>, bool, TokenStream)> = Vec::new();
    for (member, f, s) in &shown {
        if s.skip || checks.contains(member) {
            continue;
        }
        let row = row(member, f, s, default);
        let group = s.group.as_ref().map(LitStr::value);
        let same = |p: &&mut (Option<LitStr>, bool, TokenStream)| p.0.as_ref().map(LitStr::value) == group;
        match parts.iter_mut().find(|p| p.0.is_some() && same(p)) {
            Some(p) => {
                p.1 |= s.closed.is_some();
                p.2.extend(row);
            }
            None => parts.push((s.group.clone(), s.closed.is_some(), row)),
        }
    }
    let parts = parts.iter().map(|(group, closed, rows)| match group {
        None => quote!(#rows),
        Some(name) => {
            let open = if *closed {
                quote!(prop_group_closed)
            } else {
                quote!(prop_group)
            };
            quote! {
                changed |= ui.#open(#name, |ui| {
                    let mut changed = false;
                    #rows
                    changed
                }) == ::std::option::Option::Some(true);
            }
        }
    });
    let summary = match shown.iter().find(|(.., s)| s.summary) {
        Some((member, ..)) => quote!(::ruin::im::Inspect::to_text(&self.#member)),
        None => quote!(""),
    };
    let default = default.then(|| quote!(let default = <Self as ::std::default::Default>::default();));
    Ok(quote! {
        #[track_caller]
        fn inspect(&mut self, ui: &mut ::ruin::im::Ui<'_>) -> ::ruin::im::Response {
            ui.text(#summary)
        }
        fn has_rows(&self) -> bool {
            true
        }
        #[track_caller]
        #[allow(unused_mut, unused_variables)]
        fn rows(&mut self, ui: &mut ::ruin::im::Ui<'_>) -> bool {
            #default
            let mut changed = false;
            #(#parts)*
            changed
        }
    })
}

/// Builds a field's row.
fn row(member: &Member, field: &Field, shown: &Shown, default: bool) -> TokenStream {
    let name = shown.name.clone().unwrap_or_else(|| match member {
        Member::Named(n) => title(&n.to_string()),
        Member::Unnamed(i) => i.index.to_string(),
    });
    let mut prop = quote!(::ruin::im::Prop::new(#name));
    if let Some(tip) = shown.tip.clone().or_else(|| doc_comment(&field.attrs)) {
        prop.extend(quote!(.tip(#tip)));
    }
    if shown.read_only {
        prop.extend(quote!(.enabled(false)));
    }
    let options = &shown.options;
    let options = quote!(&::ruin::im::InspectOptions::default()#options);
    let (before, after) = match &shown.when {
        Some(on) => {
            prop.extend(match default {
                true => quote!(.when_or(&mut self.#on, default.#on)),
                false => quote!(.when(&mut self.#on)),
            });
            (quote!(let was = self.#on;), quote!(changed |= was != self.#on;))
        }
        None => (TokenStream::new(), TokenStream::new()),
    };
    let build = if default {
        quote!(ui.inspect_or(#prop, &mut self.#member, &default.#member, #options))
    } else {
        quote!(ui.inspect_as(#prop, &mut self.#member, #options))
    };
    quote! {
        #before
        changed |= #build.changed();
        #after
    }
}
