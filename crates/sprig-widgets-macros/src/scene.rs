//! The `scene!` macro: a 3D view's scene written as `ui!` writes a page, a tree of nodes with classes and
//! properties, turned into the calls that build it. Each node's kind is a shape of `Shape`'s, with its arguments,
//! then its properties named as CSS names them; a value written as a string is checked as it compiles, by the
//! parser the scene itself uses.

use proc_macro2::{Span, TokenStream, TokenTree};
use quote::{ToTokens, quote, quote_spanned};
use syn::parse::{Parse, ParseStream};
use syn::{Expr, Ident, LitStr, Token, braced, parenthesized};

use crate::{distance, parse_name};

/// The scene's own reading of its properties, shared with `sprig-paint` so what compiles is what it takes.
#[allow(dead_code, unused_imports, clippy::all)]
mod paint {
    pub use sprig_style::values::Color;

    #[derive(Clone, Copy, Debug, PartialEq)]
    pub enum Length {
        Px(f32),
        World(f32),
        View(f32),
    }
    pub use Length::{Px, View, World};

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum LineCap {
        Butt,
        Round,
        Square,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum LineJoin {
        Miter,
        Round,
        Bevel,
    }

    pub mod scene {
        #[path = "../../../../../sprig-paint/src/view3d/scene/style.rs"]
        pub mod style;
    }
}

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

/// `$crate; scene, parent; items`
struct Input {
    krate: TokenStream,
    scene: Expr,
    parent: Option<Expr>,
    items: Vec<Named>,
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
        let scene = input.parse()?;
        let parent = if input.peek(Token![,]) {
            input.parse::<Token![,]>()?;
            Some(input.parse()?)
        } else {
            None
        };
        input.parse::<Token![;]>()?;
        Ok(Input {
            krate,
            scene,
            parent,
            items: parse_items(input)?,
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
        Ok(Item::Node {
            kind,
            classes,
            args,
            props,
            body,
        })
    }
}

/// Whether what's next is a property, `name = value` or `class:name = on`, rather than an argument.
fn is_prop(input: ParseStream<'_>) -> bool {
    let f = input.fork();
    match parse_name(&f) {
        Ok((name, _)) => (f.peek(Token![=]) && !f.peek(Token![==])) || (name == "class" && f.peek(Token![:])),
        Err(_) => false,
    }
}

fn parse_prop(input: ParseStream<'_>) -> syn::Result<Prop> {
    let (name, span) = parse_name(input)?;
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
    let value = if styled && input.peek(LitStr) {
        let text: LitStr = input.parse()?;
        let mut style = paint::scene::style::Style::default();
        style
            .set(&name, &text.value())
            .map_err(|e| syn::Error::new(text.span(), e.to_string()))?;
        Value::Text(text)
    } else {
        let e: Expr = input.parse()?;
        if styled && !TYPED.iter().any(|(p, _)| *p == name) {
            return Err(syn::Error::new(
                span,
                format!("`{name}` is written as CSS writes it, in a string: `{name} = \"..\"`"),
            ));
        }
        Value::Expr(e)
    };
    Ok(Prop { name, span, value })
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
    count: std::cell::Cell<usize>,
}

impl Input {
    fn expand(self) -> TokenStream {
        let k = &self.krate;
        let cx = Cx {
            scene: Ident::new("__sprig_scene", Span::mixed_site()),
            view3d: quote! { #k::__view3d },
            count: std::cell::Cell::new(0),
        };
        let (scene, view3d, scene_e) = (&cx.scene, &cx.view3d, &self.scene);
        let root = Ident::new("__sprig_root", Span::mixed_site());
        let parent = self.parent.as_ref().map(|p| {
            quote! { let #root: #view3d::scene::SceneNode = #p; }
        });
        let items = cx.items(&self.items, self.parent.as_ref().map(|_| &root), true);
        quote! {
            let #scene: &mut #view3d::scene::Scene = #scene_e;
            #parent
            #items
        }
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
                        (Value::Text(t), _) => {
                            let name = LitStr::new(name, p.span);
                            style.extend(quote! {
                                // Checked as it compiled.
                                let _ = #at.set(#name, #t);
                            });
                        }
                        (Value::Expr(e), _) => {
                            let m = TYPED.iter().find(|(t, _)| *t == name).map_or("fill", |(_, m)| m);
                            let m = Ident::new(m, p.span);
                            style.extend(quote! { #at = #at.#m(#e); });
                        }
                    }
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
