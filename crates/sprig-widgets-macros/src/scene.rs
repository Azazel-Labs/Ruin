//! The `scene!` macro: a 3D view's scene written as `ui!` writes a page, a tree of nodes with classes and
//! properties, turned into the calls that build it. Each node's kind is a shape of `Shape`'s, with its arguments,
//! then its properties named as CSS names them; a value written as a string is checked as it compiles, by the
//! parser the scene itself uses. Written with the UI, the page and the view, nodes take handlers too: `on:press`
//! and the other pointer events, `on:hover`, and `=> handler` for a click.

use proc_macro2::{Span, TokenStream, TokenTree};
use quote::{ToTokens, quote, quote_spanned};
use syn::parse::{Parse, ParseStream};
use syn::{Expr, Ident, LitStr, Token, braced, parenthesized};

use crate::{distance, paint, parse_name};

/// The shapes, and the arguments each takes.
const SHAPES: &[(&str, &[&str])] = &[
    ("group", &[]),
    ("segment", &["a", "b"]),
    ("polyline", &["points"]),
    ("polygon", &["points"]),
    ("ring", &["center", "radius"]),
    ("arc", &["center", "radius", "from", "sweep"]),
    ("disc", &["center", "radius"]),
    ("sector", &["center", "radius", "from", "sweep"]),
    ("grid", &["origin", "u", "v", "cells"]),
    ("arrow", &["from", "to", "head"]),
    ("sphere", &["center", "radius"]),
    ("capsule", &["a", "b", "radius"]),
    ("block", &["center", "size"]),
    ("text", &["at", "text", "size"]),
];

/// What turns the shape itself: `Shape`'s methods.
const SHAPING: &[&str] = &["normal", "facing-camera", "along", "taper", "from"];

/// What a node is besides its look.
const NODE: &[&str] = &["transform", "name", "material", "style"];

/// The pointer events a node takes, as `on:` names them, and `On`'s variant for each.
const EVENTS: &[(&str, &str)] = &[
    ("press", "Press"),
    ("release", "Release"),
    ("drag", "Drag"),
    ("contextmenu", "ContextMenu"),
    ("wheel", "Wheel"),
];

/// `$crate; scene, parent; items`, or `$crate; ui, doc, view, parent; items` for nodes with handlers.
struct Input {
    krate: TokenStream,
    head: Head,
    parent: Option<Expr>,
    items: Vec<Named>,
}

enum Head {
    /// The scene itself.
    Scene(Expr),
    /// The UI that runs the handlers, the page, and the view whose scene it is.
    Ui {
        ui: Box<Expr>,
        doc: Box<Expr>,
        view: Box<Expr>,
    },
}

struct Named {
    name: Option<Ident>,
    item: Item,
}

enum Item {
    /// `let` between nodes, for what the ones after it share.
    Let(syn::Stmt),
    Node {
        kind: Ident,
        classes: Vec<String>,
        args: Vec<Expr>,
        props: Vec<Prop>,
        body: Option<Vec<Named>>,
        /// `=> handler`, run on a click.
        click: Option<Expr>,
    },
    For {
        pat: syn::Pat,
        items: Expr,
        body: Vec<Named>,
    },
    If {
        cond: Expr,
        body: Vec<Named>,
        otherwise: Option<Vec<Named>>,
    },
}

struct Prop {
    name: String,
    span: Span,
    value: Value,
}

enum Value {
    /// As CSS writes it, checked as it compiles.
    Text(LitStr),
    Expr(Expr),
    /// `class:name = on`.
    Class(Expr),
    /// `on:event = handler`.
    On(Expr),
    /// `hover:property = value` or `active:property = value`: the value while the node is hovered or pressed.
    State(&'static str, Box<Value>),
}

pub fn expand(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    match syn::parse::<Input>(input) {
        Ok(input) => input.expand().into(),
        Err(e) => e.to_compile_error().into(),
    }
}

impl Parse for Input {
    fn parse(input: ParseStream<'_>) -> syn::Result<Input> {
        let mut krate = TokenStream::new();
        while !input.peek(Token![;]) {
            krate.extend([input.parse::<TokenTree>()?]);
        }
        input.parse::<Token![;]>()?;
        let mut head: Vec<Expr> = Vec::new();
        while !input.peek(Token![;]) {
            head.push(input.parse()?);
            if !input.peek(Token![;]) {
                input.parse::<Token![,]>()?;
            }
        }
        let at = input.span();
        input.parse::<Token![;]>()?;
        let n = head.len();
        let mut exprs = head.into_iter();
        let mut next = || exprs.next().expect("counted");
        let (head, parent) = match n {
            1 | 2 => (Head::Scene(next()), (n == 2).then(&mut next)),
            3 | 4 => {
                let head = Head::Ui {
                    ui: Box::new(next()),
                    doc: Box::new(next()),
                    view: Box::new(next()),
                };
                (head, (n == 4).then(&mut next))
            }
            _ => {
                return Err(syn::Error::new(
                    at,
                    "`scene! { scene; .. }`, `scene! { scene, parent; .. }`, or with handlers `scene! { ui, doc, view; .. }`",
                ));
            }
        };
        let items = parse_items(input)?;
        if matches!(head, Head::Scene(_))
            && let Some(span) = first_handler(&items)
        {
            return Err(syn::Error::new(
                span,
                "a handler needs the UI that runs it: `scene! { ui, doc, view; .. }`",
            ));
        }
        Ok(Input {
            krate,
            head,
            parent,
            items,
        })
    }
}

fn parse_items(input: ParseStream<'_>) -> syn::Result<Vec<Named>> {
    let mut items = Vec::new();
    while !input.is_empty() {
        if input.peek(Token![,]) || input.peek(Token![;]) {
            input.parse::<TokenTree>()?;
            continue;
        }
        let name = if input.peek(Ident) && input.peek2(Token![@]) {
            let name = input.parse()?;
            input.parse::<Token![@]>()?;
            Some(name)
        } else {
            None
        };
        items.push(Named {
            name,
            item: input.parse()?,
        });
    }
    Ok(items)
}

fn parse_body(input: ParseStream<'_>) -> syn::Result<Vec<Named>> {
    let inner;
    braced!(inner in input);
    parse_items(&inner)
}

impl Parse for Item {
    fn parse(input: ParseStream<'_>) -> syn::Result<Item> {
        if input.peek(Token![let]) {
            return Ok(Item::Let(input.parse()?));
        }
        if input.peek(Token![for]) {
            input.parse::<Token![for]>()?;
            let pat = syn::Pat::parse_multi_with_leading_vert(input)?;
            input.parse::<Token![in]>()?;
            let items = Expr::parse_without_eager_brace(input)?;
            let body = parse_body(input)?;
            return Ok(Item::For { pat, items, body });
        }
        if input.peek(Token![if]) {
            input.parse::<Token![if]>()?;
            let cond = Expr::parse_without_eager_brace(input)?;
            let body = parse_body(input)?;
            let otherwise = if input.peek(Token![else]) {
                input.parse::<Token![else]>()?;
                Some(parse_body(input)?)
            } else {
                None
            };
            return Ok(Item::If { cond, body, otherwise });
        }
        let kind: Ident = input.parse()?;
        let k = kind.to_string();
        let Some((_, wanted)) = SHAPES.iter().find(|(s, _)| *s == k) else {
            let near = SHAPES
                .iter()
                .map(|(s, _)| *s)
                .min_by_key(|s| distance(s, &k))
                .filter(|s| distance(s, &k) <= 2);
            let msg = match near {
                Some(s) => format!("no shape `{k}`: did you mean `{s}`?"),
                None => format!("no shape `{k}`: a node is a group or a shape, `sphere([0.0; 3], World(1.0))`"),
            };
            return Err(syn::Error::new(kind.span(), msg));
        };
        let mut classes = Vec::new();
        while input.peek(Token![.]) {
            input.parse::<Token![.]>()?;
            classes.push(parse_name(input)?.0);
        }
        let mut args = Vec::new();
        let mut props: Vec<Prop> = Vec::new();
        if input.peek(syn::token::Paren) {
            let inner;
            parenthesized!(inner in input);
            while !inner.is_empty() {
                if is_prop(&inner) {
                    let prop = parse_prop(&inner)?;
                    if props.iter().any(|p| p.name == prop.name) {
                        return Err(syn::Error::new(prop.span, format!("`{}` is given twice", prop.name)));
                    }
                    props.push(prop);
                } else if !props.is_empty() {
                    return Err(inner.error("a shape's arguments come before its properties"));
                } else {
                    args.push(inner.parse()?);
                }
                if !inner.is_empty() {
                    inner.parse::<Token![,]>()?;
                }
            }
        } else if !wanted.is_empty() {
            return Err(syn::Error::new(
                kind.span(),
                format!("`{k}` takes ({}): `{k}(..)`", wanted.join(", ")),
            ));
        }
        if args.len() != wanted.len() {
            let takes = if wanted.is_empty() {
                "no arguments, only properties".to_owned()
            } else {
                format!("({})", wanted.join(", "))
            };
            return Err(syn::Error::new(
                kind.span(),
                format!("`{k}` takes {takes}, given {}", args.len()),
            ));
        }
        let body = if input.peek(syn::token::Brace) {
            Some(parse_body(input)?)
        } else {
            None
        };
        let click = if input.peek(Token![=>]) {
            input.parse::<Token![=>]>()?;
            Some(input.parse()?)
        } else {
            None
        };
        Ok(Item::Node {
            kind,
            classes,
            args,
            props,
            body,
            click,
        })
    }
}

/// The first handler in `items`, if any: where it's written.
fn first_handler(items: &[Named]) -> Option<Span> {
    items.iter().find_map(|named| match &named.item {
        Item::Let(_) => None,
        Item::Node { props, body, click, .. } => props
            .iter()
            .find(|p| matches!(p.value, Value::On(_)))
            .map(|p| p.span)
            .or_else(|| click.as_ref().map(syn::spanned::Spanned::span))
            .or_else(|| body.as_deref().and_then(first_handler)),
        Item::For { body, .. } => first_handler(body),
        Item::If { body, otherwise, .. } => {
            first_handler(body).or_else(|| otherwise.as_deref().and_then(first_handler))
        }
    })
}

/// Whether what's next is a property (`name = value`, `class:name = on`, `on:event = handler`, `hover:name =
/// value`) rather than an argument.
fn is_prop(input: ParseStream<'_>) -> bool {
    let f = input.fork();
    match parse_name(&f) {
        Ok((name, _)) => {
            (f.peek(Token![=]) && !f.peek(Token![==]))
                || (matches!(name.as_str(), "class" | "on" | "hover" | "active") && f.peek(Token![:]))
        }
        Err(_) => false,
    }
}

fn parse_prop(input: ParseStream<'_>) -> syn::Result<Prop> {
    let (name, span) = parse_name(input)?;
    if name == "on" && input.peek(Token![:]) {
        input.parse::<Token![:]>()?;
        return parse_on(input);
    }
    if (name == "hover" || name == "active") && input.peek(Token![:]) {
        input.parse::<Token![:]>()?;
        let state = if name == "hover" { "Hover" } else { "Active" };
        let (prop, span) = parse_name(input)?;
        if !paint::scene::style::PROPERTIES.contains(&prop.as_str()) || prop == "all" {
            return Err(syn::Error::new(
                span,
                format!("`{name}:` takes a property of a node's look, as `{name}:fill`: `{prop}` isn't one"),
            ));
        }
        input.parse::<Token![=]>()?;
        let value = parse_style_value(input, &prop, span)?;
        return Ok(Prop {
            name: format!("{name}:{prop}"),
            span,
            value: Value::State(state, Box::new(value)),
        });
    }
    if name == "class" && input.peek(Token![:]) {
        input.parse::<Token![:]>()?;
        let (class, span) = parse_name(input)?;
        input.parse::<Token![=]>()?;
        return Ok(Prop {
            name: format!("class:{class}"),
            span,
            value: Value::Class(input.parse()?),
        });
    }
    input.parse::<Token![=]>()?;
    let styled = paint::scene::style::PROPERTIES.contains(&name.as_str()) && name != "all";
    if name.starts_with("on") && name.len() > 2 {
        return Err(syn::Error::new(
            span,
            "a handler is `on:press = ..` and the like, or `=> handler` after the node for a click",
        ));
    }
    if !styled && !SHAPING.contains(&name.as_str()) && !NODE.contains(&name.as_str()) {
        let all = paint::scene::style::PROPERTIES
            .iter()
            .chain(SHAPING)
            .chain(NODE)
            .copied()
            .filter(|p| *p != "all");
        let near = all
            .min_by_key(|p| distance(p, &name))
            .filter(|p| distance(p, &name) <= 2);
        let msg = match near {
            Some(p) => format!("`{name}` isn't a property of 3D scene nodes: did you mean `{p}`?"),
            None => format!("`{name}` isn't a property of 3D scene nodes"),
        };
        return Err(syn::Error::new(span, msg));
    }
    let value = if styled {
        parse_style_value(input, &name, span)?
    } else {
        Value::Expr(input.parse()?)
    };
    Ok(Prop { name, span, value })
}

/// The value of property `name` of a node's look: CSS text, checked now, or a Rust value for those that take one.
fn parse_style_value(input: ParseStream<'_>, name: &str, span: Span) -> syn::Result<Value> {
    if input.peek(LitStr) {
        let text: LitStr = input.parse()?;
        let mut style = paint::scene::style::Style::default();
        style
            .set(name, &text.value())
            .map_err(|e| syn::Error::new(text.span(), e.to_string()))?;
        return Ok(Value::Text(text));
    }
    let e: Expr = input.parse()?;
    if !TYPED.iter().any(|(p, _)| *p == name) {
        return Err(syn::Error::new(
            span,
            format!("`{name}` is written as CSS writes it, in a string: `{name} = \"..\"`"),
        ));
    }
    Ok(Value::Expr(e))
}

/// `on:event = handler`, after `on:`.
fn parse_on(input: ParseStream<'_>) -> syn::Result<Prop> {
    let (event, span) = parse_name(input)?;
    if event != "hover" && !EVENTS.iter().any(|(e, _)| *e == event) {
        let msg = match event.as_str() {
            "click" | "activate" => "a click is handled with `=> handler` after the node".to_owned(),
            _ => {
                let near = EVENTS
                    .iter()
                    .map(|(e, _)| *e)
                    .chain(["hover"])
                    .min_by_key(|e| distance(e, &event))
                    .filter(|e| distance(e, &event) <= 2);
                match near {
                    Some(e) => format!("no event `{event}` on a scene's node: did you mean `{e}`?"),
                    None => format!(
                        "no event `{event}` on a scene's node: they are press, release, drag, contextmenu, wheel and hover"
                    ),
                }
            }
        };
        return Err(syn::Error::new(span, msg));
    }
    input.parse::<Token![=]>()?;
    let handler: Expr = input.parse()?;
    let params = match &handler {
        Expr::Closure(c) => Some(c.inputs.len()),
        _ => None,
    };
    if event == "hover" && params != Some(2) {
        return Err(syn::Error::new(
            span,
            "`on:hover` is a closure given the page and whether the pointer is on the node: `|doc, over| ..`",
        ));
    }
    if params.is_some_and(|n| n > 2) {
        return Err(syn::Error::new(
            span,
            "a handler is given the page and the event: `|doc, e| ..`, `|doc| ..`, or an expression",
        ));
    }
    Ok(Prop {
        name: format!("on:{event}"),
        span,
        value: Value::On(handler),
    })
}

/// The properties that take a Rust value as well as CSS text, and `Style`'s method for each.
const TYPED: &[(&str, &str)] = &[
    ("fill", "fill"),
    ("stroke", "stroke"),
    ("stroke-width", "stroke_width"),
    ("opacity", "opacity"),
    ("hidden-line-opacity", "hidden_lines"),
];

/// What expanding needs: the paths of the scene's types, the scene's name, and the names given to the nodes.
struct Cx {
    scene: Ident,
    view3d: TokenStream,
    krate: TokenStream,
    /// With handlers: the UI's name and the view's.
    ui: Option<(Ident, Ident)>,
    count: std::cell::Cell<usize>,
}

impl Input {
    fn expand(self) -> TokenStream {
        let k = &self.krate;
        let ui = matches!(self.head, Head::Ui { .. }).then(|| {
            (
                Ident::new("__sprig_ui", Span::mixed_site()),
                Ident::new("__sprig_view", Span::mixed_site()),
            )
        });
        let cx = Cx {
            scene: Ident::new("__sprig_scene", Span::mixed_site()),
            view3d: quote! { #k::__view3d },
            krate: k.clone(),
            ui,
            count: std::cell::Cell::new(0),
        };
        let (scene, view3d) = (&cx.scene, &cx.view3d);
        let head = match (&self.head, &cx.ui) {
            (Head::Ui { ui, doc, view }, Some((ui_id, view_id))) => quote! {
                let #ui_id: &mut #k::Ui = &mut *(#ui);
                let #view_id: #k::NodeId = #view;
                let #scene: &mut #view3d::scene::Scene = (#doc)
                    .scene3d_mut(#view_id)
                    .expect("the scene's view is an element of the page");
            },
            (Head::Scene(e), _) => quote! {
                let #scene: &mut #view3d::scene::Scene = #e;
            },
            (Head::Ui { .. }, None) => unreachable!("a UI head names the UI"),
        };
        let root = Ident::new("__sprig_root", Span::mixed_site());
        let parent = self.parent.as_ref().map(|p| {
            quote! { let #root: #view3d::scene::SceneNode = #p; }
        });
        let items = cx.items(&self.items, self.parent.as_ref().map(|_| &root), true);
        quote! {
            #head
            #parent
            #items
        }
    }
}

/// What sets property `name` to `value` on the `Style` named `at`.
fn set_style(at: &Ident, name: &str, value: &Value, span: Span) -> TokenStream {
    match value {
        Value::Text(t) => {
            let name = LitStr::new(name, span);
            quote! {
                // Checked as it compiled.
                let _ = #at.set(#name, #t);
            }
        }
        Value::Expr(e) => {
            let m = TYPED.iter().find(|(t, _)| *t == name).map_or("fill", |(_, m)| m);
            let m = Ident::new(m, span);
            quote! { #at = #at.#m(#e); }
        }
        _ => TokenStream::new(),
    }
}

/// An `on:` handler, given the page and the event (or for `hover`, whether the pointer is on it): a closure of
/// both, of the page alone, or an expression.
fn event_handler(h: &Expr) -> TokenStream {
    match h {
        Expr::Closure(c) => {
            let mut c = c.clone();
            c.capture = Some(Token![move](Span::call_site()));
            if c.inputs.len() == 1 {
                c.inputs.push(syn::parse_quote!(_));
            }
            quote! { #c }
        }
        _ => quote! { move |_, _| { #h; } },
    }
}

/// A click's handler: a closure of the page's (`|doc| ..`, made `move`), or an expression run on the click.
fn click_handler(h: &Expr) -> TokenStream {
    match h {
        Expr::Closure(c) => {
            let mut c = c.clone();
            c.capture = Some(Token![move](Span::call_site()));
            quote! { #c }
        }
        _ => quote! { move |_| { #h; } },
    }
}

impl Cx {
    fn items(&self, items: &[Named], parent: Option<&Ident>, top: bool) -> TokenStream {
        let mut out = TokenStream::new();
        for named in items {
            out.extend(self.item(named, parent, top));
        }
        out
    }

    fn item(&self, named: &Named, parent: Option<&Ident>, top: bool) -> TokenStream {
        let scene = &self.scene;
        match &named.item {
            Item::Let(stmt) => stmt.to_token_stream(),
            Item::For { pat, items, body } => {
                let inner = self.items(body, parent, false);
                quote! { for #pat in #items { #inner } }
            }
            Item::If { cond, body, otherwise } => {
                let inner = self.items(body, parent, false);
                let otherwise = otherwise.as_ref().map(|o| {
                    let o = self.items(o, parent, false);
                    quote! { else { #o } }
                });
                quote! { if #cond { #inner } #otherwise }
            }
            Item::Node {
                kind,
                classes,
                args,
                props,
                body,
                click,
            } => {
                let view3d = &self.view3d;
                let n = self.count.get();
                self.count.set(n + 1);
                let node = named
                    .name
                    .clone()
                    .unwrap_or_else(|| Ident::new(&format!("__sprig_node{n}"), Span::mixed_site()));
                let mut shape = quote_spanned! {kind.span()=> #view3d::scene::Shape::#kind(#(#args),*) };
                let mut after = TokenStream::new();
                let mut style = TokenStream::new();
                let mut base = quote! { #view3d::scene::Style::new() };
                let at = Ident::new("__sprig_style", Span::mixed_site());
                let mut states: Vec<(&str, TokenStream)> = Vec::new();
                for p in props {
                    let name = p.name.as_str();
                    match (&p.value, name) {
                        (Value::Class(on), _) => {
                            let class = LitStr::new(&name["class:".len()..], p.span);
                            after.extend(quote! { #scene.set_class(#node, #class, #on); });
                        }
                        (Value::Expr(e), "facing-camera") => match e {
                            Expr::Lit(syn::ExprLit {
                                lit: syn::Lit::Bool(b), ..
                            }) => {
                                if b.value {
                                    shape = quote! { #shape.facing_camera() };
                                }
                            }
                            _ => {
                                return syn::Error::new(p.span, "`facing-camera = true` or `false`").to_compile_error();
                            }
                        },
                        (Value::Expr(e), "along") => match e {
                            Expr::Tuple(t) if t.elems.len() == 2 => {
                                let (a, b) = (&t.elems[0], &t.elems[1]);
                                shape = quote! { #shape.along(#a, #b) };
                            }
                            _ => {
                                return syn::Error::new(p.span, "`along = (across, up)`").to_compile_error();
                            }
                        },
                        (Value::Expr(e), "normal" | "taper" | "from") => {
                            let m = Ident::new(name, p.span);
                            shape = quote! { #shape.#m(#e) };
                        }
                        (Value::Expr(e), "style") => {
                            base = quote_spanned! {p.span=> { let s: #view3d::scene::Style = #e; s } };
                        }
                        (Value::Expr(e), "transform") => {
                            after.extend(quote! { #scene.set_transform(#node, #e); });
                        }
                        (Value::Expr(e), "name") => {
                            after.extend(quote! {
                                #scene.set_name(#node, ::core::option::Option::Some(::core::convert::AsRef::<str>::as_ref(&(#e))));
                            });
                        }
                        (Value::Expr(e), "material") => {
                            after.extend(quote! {
                                #scene.use_material(#node, ::core::option::Option::Some(::core::convert::AsRef::<str>::as_ref(&(#e))));
                            });
                        }
                        (Value::On(h), _) => {
                            let Some((ui, view)) = &self.ui else {
                                return syn::Error::new(
                                    p.span,
                                    "a handler needs the UI that runs it: `scene! { ui, doc, view; .. }`",
                                )
                                .to_compile_error();
                            };
                            let k = &self.krate;
                            let h = event_handler(h);
                            if name == "on:hover" {
                                after.extend(quote! { #ui.on_scene_hover(#view, #node, #h); });
                            } else {
                                let v = EVENTS
                                    .iter()
                                    .find(|(e, _)| *e == &name["on:".len()..])
                                    .map_or("Press", |(_, v)| v);
                                let v = Ident::new(v, p.span);
                                after.extend(quote! { #ui.on_scene_event(#view, #node, #k::On::#v, #h); });
                            }
                        }
                        (Value::State(state, v), _) => {
                            let prop = &name[name.find(':').map_or(0, |i| i + 1)..];
                            let set = set_style(&at, prop, v, p.span);
                            match states.iter_mut().find(|(s, _)| s == state) {
                                Some((_, t)) => t.extend(set),
                                None => states.push((state, set)),
                            }
                        }
                        (v, _) => style.extend(set_style(&at, name, v, p.span)),
                    }
                }
                for (state, set) in states {
                    let state = Ident::new(state, Span::call_site());
                    after.extend(quote! {{
                        let mut #at = #view3d::scene::Style::new();
                        #set
                        let _ = #scene.set_state_style(#node, #view3d::scene::NodeState::#state, #at);
                    }});
                }
                if let Some(h) = click {
                    let Some((ui, view)) = &self.ui else {
                        return syn::Error::new_spanned(
                            h,
                            "a handler needs the UI that runs it: `scene! { ui, doc, view; .. }`",
                        )
                        .to_compile_error();
                    };
                    let h = click_handler(h);
                    after.extend(quote! { #ui.on_scene_click(#view, #node, #h); });
                }
                for c in classes {
                    after.extend(quote! { #scene.set_class(#node, #c, true); });
                }
                if !style.is_empty() || props.iter().any(|p| p.name == "style") {
                    after.extend(quote! {
                        let mut #at = #base;
                        #style
                        #scene.set_style(#node, #at);
                    });
                }
                let add = match parent {
                    Some(p) if top => quote! {
                        #scene.add_to(#p, #shape).expect("the scene's parent node is in the scene")
                    },
                    Some(p) => quote! { #scene.add_to(#p, #shape).expect("a node just added is in the scene") },
                    None => quote! { #scene.add(#shape) },
                };
                let children = body.as_ref().map(|b| self.items(b, Some(&node), false));
                let unused = named.name.is_some().then(|| quote! { let _ = #node; });
                quote! {
                    let #node: #view3d::scene::SceneNode = #add;
                    #after
                    #children
                    #unused
                }
            }
        }
    }
}
