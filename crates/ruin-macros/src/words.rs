//! What `ui!` writes in ways of its own: what's named after a widget's arguments (`class = "big"`, `icon = GEAR`),
//! and the widgets that hold more than one place or build by name: splits, trees, property rows with rows of their
//! own, and docks.

use proc_macro2::{Span, TokenStream};
use quote::{ToTokens, quote, quote_spanned};
use syn::parse::ParseStream;
use syn::{Expr, Ident, LitStr, Pat, Token, braced, parenthesized};

use crate::{Cx, Item, Named, parse_body, parse_items, parse_name};

/// What's named after a widget's arguments: `button("Save", class = "big", class:busy = saving.get())`.
#[derive(Default)]
pub(crate) struct Options {
    /// The page's own classes: always there, or while an expression is true.
    classes: Vec<(LitStr, Option<Expr>)>,
    icon: Option<Expr>,
    hints: Option<Expr>,
    hooks: Option<Expr>,
    tip: Option<Expr>,
    enabled: Option<Expr>,
    mixed: Option<Expr>,
}

/// Which widgets take each option but `class`, which all of them do.
const TAKERS: &[(&str, &[&str])] = &[
    ("icon", &["tool", "tree_item"]),
    ("hints", &["field", "textarea", "search"]),
    ("hooks", &["dock"]),
    ("tip", ROWS),
    ("enabled", ROWS),
    ("mixed", &["prop", "prop_or", "prop_when", "prop_node"]),
];

/// A property grid's rows that have a name.
const ROWS: &[&str] = &["prop", "prop_or", "prop_when", "prop_node", "prop_many", "prop_list"];

/// One of a dock's panels: `"Scene" => { .. }`, or `name => { .. }` for any other.
pub(crate) struct Arm {
    pat: Pat,
    guard: Option<Expr>,
    body: Vec<Named>,
}

/// Whether what's next is `name =` or `class:name`, not an expression that starts with a name.
fn named(input: ParseStream<'_>) -> bool {
    let fork = input.fork();
    if parse_name(&fork).is_err() {
        return false;
    }
    (fork.peek(Token![=]) && !fork.peek(Token![==]) && !fork.peek(Token![=>]))
        || (fork.peek(Token![:]) && !fork.peek(Token![::]))
}

/// Whether what follows a name is a call given values: what tells the widgets `table(rows, ..)` and `option("A", ..)`
/// from the elements `table { .. }` and `option(value = "a") { .. }`.
pub(crate) fn given_values(input: ParseStream<'_>) -> bool {
    fn values(input: ParseStream<'_>) -> syn::Result<bool> {
        let inner;
        parenthesized!(inner in input);
        let given = !inner.is_empty() && !named(&inner);
        // What isn't read is no mistake: this only looks ahead.
        inner.parse::<TokenStream>()?;
        Ok(given)
    }
    values(&input.fork()).unwrap_or(false)
}

/// A widget's arguments, then its options.
pub(crate) fn parse_args(input: ParseStream<'_>, widget: &str) -> syn::Result<(Vec<Expr>, Options)> {
    let inner;
    parenthesized!(inner in input);
    let (mut args, mut options) = (Vec::new(), Options::default());
    let mut option = false;
    while !inner.is_empty() {
        // Text's format takes named values of its own: `text("{hp} left", hp = hp.get())`.
        let class = inner.peek(Ident) && inner.fork().parse::<Ident>()? == "class";
        if named(&inner) && (widget != "text" || class) {
            options.parse(&inner, widget)?;
            option = true;
        } else if option {
            return Err(inner.error("a widget's arguments come before what's named, such as `class = \"big\"`"));
        } else {
            args.push(inner.parse()?);
        }
        if !inner.is_empty() {
            inner.parse::<Token![,]>()?;
        }
    }
    Ok((args, options))
}

impl Options {
    fn parse(&mut self, input: ParseStream<'_>, widget: &str) -> syn::Result<()> {
        let (name, span) = parse_name(input)?;
        if input.peek(Token![:]) {
            if name != "class" {
                return Err(syn::Error::new(
                    span,
                    format!("`{name}:` goes on a plain element: put `{widget}` in one, `div({name}:.. = ..) {{ .. }}`"),
                ));
            }
            input.parse::<Token![:]>()?;
            let (class, span) = parse_name(input)?;
            input.parse::<Token![=]>()?;
            self.classes.push((LitStr::new(&class, span), Some(input.parse()?)));
            return Ok(());
        }
        input.parse::<Token![=]>()?;
        if name == "class" {
            if !input.peek(LitStr) {
                return Err(syn::Error::new(
                    span,
                    "a widget's classes are a string, and one that comes and goes is `class:name = on`",
                ));
            }
            self.classes.push((input.parse()?, None));
            return Ok(());
        }
        let Some((_, takers)) = TAKERS.iter().find(|(o, _)| *o == name) else {
            return Err(syn::Error::new(
                span,
                format!(
                    "a widget has no `{name}`: it takes `class`, and some `icon`, `hints`, `hooks`, `tip`, `enabled` or `mixed`"
                ),
            ));
        };
        if !takers.contains(&widget) {
            let takers: Vec<String> = takers.iter().map(|t| format!("`{t}`")).collect();
            return Err(syn::Error::new(
                span,
                format!("`{widget}` takes no `{name}`: {} can", takers.join(", ")),
            ));
        }
        let to = match name.as_str() {
            "icon" => &mut self.icon,
            "hints" => &mut self.hints,
            "tip" => &mut self.tip,
            "enabled" => &mut self.enabled,
            "mixed" => &mut self.mixed,
            _ => &mut self.hooks,
        };
        if to.is_some() {
            return Err(syn::Error::new(span, format!("`{name}` is given twice")));
        }
        *to = Some(input.parse()?);
        Ok(())
    }

    /// What's said before the widget is built, for the next one made.
    pub(crate) fn before(&self, cx: &Cx) -> TokenStream {
        let ui = &cx.ui;
        let mut out = TokenStream::new();
        for (class, on) in &self.classes {
            out.extend(match on {
                None => quote! { #ui.class(#class); },
                Some(on) => {
                    let on = cx.closure(on);
                    quote! { #ui.class_when(#class, #on); }
                }
            });
        }
        if let Some(icon) = &self.icon {
            out.extend(quote! { #ui.icon(::core::convert::AsRef::<str>::as_ref(&(#icon))); });
        }
        if let Some(hints) = &self.hints {
            out.extend(quote! { #ui.input_hints(#hints); });
        }
        out
    }

    /// A property row called `label`, with what's said of it here.
    pub(crate) fn prop(&self, cx: &Cx, label: &Expr) -> TokenStream {
        let k = &cx.krate;
        let name = quote! { ::core::convert::AsRef::<str>::as_ref(&(#label)) };
        if self.tip.is_none() && self.enabled.is_none() && self.mixed.is_none() {
            return name;
        }
        let tip = self
            .tip
            .iter()
            .map(|t| quote! { .tip(::core::convert::AsRef::<str>::as_ref(&(#t))) });
        let enabled = self.enabled.iter().map(|e| {
            let e = cx.closure(e);
            quote! { .enabled(#e) }
        });
        let mixed = self.mixed.iter().map(|e| {
            let e = cx.closure(e);
            quote! { .mixed(#e) }
        });
        quote! { #k::Prop::new(#name) #(#tip)* #(#enabled)* #(#mixed)* }
    }

    /// The classes of a part that's made already, `node`.
    fn after(&self, cx: &Cx, node: &Ident) -> TokenStream {
        let (ui, doc) = (&cx.ui, &cx.doc);
        let mut out = TokenStream::new();
        for (class, on) in &self.classes {
            match on {
                None => {
                    for class in class.value().split_whitespace() {
                        out.extend(quote! { #doc.set_class(#node, #class, true); });
                    }
                }
                Some(on) => {
                    let on = cx.closure(on);
                    out.extend(quote! { #ui.bind_class(#doc, #node, #class, #on); });
                }
            }
        }
        out
    }
}

/// Checks what a widget holds that takes only certain things: two panes in a split, a property's value and rows.
pub(crate) fn check(name: &Ident, args: usize, body: Option<&[Named]>) -> syn::Result<()> {
    let err = |what: String| Err(syn::Error::new(name.span(), what));
    let n = name.to_string();
    match n.as_str() {
        "split_h" | "split_v" => {
            let panes = body.unwrap_or_default();
            let all = panes
                .iter()
                .all(|p| matches!(&p.item, Item::Widget { name, .. } if name == "pane"));
            if panes.len() != 2 || !all {
                return err(format!(
                    "`{n}` holds two panes: `{n}(fraction) {{ pane() {{ .. }} pane() {{ .. }} }}`"
                ));
            }
        }
        "prop_node" => {
            if places(body.unwrap_or_default()).is_none() {
                return err("`prop_node` holds what's beside its name, if anything, and its rows: \
                     `prop_node(name, open) { value() { .. } rows() { .. } }`"
                    .to_owned());
            }
        }
        "tree_item" if args == 3 && body.is_none() => {
            return err("`tree_item` with an `open` holds rows: `tree_item(label, key, open) { .. }`".to_owned());
        }
        "tree_item" if args == 2 && body.is_some() => {
            return err("a `tree_item` that holds rows takes the value that says it's open: \
                 `tree_item(label, key, open) { .. }`"
                .to_owned());
        }
        _ => {}
    }
    Ok(())
}

/// What a property row with rows of its own holds: beside its name, and its rows.
fn places(body: &[Named]) -> Option<(&[Named], &[Named])> {
    let place = |n: &'_ Named, want: &str| match &n.item {
        Item::Component {
            path,
            bare: true,
            args,
            body: Some(_),
            handler: None,
        } => args.is_empty() && path.is_ident(want) && n.name.is_none(),
        _ => false,
    };
    fn held(n: &Named) -> &[Named] {
        match &n.item {
            Item::Component { body: Some(b), .. } => b,
            _ => &[],
        }
    }
    match body {
        [rows] if place(rows, "rows") => Some((&[], held(rows))),
        [value, rows] if place(value, "value") && place(rows, "rows") => Some((held(value), held(rows))),
        _ => None,
    }
}

/// A dock's panels, after its arguments: arms as a `match` on the panel's name has them.
pub(crate) fn parse_arms(input: ParseStream<'_>, dock: &Ident) -> syn::Result<Vec<Arm>> {
    let inner;
    braced!(inner in input);
    let mut arms: Vec<Arm> = Vec::new();
    while !inner.is_empty() {
        let pat = Pat::parse_multi_with_leading_vert(&inner)?;
        let guard = if inner.peek(Token![if]) {
            inner.parse::<Token![if]>()?;
            Some(inner.parse()?)
        } else {
            None
        };
        inner.parse::<Token![=>]>()?;
        let body = parse_body(&inner)?;
        if inner.peek(Token![,]) {
            inner.parse::<Token![,]>()?;
        }
        arms.push(Arm { pat, guard, body });
    }
    // A layout can come from a file, so it can name a panel the app doesn't have.
    let any = |a: &Arm| a.guard.is_none() && matches!(&a.pat, Pat::Wild(_) | Pat::Ident(_));
    if !arms.last().is_some_and(any) {
        return Err(syn::Error::new(
            dock.span(),
            "`dock` builds its panels by name, and ends with what any other name gets: \
             `dock(layout) { \"Scene\" => { .. } name => { .. } }`",
        ));
    }
    Ok(arms)
}

/// What a row for several values, or a list's items, holds: a name for the one being edited, and what edits it,
/// `{ speed => { .. } }`.
pub(crate) fn parse_named_body(input: ParseStream<'_>, row: &Ident) -> syn::Result<(Ident, Vec<Named>)> {
    let wanted = || {
        let of = if row == "prop_many" { "[a, b]" } else { "items, || new" };
        syn::Error::new(
            row.span(),
            format!("`{row}` names the value its row edits: `{row}(name, {of}) {{ value => {{ .. }} }}`"),
        )
    };
    let inner;
    braced!(inner in input);
    if !(inner.peek(Ident) && inner.peek2(Token![=>])) {
        return Err(wanted());
    }
    let value = inner.parse()?;
    inner.parse::<Token![=>]>()?;
    if !inner.peek(syn::token::Brace) {
        return Err(wanted());
    }
    let body = parse_body(&inner)?;
    if inner.peek(Token![,]) {
        inner.parse::<Token![,]>()?;
    }
    if !inner.is_empty() {
        return Err(wanted());
    }
    Ok((value, body))
}

/// What a `table_with`'s cells hold, after names for the row's item and the column: `{ |file, column| .. }`.
pub(crate) fn parse_cell_body(input: ParseStream<'_>, table: &Ident) -> syn::Result<(Ident, Ident, Vec<Named>)> {
    let inner;
    braced!(inner in input);
    let names = |inner: ParseStream<'_>| {
        inner.parse::<Token![|]>()?;
        let item = inner.parse()?;
        inner.parse::<Token![,]>()?;
        let column = inner.parse()?;
        inner.parse::<Token![|]>()?;
        Ok((item, column))
    };
    let (item, column) = names(&inner).map_err(|_: syn::Error| {
        syn::Error::new(
            table.span(),
            "`table_with` names the row's item and the column its cells are built for: \
             `table_with(rows, vars, compare) { |item, column| .. }`",
        )
    })?;
    Ok((item, column, parse_items(&inner)?))
}

impl Cx {
    /// `table_with(rows, vars, compare) { |item, column| .. }`.
    pub(crate) fn table_with(
        &self,
        name: &Ident,
        args: &[Expr],
        item: &Ident,
        column: &Ident,
        body: &[Named],
    ) -> TokenStream {
        let (k, ui, doc, parent) = (&self.krate, &self.ui, &self.doc, &self.parent);
        let (rows, vars, compare) = (&args[0], &args[1], self.given(&args[2]));
        let mut cx = self.clone();
        cx.vars.insert(item.to_string());
        let inner = cx.inside(body);
        let clones = self.clones(inner.clone(), Some(item));
        quote_spanned! {name.span()=>
            #ui.#name(#doc, #parent, &(#rows), &(#vars), {
                #clones
                move |#ui: &mut #k::Ui, #doc: &mut #k::Document, #parent: #k::NodeId, #item, #column: usize| { #inner }
            }, #compare)
        }
    }

    /// `prop_many(name, [a, b]) { value => { .. } }`, and `prop_list(name, items, || new) { item => { .. } }`, whose
    /// items can have rows of their own: `{ item => { value() { .. } rows() { .. } } }`.
    pub(crate) fn prop_of(
        &self,
        name: &Ident,
        args: &[Expr],
        options: &Options,
        value: &Ident,
        body: &[Named],
    ) -> TokenStream {
        let (k, ui, doc, parent) = (&self.krate, &self.ui, &self.doc, &self.parent);
        let row = options.prop(self, &args[0]);
        let mut cx = self.clone();
        cx.vars.insert(value.to_string());
        if name == "prop_many" {
            let values = match &args[1] {
                // The page's values, not moved into the row. A method call, so a `&Var` is cloned into a `Var`.
                Expr::Array(a) => {
                    let each = a.elems.iter();
                    quote! { [#((#each).clone()),*] }
                }
                e => e.to_token_stream(),
            };
            let call = quote_spanned! {name.span()=> #ui.#name(#doc, #parent, #row, &(#values)) };
            let inner = cx.inside(body);
            return quote! {
                match #call {
                    ::core::option::Option::Some((#parent, #value)) => {
                        #inner
                        ::core::option::Option::Some(#parent)
                    }
                    ::core::option::Option::None => ::core::option::Option::None,
                }
            };
        }
        let build = |held: &[Named], both: bool| {
            let inner = cx.inside(held);
            let clones = self.clones(inner.clone(), Some(value));
            // One of the two may have no use for it.
            let used = both.then(|| quote! { _ = &#value; });
            quote! {{
                #clones
                move |#ui: &mut #k::Ui, #doc: &mut #k::Document, #parent: #k::NodeId, #value| { #used #inner }
            }}
        };
        let (items, new) = (&args[1], self.given(&args[2]));
        match places(body) {
            Some((beside, under)) => {
                let nodes = Ident::new("prop_list_nodes", name.span());
                let (beside, under) = (build(beside, true), build(under, true));
                quote_spanned! {name.span()=>
                    #ui.#nodes(#doc, #parent, #row, &(#items), #new, #beside, #under)
                }
            }
            None => {
                let beside = build(body, false);
                quote_spanned! {name.span()=> #ui.#name(#doc, #parent, #row, &(#items), #new, #beside) }
            }
        }
    }

    /// This, in a tree view `tree`'s rows.
    fn in_tree(&self, tree: &Ident) -> Cx {
        let mut cx = self.clone();
        // Closures clone it as they do the page's values.
        cx.vars.insert(tree.to_string());
        cx.tree = Some(tree.clone());
        cx
    }

    /// The items of something inside, whose rows aren't the tree's.
    pub(crate) fn inside(&self, items: &[Named]) -> TokenStream {
        match self.tree {
            None => self.items(items),
            Some(_) => {
                let mut cx = self.clone();
                cx.tree = None;
                cx.items(items)
            }
        }
    }

    /// A closure of the page's given to a widget, with clones of the values it reads; or a function, as it is.
    pub(crate) fn given(&self, e: &Expr) -> TokenStream {
        match e {
            Expr::Closure(c) => {
                let clones = self.clones(c.to_token_stream(), None);
                let mut c = c.clone();
                c.capture = Some(Token![move](Span::call_site()));
                quote! { { #clones #c } }
            }
            _ => e.to_token_stream(),
        }
    }

    /// `split_h(fraction) { pane() { .. } pane() { .. } }`.
    pub(crate) fn split(&self, name: &Ident, args: &[Expr], body: &[Named]) -> TokenStream {
        let (ui, doc, parent) = (&self.ui, &self.doc, &self.parent);
        let site = Span::mixed_site();
        let nodes = [Ident::new("__ruin_first", site), Ident::new("__ruin_second", site)];
        let [first, second] = &nodes;
        let fraction = &args[0];
        let call = quote_spanned! {name.span()=> #ui.#name(#doc, #parent, &(#fraction)) };
        let panes = body.iter().zip(&nodes).map(|(pane, node)| {
            let Item::Widget {
                body: Some(held),
                options,
                ..
            } = &pane.item
            else {
                return TokenStream::new();
            };
            let classes = options.after(self, node);
            let named = pane.name.as_ref().map(|n| quote! { let #n = #node; });
            let inner = self.inside(held);
            quote! { #named #classes { let #parent = #node; #inner } }
        });
        quote! {{
            let (#first, #second) = #call;
            #(#panes)*
            (#first, #second)
        }}
    }

    /// `prop_node(name, open) { value() { .. } rows() { .. } }`.
    pub(crate) fn prop_node(&self, name: &Ident, args: &[Expr], options: &Options, body: &[Named]) -> TokenStream {
        let (ui, doc, parent) = (&self.ui, &self.doc, &self.parent);
        let site = Span::mixed_site();
        let (value, rows) = (Ident::new("__ruin_value", site), Ident::new("__ruin_rows", site));
        let (row, open) = (options.prop(self, &args[0]), &args[1]);
        let call = quote_spanned! {name.span()=> #ui.#name(#doc, #parent, #row, &(#open)) };
        let (beside, under) = places(body).unwrap_or_default();
        let (beside, under) = (self.inside(beside), self.inside(under));
        quote! {{
            let (#value, #rows) = #call;
            { let #parent = #value; #beside }
            { let #parent = #rows; #under }
            (#value, #rows)
        }}
    }

    /// `tree_view(selected) { .. }`: its element, the rows in it.
    pub(crate) fn tree_view(&self, name: &Ident, args: &[Expr], body: &[Named]) -> TokenStream {
        let (ui, doc, parent) = (&self.ui, &self.doc, &self.parent);
        let tree = Ident::new("__ruin_tree", Span::mixed_site());
        let selected = &args[0];
        let call = quote_spanned! {name.span()=> #ui.#name(#doc, #parent, &(#selected)) };
        let inner = self.in_tree(&tree).items(body);
        quote! {{
            let #tree = #call;
            { let #parent = #tree.node(); #inner }
            #tree.node()
        }}
    }

    /// `tree_item(label, key)`, or `tree_item(label, key, open) { .. }` with rows under it.
    pub(crate) fn tree_item(&self, name: &Ident, args: &[Expr], body: Option<&[Named]>) -> TokenStream {
        let (k, ui, doc, parent) = (&self.krate, &self.ui, &self.doc, &self.parent);
        let Some(tree) = &self.tree else {
            return syn::Error::new(
                name.span(),
                "a `tree_item` goes in a `tree_view`, or in another `tree_item`: `tree_view(selected) { .. }`",
            )
            .to_compile_error();
        };
        let (label, key) = (&args[0], &args[1]);
        let (open, children) = match (args.get(2), body) {
            (Some(open), Some(body)) => {
                let inner = self.items(body);
                // The rows under it are built into the tree they're given, which knows how deep they are.
                let clones = self.clones(inner.clone(), Some(tree));
                (
                    quote! { ::core::option::Option::Some(&(#open)) },
                    quote! {{
                        #clones
                        move |#ui: &mut #k::Ui, #doc: &mut #k::Document, #tree: &_| {
                            let #parent = #k::TreeView::node(#tree);
                            #inner
                        }
                    }},
                )
            }
            _ => (quote! { ::core::option::Option::None }, quote! { |_, _, _| {} }),
        };
        quote_spanned! {name.span()=>
            #ui.#name(
                #doc,
                &#tree,
                ::core::convert::AsRef::<str>::as_ref(&(#label)),
                #key,
                #open,
                #children,
            )
        }
    }

    /// `dock(layout) { "Scene" => { .. } name => { .. } }`.
    pub(crate) fn dock(&self, name: &Ident, layout: &Expr, options: &Options, arms: &[Arm]) -> TokenStream {
        let (k, ui, doc, parent) = (&self.krate, &self.ui, &self.doc, &self.parent);
        let panel = Ident::new("__ruin_panel", Span::mixed_site());
        let mut built = TokenStream::new();
        for Arm { pat, guard, body } in arms {
            let guard = guard.as_ref().map(|g| quote! { if #g });
            // A name that takes any panel is a value its closures clone, so it's text of its own.
            let (own, inner) = match pat {
                Pat::Ident(i) => {
                    let mut cx = self.clone();
                    cx.vars.insert(i.ident.to_string());
                    let i = &i.ident;
                    let own = quote! { let #i: ::std::string::String = ::std::borrow::ToOwned::to_owned(#i); };
                    (Some(own), cx.inside(body))
                }
                _ => (None, self.inside(body)),
            };
            built.extend(quote! { #pat #guard => { #own #inner } });
        }
        let clones = self.clones(built.clone(), None);
        let build = quote! {{
            #clones
            move |#ui: &mut #k::Ui, #doc: &mut #k::Document, #parent: #k::NodeId, #panel: &str| match #panel { #built }
        }};
        match &options.hooks {
            None => quote_spanned! {name.span()=> #ui.#name(#doc, #parent, &(#layout), #build) },
            Some(hooks) => {
                let with = Ident::new("dock_with", name.span());
                quote_spanned! {name.span()=> #ui.#with(#doc, #parent, &(#layout), #hooks, #build) }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::Input;

    /// What `ui!` says of `items`: nothing when they're fine.
    fn said(items: &str) -> String {
        let page = format!("ruin; ui, doc, root; [open, busy] {items}");
        match syn::parse_str::<Input>(&page) {
            Err(e) => e.to_string(),
            Ok(page) => {
                let out = page.expand().to_string();
                match out.split_once("compile_error !") {
                    Some((_, e)) => e.to_owned(),
                    None => String::new(),
                }
            }
        }
    }

    #[test]
    fn whats_right_is_taken() {
        for items in [
            r#"button("Save", class = "big wide", class:busy = busy.get()) => save()"#,
            r#"tool("Add", a == b, icon = PLUS, class = "x")"#,
            r#"field("Mail", mail, hints = hints)"#,
            r#"text("{x} of {class}", x = 1)"#,
            r#"text("{}", 1, class = "x")"#,
            r#"checkbox("A", a::b)"#,
            "split_h(f) { pane() { } left @ pane(class = \"x\") { } }",
            r#"prop_node("Body", open) { rows() { } }"#,
            r#"prop_node("Body", open) { value() { } rows() { } }"#,
            r#"tree_view(s) { tree_item("A", 0, open) { for i in is by i.0 { tree_item("B", 1) } } }"#,
            r#"dock(l) { "A" | "B" => { } name if name.starts_with("x") => { } _ => { } }"#,
            r#"dock(l, hooks = h) { name => { label(name) } }"#,
            "table { tr { } }",
            r#"table(id = "t") { }"#,
            "table.wide() { }",
            r#"select { option(value = "a") { "A" } }"#,
            "table(rows, vars, |r, c, o| (), by)",
            r#"combo_with("A", now) { option("B", true) => pick() }"#,
            r#"prop("A", tip = "What it does", enabled = open.get(), mixed = busy.get()) { }"#,
            r#"prop_node("A", open, tip = "x", class = "y") { rows() { } }"#,
            r#"prop_many("A", [a, b], enabled = open.get()) { x => { drag("", x, spec) } }"#,
            r#"prop_list("A", items, || 1) { n => { drag_int("", n, spec) } }"#,
            r#"prop_list("A", items, new) { n => { value() { } rows() { prop("B") { } } }, }"#,
        ] {
            assert_eq!(said(items), "", "{items}");
        }
    }

    #[test]
    fn mistakes_say_whats_wanted() {
        for (items, want) in [
            ("split_h(f) { pane() { } }", "holds two panes"),
            (r#"split_v(f) { pane() { } label("x") }"#, "holds two panes"),
            (r#"prop_node("A", open) { label("x") }"#, "value() { .. } rows() { .. }"),
            (
                r#"prop_node("A", open) { rows() { } value() { } }"#,
                "value() { .. } rows() { .. }",
            ),
            (r#"tree_item("A", 0)"#, "goes in a `tree_view`"),
            (
                r#"tree_view(s) { row() { tree_item("A", 0) } }"#,
                "goes in a `tree_view`",
            ),
            (
                r#"tree_view(s) { tree_item("A", 0) { } }"#,
                "takes the value that says it's open",
            ),
            (
                r#"tree_view(s) { tree_item("A", 0, open) }"#,
                "with an `open` holds rows",
            ),
            (r#"tree_view(s) { tree_item("A") }"#, "takes (label, key), given 1"),
            (
                "table(rows)",
                "`table` takes (rows, vars, cell, compare), given 1: the plain element",
            ),
            (
                r#"option("A")"#,
                "`option` takes (label, chosen), given 1: the plain element",
            ),
            (r#"dock(l) { "A" => { } }"#, "what any other name gets"),
            ("dock(l) { }", "what any other name gets"),
            ("dock(l)", "holds children"),
            (
                r#"button("A", icon = X)"#,
                "`button` takes no `icon`: `tool`, `tree_item` can",
            ),
            (r#"button("A", hint = X)"#, "has no `hint`"),
            (r#"button("A", class = big)"#, "classes are a string"),
            (r#"button("A", on:press = x)"#, "goes on a plain element"),
            (r#"button(class = "a", "A")"#, "come before what's named"),
            (r#"tool("A", true, icon = X, icon = Y)"#, "given twice"),
            (r#"tooltip(a, "b") { }"#, "holds no children"),
            (r#"button("A", tip = "x")"#, "`button` takes no `tip`: `prop`, "),
            (r#"prop_many("A", [a], mixed = true) { x => { } }"#, "takes no `mixed`"),
            (r#"prop_many("A", [a]) { label("x") }"#, "names the value its row edits"),
            (
                r#"prop_list("A", items, new) { n => { } m => { } }"#,
                "names the value its row edits",
            ),
            (
                r#"prop_list("A", items) { n => { } }"#,
                "takes (name, items, new), given 2",
            ),
            (r#"prop_list("A", items, new)"#, "holds children"),
        ] {
            let said = said(items);
            assert!(said.contains(want), "{items}: `{said}`, not `{want}`");
        }
    }
}
