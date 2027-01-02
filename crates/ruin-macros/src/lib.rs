//! The `ui!` macro of `ruin::widgets`, `css!`, `#[derive(Inspect)]`, `#[derive(Bind)]` and `#[calls]`: use them from
//! there (`ruin::widgets::ui!`, `ruin::css!`, `ruin::im::Inspect`, `ruin::bind::Bind`),
//! which tells `ui!` where the crate is.
//!
//! It turns markup-like Rust into the calls that build a tree of widgets, checking at compile time what it can:
//! that each widget is one there is and has the arguments it takes, that each plain element is an HTML element,
//! that elements that hold nothing are given nothing, and that no handler is written as an `on...` attribute.

use std::collections::{BTreeMap, BTreeSet};

use proc_macro2::{Span, TokenStream, TokenTree};
use quote::{ToTokens, quote, quote_spanned};
use syn::ext::IdentExt as _;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{Expr, Ident, LitStr, Token, braced, bracketed, parenthesized};

mod bind;
mod css;
mod inspect;
mod packed;
mod page;
mod scene;
mod specs;
mod words;

// Ruin's markup and CSS readers, so the macros read a sheet as ruin will.
use ruin_css::{dom, style};

use specs::{TAGS, VOID, WIDGETS};

/// The scene's own reading of its properties, ruin's `paint/view3d/scene/style.rs`, so what compiles is what it
/// takes.
#[allow(dead_code, unused_imports, clippy::all)]
#[path = "."]
mod paint {
    pub(crate) use crate::style as css;
    pub use crate::style::values::Color;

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

    // The paths name only folders that exist, as a path through one that doesn't fails on Linux.
    #[path = "."]
    pub mod scene {
        #[path = "../../ruin-paint/src/paint/view3d/scene/style.rs"]
        pub mod style;
    }
}

/// A style sheet written as CSS, checked as it compiles: `css! { .quest { display: flex; gap: 10px } }` is the
/// sheet's text, a `&'static str` for [`Document::set_stylesheet`](https://docs.rs/ruin/latest/ruin/document/).
///
/// Write CSS as in a `.css` file, with Rust comments (`//` and `/* */`) between the rules. A property Ruin
/// doesn't know, a value it can't read or a selector it refuses is a compile error on the token it starts at, with
/// the fix when Ruin knows one, where a string would only show up as a diagnostic at run time:
///
/// ```ignore
/// doc.set_stylesheet("app.css", ruin::css! {
///     // The accent the theme's widgets use.
///     body.ru-root { --ru-accent: #ff8a3d; background: linear-gradient(160deg, #2a1d14, #120d0a) }
///     .gold { color: #ffd166; font-weight: 700 }
///     .quest:hover { background: rgba(255, 255, 255, 0.08); transition: background-color 0.3s }
/// });
/// ```
///
/// Rust reads the CSS as its own tokens first, which costs two things: strings take double quotes (`"Inter"`,
/// not `'Inter'`), and a color whose digits Rust reads as a broken number (a digit, then an `e` and a letter, as
/// in `#3ecf8e`) is written as a string after its `#`, with a space, which Rust 2024 asks for:
/// `# "3ecf8e"`.
///
/// ```
/// # use ruin_macros as ruin;
/// let sheet: &str = ruin::css! { .a { color: # "3ecf8e"; margin: 0 auto } };
/// assert_eq!(sheet, ".a { color: #3ecf8e; margin: 0 auto }");
/// ```
///
/// ```compile_fail
/// # use ruin_macros as ruin;
/// // error: unknown property `colour`
/// let sheet: &str = ruin::css! { .a { colour: red } };
/// ```
#[proc_macro]
pub fn css(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    css::expand(input)
}

/// Rows of a property grid for a struct's fields, and a picker for an enum: see `ruin::im::Inspect`.
#[proc_macro_derive(Inspect, attributes(inspect))]
pub fn inspect(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    inspect::expand(input)
}

/// Lets a page read a type's values by name: see `ruin::bind::Bind`.
#[proc_macro_derive(Bind)]
pub fn bind(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    bind::expand(input)
}

/// Lets a page call the methods of an `impl` by name: see `ruin::bind::calls`.
#[proc_macro_attribute]
pub fn calls(args: proc_macro::TokenStream, input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    bind::calls(args, input)
}

/// A text put in the program and packed as it compiles: see `ruin::packed`.
#[doc(hidden)]
#[proc_macro]
pub fn packed(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    packed::expand(input)
}

/// A page put in the program and cooked as it compiles: see `ruin::page!`.
#[proc_macro]
pub fn page(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    page::expand(input)
}

/// Builds nodes of a 3D view's scene: see `ruin::widgets::scene!`.
#[proc_macro]
pub fn scene(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    scene::expand(input)
}

/// Builds a tree of widgets: see `ruin::widgets::ui!`.
#[proc_macro]
pub fn ui(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    match syn::parse::<Input>(input) {
        Ok(input) => input.expand().into(),
        Err(e) => e.to_compile_error().into(),
    }
}

thread_local! {
    /// The components the `ui!` being read lists, which are the app's own even when Ruin has a widget of that name.
    static LISTED: std::cell::RefCell<BTreeSet<String>> = const { std::cell::RefCell::new(BTreeSet::new()) };
}

/// `$crate; ui, doc, parent; [vars] use [components] items`
struct Input {
    krate: TokenStream,
    ui: Expr,
    doc: Expr,
    parent: Expr,
    vars: BTreeSet<String>,
    /// The app's own components, called by their bare names.
    components: BTreeSet<String>,
    items: Vec<Named>,
}

/// An item, perhaps named (`name @ item`) so later items can use what it made.
struct Named {
    name: Option<Ident>,
    item: Item,
}

enum Item {
    Text(LitStr),
    If {
        cond: Expr,
        body: Vec<Named>,
    },
    For {
        item: Ident,
        items: Expr,
        key: Expr,
        body: Vec<Named>,
    },
    Widget {
        name: Ident,
        args: Vec<Expr>,
        options: words::Options,
        body: Option<Vec<Named>>,
        handler: Option<Expr>,
    },
    /// A dock, whose panels are built by name.
    Dock {
        name: Ident,
        layout: Expr,
        options: words::Options,
        arms: Vec<words::Arm>,
    },
    /// A property's row for several objects, or a list of them: what's built for a value the row names.
    PropOf {
        name: Ident,
        args: Vec<Expr>,
        options: words::Options,
        value: Ident,
        body: Vec<Named>,
    },
    /// A table whose cells hold widgets: what's built for a row's item and a column, which the page names.
    TableWith {
        name: Ident,
        args: Vec<Expr>,
        options: words::Options,
        item: Ident,
        column: Ident,
        body: Vec<Named>,
    },
    Element {
        tag: Ident,
        classes: Vec<String>,
        attrs: Vec<Attr>,
        body: Option<Vec<Named>>,
        handler: Option<Expr>,
    },
    /// A component of the app's own: a function given the UI, the page, the parent and the arguments, returning
    /// the element it made. `bare` when it's called by a name `use [..]` lists, not a path.
    Component {
        path: syn::Path,
        bare: bool,
        args: Vec<Expr>,
        body: Option<Vec<Named>>,
        handler: Option<Expr>,
    },
}

struct Attr {
    name: String,
    span: Span,
    value: AttrValue,
}

enum AttrValue {
    /// Written into the element's markup.
    Static(LitStr),
    /// Kept what the expression shows.
    Bound(Expr),
    /// `class:name = {on}`: the class while `on` is true.
    Class(Expr),
    /// `on:event = handler`: the handler of the events of that kind that come to the element or up to it.
    On(Expr),
    /// `style:property = "value"`: a declaration of the element's style, checked as it compiles.
    StyleStatic(LitStr),
    /// `style:property = value`: a declaration whose value follows what the expression shows.
    StyleBound(Expr),
}

/// The events `on:` takes, and the [`EventKind`](https://docs.rs/ruin/latest/ruin/document/) each is. `hover` is apart: it
/// isn't an event but a state, the pointer coming onto the element and leaving it.
const EVENTS: &[(&str, &str)] = &[
    ("press", "Press"),
    ("release", "Release"),
    ("drag", "Drag"),
    ("click", "Click"),
    ("keyboard", "Keyboard"),
    ("key", "Key"),
    ("text", "Text"),
    ("focus", "Focus"),
    ("edit", "Edit"),
    ("submit", "Submit"),
    ("contextmenu", "ContextMenu"),
    ("wheel", "Wheel"),
    ("dragstart", "DragStart"),
    ("dragenter", "DragEnter"),
    ("dragleave", "DragLeave"),
    ("drop", "Drop"),
    ("dragend", "DragEnd"),
];

/// Whether `property: value` (`inherit` when there's no value, to check only the property) is a declaration Ruin
/// reads, and if not, why not.
fn check_style(property: &str, value: Option<&str>) -> Result<(), String> {
    let text = format!(".x {{ {property}: {} }}", value.unwrap_or("inherit"));
    let mut diags = Vec::new();
    style::sheet::parse_sheet(
        &text,
        dom::SourceId(0),
        0,
        style::sheet::Origin::Author,
        &mut dom::Atoms::default(),
        &mut diags,
    );
    diags.first().map_or(Ok(()), |d| Err(css::message(d)))
}

impl Parse for Input {
    fn parse(input: ParseStream<'_>) -> syn::Result<Input> {
        // `$crate` arrives as one ident-like token: take everything up to the `;`.
        let mut krate = TokenStream::new();
        while !input.peek(Token![;]) {
            krate.extend([input.parse::<TokenTree>()?]);
        }
        input.parse::<Token![;]>()?;
        let ui = input.parse()?;
        input.parse::<Token![,]>()?;
        let doc = input.parse()?;
        input.parse::<Token![,]>()?;
        let parent = input.parse()?;
        input.parse::<Token![;]>()?;
        let mut vars = BTreeSet::new();
        if input.peek(syn::token::Bracket) {
            let inner;
            bracketed!(inner in input);
            for v in Punctuated::<Ident, Token![,]>::parse_terminated(&inner)? {
                vars.insert(v.to_string());
            }
        }
        let mut components = BTreeSet::new();
        if input.peek(Token![use]) {
            input.parse::<Token![use]>()?;
            let inner;
            bracketed!(inner in input);
            for c in Punctuated::<Ident, Token![,]>::parse_terminated(&inner)? {
                components.insert(c.to_string());
            }
        }
        LISTED.set(components.clone());
        let items = parse_items(input)?;
        Ok(Input {
            krate,
            ui,
            doc,
            parent,
            vars,
            components,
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
        items.push(input.parse()?);
    }
    Ok(items)
}

fn parse_body(input: ParseStream<'_>) -> syn::Result<Vec<Named>> {
    let inner;
    braced!(inner in input);
    parse_items(&inner)
}

impl Parse for Named {
    fn parse(input: ParseStream<'_>) -> syn::Result<Named> {
        let name = if input.peek(Ident) && input.peek2(Token![@]) {
            let name = input.parse()?;
            input.parse::<Token![@]>()?;
            Some(name)
        } else {
            None
        };
        Ok(Named {
            name,
            item: input.parse()?,
        })
    }
}

impl Parse for Item {
    fn parse(input: ParseStream<'_>) -> syn::Result<Item> {
        if input.peek(LitStr) {
            return Ok(Item::Text(input.parse()?));
        }
        if input.peek(Token![if]) {
            input.parse::<Token![if]>()?;
            let cond = Expr::parse_without_eager_brace(input)?;
            let body = parse_body(input)?;
            return Ok(Item::If { cond, body });
        }
        if input.peek(Token![for]) {
            input.parse::<Token![for]>()?;
            let item = input.parse()?;
            input.parse::<Token![in]>()?;
            let items = Expr::parse_without_eager_brace(input)?;
            let by: Ident = input.parse()?;
            if by != "by" {
                return Err(syn::Error::new(
                    by.span(),
                    "a list is keyed: `for item in items by key { .. }`, the key computed from `item` (a `&T`)",
                ));
            }
            let key = Expr::parse_without_eager_brace(input)?;
            let body = parse_body(input)?;
            return Ok(Item::For { item, items, key, body });
        }
        let path_start = input.peek(Token![self])
            || input.peek(Token![Self])
            || input.peek(Token![super])
            || input.peek(Token![crate])
            || (input.peek(Ident) && input.peek2(Token![::]));
        if path_start {
            let path = syn::Path::parse_mod_style(input)?;
            return parse_component(input, path, false);
        }
        let name: Ident = input.parse()?;
        let n = name.to_string();
        // The app's own first, so that a widget Ruin gets later takes no name from it.
        if input.peek(syn::token::Paren) && LISTED.with_borrow(|l| l.contains(&n)) {
            return parse_component(input, name.into(), true);
        }
        // A widget's classes are named in its call, so `button.x` is the plain element where `button(..)` is the
        // widget. `table` and `option` are the widgets only when they're given values.
        let element = TAGS.contains(&n.as_str())
            && (input.peek(Token![.]) || (matches!(n.as_str(), "table" | "option") && !words::given_values(input)));
        if let Some(spec) = WIDGETS.iter().find(|w| w.name == n).filter(|_| !element) {
            // A widget is always a call, `separator()`, so it reads apart from a plain element (`div { .. }`).
            if !input.peek(syn::token::Paren) {
                let call = if spec.body {
                    format!("{n}() {{ .. }}")
                } else {
                    format!("{n}()")
                };
                return Err(syn::Error::new(
                    name.span(),
                    format!("`{n}` is a widget, written as a call: `{call}`"),
                ));
            }
            let (mut args, options) = words::parse_args(input, &n)?;
            let wanted = spec.args.len();
            // A tree's row takes a third when it holds rows: whether it's open.
            let third = n == "tree_item" && args.len() == 3;
            if args.len() < wanted || (!spec.more && !third && args.len() > wanted) {
                let takes = if wanted == 0 {
                    "no arguments".to_owned()
                } else {
                    format!("({})", spec.args.join(", "))
                };
                let plain = match n.as_str() {
                    "table" | "option" => format!(": the plain element is given no values, `{n} {{ .. }}`"),
                    _ => String::new(),
                };
                return Err(syn::Error::new(
                    name.span(),
                    format!("`{n}` takes {takes}, given {}{plain}", args.len()),
                ));
            }
            if n == "dock" && input.peek(syn::token::Brace) {
                return Ok(Item::Dock {
                    arms: words::parse_arms(input, &name)?,
                    layout: args.remove(0),
                    name,
                    options,
                });
            }
            if matches!(n.as_str(), "prop_many" | "prop_list") && input.peek(syn::token::Brace) {
                let (value, body) = words::parse_named_body(input, &name)?;
                return Ok(Item::PropOf {
                    name,
                    args,
                    options,
                    value,
                    body,
                });
            }
            if n == "table_with" && input.peek(syn::token::Brace) {
                let (item, column, body) = words::parse_cell_body(input, &name)?;
                return Ok(Item::TableWith {
                    name,
                    args,
                    options,
                    item,
                    column,
                    body,
                });
            }
            let body = if input.peek(syn::token::Brace) {
                if !spec.body {
                    return Err(syn::Error::new(name.span(), format!("`{n}` holds no children")));
                }
                Some(parse_body(input)?)
            } else if spec.body && n != "tree_item" {
                return Err(syn::Error::new(
                    name.span(),
                    format!("`{n}` holds children: `{n}(..) {{ .. }}`"),
                ));
            } else {
                None
            };
            words::check(&name, args.len(), body.as_deref())?;
            let handler = parse_handler(input)?;
            if handler.is_some() && !spec.handler {
                return Err(syn::Error::new(name.span(), format!("`{n}` takes no handler")));
            }
            return Ok(Item::Widget {
                name,
                args,
                options,
                body,
                handler,
            });
        }
        if TAGS.contains(&n.as_str()) {
            return parse_element(input, name);
        }
        // A call of something else is a component of the app's own: whether `use [..]` lists it is checked as
        // it's expanded, which knows the list.
        if input.peek(syn::token::Paren) {
            return parse_component(input, name.into(), true);
        }
        let near = WIDGETS
            .iter()
            .map(|w| w.name)
            .chain(TAGS.iter().copied())
            .min_by_key(|w| distance(w, &n))
            .filter(|w| distance(w, &n) <= 2);
        let msg = match near {
            Some(w) => format!("no widget or element `{n}`: did you mean `{w}`?"),
            None => format!("no widget or element `{n}`"),
        };
        Err(syn::Error::new(name.span(), msg))
    }
}

/// A component's call, after its name or path: `(args) { children } => handler`, the last two if it has them.
fn parse_component(input: ParseStream<'_>, path: syn::Path, bare: bool) -> syn::Result<Item> {
    let inner;
    parenthesized!(inner in input);
    let args = Punctuated::<Expr, Token![,]>::parse_terminated(&inner)?
        .into_iter()
        .collect();
    let body = if input.peek(syn::token::Brace) {
        Some(parse_body(input)?)
    } else {
        None
    };
    let handler = parse_handler(input)?;
    Ok(Item::Component {
        path,
        bare,
        args,
        body,
        handler,
    })
}

fn parse_handler(input: ParseStream<'_>) -> syn::Result<Option<Expr>> {
    if input.peek(Token![=>]) {
        input.parse::<Token![=>]>()?;
        Ok(Some(input.parse()?))
    } else {
        Ok(None)
    }
}

/// A hyphenated name: `ru-button`, `aria-label`, `data-id`.
fn parse_name(input: ParseStream<'_>) -> syn::Result<(String, Span)> {
    let first = Ident::parse_any(input)?;
    let span = first.span();
    let mut name = first.to_string();
    while input.peek(Token![-]) {
        input.parse::<Token![-]>()?;
        name.push('-');
        name.push_str(&Ident::parse_any(input)?.to_string());
    }
    Ok((name, span))
}

fn parse_element(input: ParseStream<'_>, tag: Ident) -> syn::Result<Item> {
    let mut classes = Vec::new();
    while input.peek(Token![.]) {
        input.parse::<Token![.]>()?;
        classes.push(parse_name(input)?.0);
    }
    let mut attrs = Vec::new();
    if input.peek(syn::token::Paren) {
        let inner;
        parenthesized!(inner in input);
        while !inner.is_empty() {
            let (name, span) = parse_name(&inner)?;
            if (name == "on" || name == "style") && inner.peek(Token![:]) {
                inner.parse::<Token![:]>()?;
                let attr = if name == "on" {
                    parse_on(&inner)?
                } else {
                    parse_style(&inner)?
                };
                if attrs
                    .iter()
                    .any(|a: &Attr| a.name == attr.name && same_kind(&a.value, &attr.value))
                {
                    return Err(syn::Error::new(
                        attr.span,
                        format!("`{name}:{}` is given twice", attr.name),
                    ));
                }
                attrs.push(attr);
                if !inner.is_empty() {
                    inner.parse::<Token![,]>()?;
                }
                continue;
            }
            if name.starts_with("on") && name.len() > 2 {
                let event = &name[2..];
                let fix = if EVENTS.iter().any(|(e, _)| *e == event) || event == "mouseenter" {
                    format!("`on:{}`", if event == "mouseenter" { "hover" } else { event })
                } else {
                    "`=> handler` after the element for activation, or `on:event`".to_owned()
                };
                return Err(syn::Error::new(
                    span,
                    format!("`{name}` isn't run: handle it with {fix}"),
                ));
            }
            let value = if name == "class" && inner.peek(Token![:]) {
                inner.parse::<Token![:]>()?;
                let (class, span) = parse_name(&inner)?;
                inner.parse::<Token![=]>()?;
                let on = inner.parse()?;
                attrs.push(Attr {
                    name: class,
                    span,
                    value: AttrValue::Class(on),
                });
                if !inner.is_empty() {
                    inner.parse::<Token![,]>()?;
                }
                continue;
            } else {
                inner.parse::<Token![=]>()?;
                if inner.peek(LitStr) {
                    AttrValue::Static(inner.parse()?)
                } else {
                    AttrValue::Bound(inner.parse()?)
                }
            };
            if attrs
                .iter()
                .any(|a: &Attr| a.name == name && matches!(a.value, AttrValue::Static(_) | AttrValue::Bound(_)))
            {
                return Err(syn::Error::new(span, format!("`{name}` is given twice")));
            }
            if name == "class" && matches!(value, AttrValue::Bound(_)) {
                return Err(syn::Error::new(
                    span,
                    "a class that comes and goes is `class:name = on`",
                ));
            }
            attrs.push(Attr { name, span, value });
            if !inner.is_empty() {
                inner.parse::<Token![,]>()?;
            }
        }
    }
    let body = if input.peek(syn::token::Brace) {
        if VOID.contains(&tag.to_string().as_str()) {
            return Err(syn::Error::new(tag.span(), format!("`<{tag}>` holds nothing")));
        }
        Some(parse_body(input)?)
    } else {
        None
    };
    let handler = parse_handler(input)?;
    Ok(Item::Element {
        tag,
        classes,
        attrs,
        body,
        handler,
    })
}

/// Whether two attributes are written the same way, so the same name in both is one given twice.
fn same_kind(a: &AttrValue, b: &AttrValue) -> bool {
    let kind = |v: &AttrValue| match v {
        AttrValue::Static(_) | AttrValue::Bound(_) => 0,
        AttrValue::Class(_) => 1,
        AttrValue::On(_) => 2,
        AttrValue::StyleStatic(_) | AttrValue::StyleBound(_) => 3,
    };
    kind(a) == kind(b)
}

/// `on:event = handler`, after `on:`.
fn parse_on(input: ParseStream<'_>) -> syn::Result<Attr> {
    let (event, span) = parse_name(input)?;
    // A name with a hyphen in it is an event of the app's own, raised with `Document::emit`.
    if event != "hover" && !event.contains('-') && !EVENTS.iter().any(|(e, _)| *e == event) {
        let msg = match event.as_str() {
            "click" | "activate" => "activation is handled with `=> handler` after the element".to_owned(),
            _ => {
                let near = EVENTS
                    .iter()
                    .map(|(e, _)| *e)
                    .chain(["hover"])
                    .min_by_key(|e| distance(e, &event))
                    .filter(|e| distance(e, &event) <= 2);
                match near {
                    Some(e) => format!("no event `{event}`: did you mean `{e}`?"),
                    None => format!("no event `{event}`"),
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
            "`on:hover` is a closure given the page and whether the pointer is on it: `|doc, over| ..`",
        ));
    }
    if params.is_some_and(|n| n > 2) {
        return Err(syn::Error::new(
            span,
            "a handler is given the page and the event: `|doc, e| ..`, `|doc| ..`, or an expression",
        ));
    }
    Ok(Attr {
        name: event,
        span,
        value: AttrValue::On(handler),
    })
}

/// `style:property = value`, after `style:`: a custom property (`--accent`) or one Ruin knows.
fn parse_style(input: ParseStream<'_>) -> syn::Result<Attr> {
    let (property, span) = if input.peek(Token![-]) {
        let span = input.parse::<Token![-]>()?.span;
        input.parse::<Token![-]>()?;
        (format!("--{}", parse_name(input)?.0), span)
    } else {
        parse_name(input)?
    };
    input.parse::<Token![=]>()?;
    let value = if input.peek(LitStr) {
        let v: LitStr = input.parse()?;
        check_style(&property, Some(&v.value())).map_err(|e| syn::Error::new(v.span(), e))?;
        AttrValue::StyleStatic(v)
    } else {
        check_style(&property, None).map_err(|e| syn::Error::new(span, e))?;
        AttrValue::StyleBound(input.parse()?)
    };
    Ok(Attr {
        name: property,
        span,
        value,
    })
}

/// How many letters to change, add or take away to make `a` into `b`.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut last = row[0];
        row[0] = i + 1;
        for (j, &cb) in b.iter().enumerate() {
            let next = (last + usize::from(ca != cb)).min(row[j] + 1).min(row[j + 1] + 1);
            last = row[j + 1];
            row[j + 1] = next;
        }
    }
    row[b.len()]
}

/// Escapes `text` for an attribute's value in double quotes.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;")
}

/// What expanding needs: the crate, the names of the UI, the page and the parent, and the values to clone into
/// closures.
#[derive(Clone)]
struct Cx {
    krate: TokenStream,
    ui: Ident,
    doc: Ident,
    parent: Ident,
    vars: BTreeSet<String>,
    components: BTreeSet<String>,
    /// The tree view whose rows are being written.
    tree: Option<Ident>,
}

impl Input {
    fn expand(self) -> TokenStream {
        let site = Span::mixed_site();
        let cx = Cx {
            krate: self.krate,
            ui: Ident::new("__ruin_ui", site),
            doc: Ident::new("__ruin_doc", site),
            parent: Ident::new("__ruin_parent", site),
            vars: self.vars,
            components: self.components,
            tree: None,
        };
        let (k, ui, doc, parent) = (&cx.krate, &cx.ui, &cx.doc, &cx.parent);
        let (ui_e, doc_e, parent_e) = (&self.ui, &self.doc, &self.parent);
        let items = cx.items(&self.items);
        quote! {
            let #ui: &mut #k::Ui = #ui_e;
            let #doc: &mut #k::Document = #doc_e;
            let #parent: #k::NodeId = #parent_e;
            #items
        }
    }
}

impl Cx {
    fn items(&self, items: &[Named]) -> TokenStream {
        let mut out = TokenStream::new();
        for named in items {
            let made = self.item(&named.item);
            out.extend(match &named.name {
                Some(name) => quote! { let #name = #made; },
                None => quote! { #made; },
            });
        }
        out
    }

    /// `let a = a.clone();` for each value of the page's in `tokens`.
    fn clones(&self, tokens: TokenStream, skip: Option<&Ident>) -> TokenStream {
        // Each name as the page wrote it, so it means what the page's code means by it.
        let mut found = BTreeMap::new();
        scan(tokens, &self.vars, &mut found);
        if let Some(skip) = skip {
            found.remove(&skip.to_string());
        }
        let found = found.into_values();
        // A method call, so a `&Var` is cloned into a `Var`, not into another reference.
        quote! { #(let #found = #found.clone();)* }
    }

    /// A closure of `body`, given the values it reads: `move || body`.
    fn closure(&self, body: &Expr) -> TokenStream {
        let clones = self.clones(body.to_token_stream(), None);
        quote! { { #clones move || #body } }
    }

    /// An `on:` handler, given the page and the event (or for `hover`, whether the pointer is on it): a closure
    /// of both, of the page alone, or an expression.
    fn event_handler(&self, h: &Expr) -> TokenStream {
        let clones = self.clones(h.to_token_stream(), None);
        match h {
            Expr::Closure(c) => {
                let mut c = c.clone();
                c.capture = Some(Token![move](Span::call_site()));
                if c.inputs.len() == 1 {
                    c.inputs.push(syn::parse_quote!(_));
                }
                quote! { { #clones #c } }
            }
            _ => quote! { { #clones move |_, _| { #h; } } },
        }
    }

    /// A component of the app's own: its function called with the UI, the page, the parent and the arguments,
    /// a value of the page's passed as a clone, as closures get them. Its children go into what it returns.
    fn component(
        &self,
        path: &syn::Path,
        bare: bool,
        args: &[Expr],
        body: Option<&[Named]>,
        handler: Option<&Expr>,
    ) -> TokenStream {
        let (k, ui, doc, parent) = (&self.krate, &self.ui, &self.doc, &self.parent);
        if bare {
            let n = path.to_token_stream().to_string();
            if !self.components.contains(&n) {
                let near = WIDGETS
                    .iter()
                    .map(|w| w.name)
                    .chain(TAGS.iter().copied())
                    .chain(self.components.iter().map(String::as_str))
                    .min_by_key(|w| distance(w, &n))
                    .filter(|w| distance(w, &n) <= 2);
                let listed =
                    format!("a component of your own is listed after the values, `use [{n}]`, or called by its path");
                let msg = match near {
                    Some(w) => format!("no widget, element or component `{n}`: did you mean `{w}`? ({listed})"),
                    None => format!("no widget, element or component `{n}`: {listed}"),
                };
                return syn::Error::new_spanned(path, msg).to_compile_error();
            }
        }
        let args = args.iter().map(|a| match a {
            Expr::Path(p) if p.path.get_ident().is_some_and(|i| self.vars.contains(&i.to_string())) => {
                quote! { #a.clone() }
            }
            _ => a.to_token_stream(),
        });
        let node = Ident::new("__ruin_node", Span::mixed_site());
        let children = body.map(|b| {
            let inner = self.inside(b);
            quote! { { let #parent = #node; #inner } }
        });
        let on = handler.map(|h| {
            let h = self.handler(h);
            quote! { #ui.on_click(#node, #h); }
        });
        quote! {{
            let #node: #k::NodeId = #path(&mut *#ui, &mut *#doc, #parent, #(#args),*);
            #children
            #on
            #node
        }}
    }

    /// A handler: a closure of the page's (`|doc| ..`, made `move`), or an expression run on activation.
    fn handler(&self, h: &Expr) -> TokenStream {
        let clones = self.clones(h.to_token_stream(), None);
        match h {
            Expr::Closure(c) => {
                let mut c = c.clone();
                c.capture = Some(Token![move](Span::call_site()));
                quote! { { #clones #c } }
            }
            _ => quote! { { #clones move |_| { #h; } } },
        }
    }

    fn item(&self, item: &Item) -> TokenStream {
        let (k, ui, doc, parent) = (&self.krate, &self.ui, &self.doc, &self.parent);
        match item {
            Item::Text(t) => {
                // Named with the page's span, so `#[track_caller]` records the page's line as where it was built.
                let m = Ident::new("static_text", t.span());
                quote_spanned! {t.span()=> #ui.#m(#doc, #parent, #t) }
            }
            Item::If { cond, body } => {
                let show_if = Ident::new("show_if", syn::spanned::Spanned::span(cond));
                let cond = self.closure(cond);
                let inner = self.items(body);
                let clones = self.clones(inner.clone(), None);
                quote! {
                    #ui.#show_if(#doc, #parent, #cond, {
                        #clones
                        move |#ui: &mut #k::Ui, #doc: &mut #k::Document, #parent: #k::NodeId| { #inner }
                    })
                }
            }
            Item::For { item, items, key, body } => {
                let each = Ident::new("each", item.span());
                let key_clones = self.clones(key.to_token_stream(), Some(item));
                // In the row, its item is a value its closures clone.
                let mut row = self.clone();
                row.vars.insert(item.to_string());
                let inner = row.items(body);
                let body_clones = self.clones(inner.clone(), Some(item));
                quote! {
                    #ui.#each(#doc, #parent, &(#items), { #key_clones move |#item: &_| #key }, {
                        #body_clones
                        move |#ui: &mut #k::Ui, #doc: &mut #k::Document, #parent: #k::NodeId, #item| { #inner }
                    })
                }
            }
            Item::Widget {
                name,
                args,
                options,
                body,
                handler,
            } => {
                let before = options.before(self);
                let made = self.widget(name, args, options, body.as_deref(), handler.as_ref());
                if before.is_empty() {
                    made
                } else {
                    quote! {{ #before #made }}
                }
            }
            Item::Dock {
                name,
                layout,
                options,
                arms,
            } => {
                let before = options.before(self);
                let made = self.dock(name, layout, options, arms);
                quote! {{ #before #made }}
            }
            Item::PropOf {
                name,
                args,
                options,
                value,
                body,
            } => {
                let before = options.before(self);
                let made = self.prop_of(name, args, options, value, body);
                quote! {{ #before #made }}
            }
            Item::TableWith {
                name,
                args,
                options,
                item,
                column,
                body,
            } => {
                let before = options.before(self);
                let made = self.table_with(name, args, item, column, body);
                quote! {{ #before #made }}
            }
            Item::Component {
                path,
                bare,
                args,
                body,
                handler,
            } => self.component(path, *bare, args, body.as_deref(), handler.as_ref()),
            Item::Element {
                tag,
                classes,
                attrs,
                body,
                handler,
            } => {
                let mut markup = format!("<{tag}");
                let statics: Vec<&str> = classes.iter().map(String::as_str).collect();
                if !statics.is_empty() {
                    markup.push_str(&format!(" class=\"{}\"", escape(&statics.join(" "))));
                }
                let mut bound = TokenStream::new();
                let node = Ident::new("__ruin_node", Span::mixed_site());
                // The style's declarations: written into the markup while none follows a value, else all kept
                // as one attribute that follows them.
                let mut style = String::new();
                let mut style_bound: Vec<(String, &Expr)> = Vec::new();
                let mut whole_style = None;
                for a in attrs {
                    match &a.value {
                        AttrValue::Static(v) if a.name == "style" => {
                            style.push_str(v.value().trim_end().trim_end_matches(';'));
                            style.push_str("; ");
                        }
                        AttrValue::Bound(_) if a.name == "style" => whole_style = Some(a.span),
                        AttrValue::StyleStatic(v) => style.push_str(&format!("{}: {}; ", a.name, v.value())),
                        AttrValue::StyleBound(e) => style_bound.push((a.name.clone(), e)),
                        _ => {}
                    }
                }
                if let Some(span) = whole_style
                    && (!style.is_empty() || !style_bound.is_empty())
                {
                    return syn::Error::new(
                        span,
                        "a style is given whole (`style = ..`) or by property (`style:width = ..`), not both",
                    )
                    .to_compile_error();
                }
                if style_bound.is_empty() && !style.is_empty() {
                    markup.push_str(&format!(" style=\"{}\"", escape(style.trim_end())));
                } else if !style_bound.is_empty() {
                    let (names, values): (Vec<String>, Vec<&Expr>) = style_bound.into_iter().unzip();
                    let names = names.iter().map(|n| format!("{n}: {{}}; "));
                    let all = quote! { #(#values),* };
                    let clones = self.clones(all, None);
                    let buf = Ident::new("__ruin_style", Span::mixed_site());
                    bound.extend(quote! {
                        #ui.bind_attr(#doc, #node, "style", {
                            #clones
                            move || {
                                let mut #buf = ::std::string::String::from(#style);
                                #(let _ = ::core::fmt::Write::write_fmt(&mut #buf, ::core::format_args!(#names, #values));)*
                                ::core::option::Option::Some(#buf)
                            }
                        });
                    });
                }
                for a in attrs {
                    match &a.value {
                        // Written into the markup above; a whole style given by a value follows it below.
                        AttrValue::Static(_) if a.name == "style" => {}
                        AttrValue::StyleStatic(_) | AttrValue::StyleBound(_) => {}
                        AttrValue::On(h) if a.name == "hover" => {
                            let h = self.event_handler(h);
                            bound.extend(quote! { #ui.on_hover(#doc, #node, #h); });
                        }
                        AttrValue::On(h) if a.name.contains('-') => {
                            let name = LitStr::new(&a.name, a.span);
                            let h = self.event_handler(h);
                            bound.extend(quote! { #ui.on_event(#node, #k::On::Custom(#name), #h); });
                        }
                        AttrValue::On(h) => {
                            let variant = EVENTS.iter().find(|(e, _)| *e == a.name).map_or("Press", |(_, v)| v);
                            let variant = Ident::new(variant, a.span);
                            let h = self.event_handler(h);
                            bound.extend(quote! { #ui.on_event(#node, #k::On::#variant, #h); });
                        }
                        AttrValue::Static(v) => {
                            if a.name == "class" {
                                // Joined with the shorthand classes above, if any.
                                if statics.is_empty() {
                                    markup.push_str(&format!(" class=\"{}\"", escape(&v.value())));
                                } else {
                                    markup = markup.replacen(
                                        &format!(" class=\"{}\"", escape(&statics.join(" "))),
                                        &format!(" class=\"{} {}\"", escape(&statics.join(" ")), escape(&v.value())),
                                        1,
                                    );
                                }
                            } else {
                                markup.push_str(&format!(" {}=\"{}\"", a.name, escape(&v.value())));
                            }
                        }
                        AttrValue::Bound(e) => {
                            let name = LitStr::new(&a.name, a.span);
                            let clones = self.clones(e.to_token_stream(), None);
                            bound.extend(quote! {
                                #ui.bind_attr(#doc, #node, #name, { #clones move || ::core::option::Option::Some(#e) });
                            });
                        }
                        AttrValue::Class(e) => {
                            let name = LitStr::new(&a.name, a.span);
                            let on = self.closure(e);
                            bound.extend(quote! { #ui.bind_class(#doc, #node, #name, #on); });
                        }
                    }
                }
                // A void element has no end tag: `</img>` is a parse warning.
                if VOID.contains(&tag.to_string().as_str()) {
                    markup.push('>');
                } else {
                    markup.push_str(&format!("></{tag}>"));
                }
                let markup = LitStr::new(&markup, tag.span());
                let children = body.as_deref().map(|b| {
                    let inner = self.inside(b);
                    quote! { { let #parent = #node; #inner } }
                });
                let on = handler.as_ref().map(|h| {
                    let h = self.handler(h);
                    quote! { #ui.on_click(#node, #h); }
                });
                let element = Ident::new("element", tag.span());
                let element = quote_spanned! {tag.span()=> #ui.#element(#doc, #parent, #markup) };
                quote! {{
                    let #node = #element;
                    #bound
                    #children
                    #on
                    #node
                }}
            }
        }
    }

    fn widget(
        &self,
        name: &Ident,
        args: &[Expr],
        options: &words::Options,
        body: Option<&[Named]>,
        handler: Option<&Expr>,
    ) -> TokenStream {
        let (ui, doc, parent) = (&self.ui, &self.doc, &self.parent);
        let text = |e: &Expr| quote! { ::core::convert::AsRef::<str>::as_ref(&(#e)) };
        // Every method is named with the page's span, the widget's name's: `#[track_caller]` records its line
        // as where the widget was built.
        let text_with = Ident::new("text_with", name.span());
        let sp = name.span();
        let held = body.unwrap_or_default();
        match name.to_string().as_str() {
            "split_h" | "split_v" => return self.split(name, args, held),
            "prop_node" => return self.prop_node(name, args, options, held),
            "tree_view" => return self.tree_view(name, args, held),
            "tree_item" => return self.tree_item(name, args, body),
            _ => {}
        }
        let call = match name.to_string().as_str() {
            "text" => match &args[0] {
                Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Str(_), ..
                }) => {
                    let all = quote! { #(#args),* };
                    let clones = self.clones(all.clone(), None);
                    let buf = Ident::new("__ruin_buf", Span::mixed_site());
                    quote_spanned! {sp=>
                        #ui.#text_with(#doc, #parent, {
                            #clones
                            move |#buf: &mut ::std::string::String| {
                                let _ = ::core::fmt::Write::write_fmt(#buf, ::core::format_args!(#all));
                            }
                        })
                    }
                }
                e if args.len() == 1 => {
                    let f = self.closure(e);
                    quote_spanned! {sp=> #ui.#name(#doc, #parent, #f) }
                }
                e => {
                    return syn::Error::new_spanned(e, "with more arguments, text's first is a format string")
                        .to_compile_error();
                }
            },
            "label" => {
                let t = text(&args[0]);
                quote_spanned! {sp=> #ui.#name(#doc, #parent, #t) }
            }
            "button" => {
                let t = text(&args[0]);
                let h = handler.map_or_else(|| quote! { |_| {} }, |h| self.handler(h));
                quote_spanned! {sp=> #ui.#name(#doc, #parent, #t, #h) }
            }
            "checkbox" | "field" | "textarea" | "plot" | "collapse" | "tree" | "modal" | "toggle" | "search"
            | "prop_group" | "color" | "color3" => {
                let (t, v) = (text(&args[0]), &args[1]);
                quote_spanned! {sp=> #ui.#name(#doc, #parent, #t, &(#v)) }
            }
            "radio" => {
                let (t, v, this) = (text(&args[0]), &args[1], &args[2]);
                quote_spanned! {sp=> #ui.#name(#doc, #parent, #t, &(#v), #this) }
            }
            "slider" => {
                let (t, v, range) = (text(&args[0]), &args[1], &args[2]);
                quote_spanned! {sp=> #ui.#name(#doc, #parent, #t, &(#v), #range) }
            }
            "progress" => {
                let f = self.closure(&args[0]);
                quote_spanned! {sp=> #ui.#name(#doc, #parent, #f) }
            }
            "html" => {
                let t = text(&args[0]);
                quote_spanned! {sp=> #ui.#name(#doc, #parent, #t) }
            }
            "prop" => {
                let row = options.prop(self, &args[0]);
                quote_spanned! {sp=> #ui.#name(#doc, #parent, #row) }
            }
            "prop_when" => {
                let (row, on) = (options.prop(self, &args[0]), &args[1]);
                quote_spanned! {sp=> #ui.#name(#doc, #parent, #row, &(#on)) }
            }
            "prop_or" => {
                let (row, v, default) = (options.prop(self, &args[0]), &args[1], &args[2]);
                quote_spanned! {sp=> #ui.#name(#doc, #parent, #row, &(#v), #default) }
            }
            "window" | "panel" | "menu" => {
                let t = text(&args[0]);
                quote_spanned! {sp=> #ui.#name(#doc, #parent, #t) }
            }
            "props_with" | "props_bar" | "toasts" | "captions" => {
                let value = &args[0];
                quote_spanned! {sp=> #ui.#name(#doc, #parent, &(#value)) }
            }
            "drag" | "drag_int" | "spin" | "vec2" | "vec3" | "vec4" => {
                let (t, v, spec) = (text(&args[0]), &args[1], &args[2]);
                quote_spanned! {sp=> #ui.#name(#doc, #parent, #t, &(#v), #spec) }
            }
            "combo_enum" => {
                let (t, v, options) = (text(&args[0]), &args[1], &args[2]);
                quote_spanned! {sp=> #ui.#name(#doc, #parent, #t, &(#v), #options) }
            }
            "combo_with" => {
                let (t, shown) = (text(&args[0]), self.closure(&args[1]));
                quote_spanned! {sp=> #ui.#name(#doc, #parent, #t, #shown) }
            }
            "context_menu" => {
                let on = &args[0];
                quote_spanned! {sp=> #ui.#name(#doc, #parent, #on) }
            }
            "tooltip" => {
                let (of, t) = (&args[0], text(&args[1]));
                quote_spanned! {sp=> #ui.#name(#doc, #parent, #of, #t) }
            }
            "table" => {
                let (rows, vars, cell, compare) = (&args[0], &args[1], self.given(&args[2]), self.given(&args[3]));
                quote_spanned! {sp=> #ui.#name(#doc, #parent, &(#rows), &(#vars), #cell, #compare) }
            }
            "log" => {
                let (lines, show) = (&args[0], self.given(&args[1]));
                quote_spanned! {sp=> #ui.#name(#doc, #parent, &(#lines), #show) }
            }
            "combo" | "list_box" | "list_box_multi" => {
                let (t, v, items) = (text(&args[0]), &args[1], &args[2]);
                quote_spanned! {sp=> #ui.#name(#doc, #parent, #t, &(#v), &(#items)) }
            }
            "tabs" => {
                let (labels, v) = (&args[0], &args[1]);
                quote_spanned! {sp=> #ui.#name(#doc, #parent, &(#labels), &(#v)) }
            }
            "tool" | "option" => {
                let (t, on) = (text(&args[0]), self.closure(&args[1]));
                let h = handler.map_or_else(|| quote! { |_| {} }, |h| self.handler(h));
                quote_spanned! {sp=> #ui.#name(#doc, #parent, #t, #on, #h) }
            }
            "menu_item" => {
                let (t, keys) = (text(&args[0]), text(&args[1]));
                let h = handler.map_or_else(|| quote! { |_| {} }, |h| self.handler(h));
                quote_spanned! {sp=> #ui.#name(#doc, #parent, #t, #keys, #h) }
            }
            "menu_check" => {
                let (t, keys, v) = (text(&args[0]), text(&args[1]), &args[2]);
                quote_spanned! {sp=> #ui.#name(#doc, #parent, #t, #keys, &(#v)) }
            }
            // separator, space, row, group, grid, app, pane, toolbar, tool_separator, status_bar, menu_bar, props,
            // prop_wide
            _ => quote_spanned! {sp=> #ui.#name(#doc, #parent) },
        };
        match body {
            Some(b) => {
                let inner = self.inside(b);
                let node = Ident::new("__ruin_node", Span::mixed_site());
                quote! {{
                    let #node = #call;
                    { let #parent = #node; #inner }
                    #node
                }}
            }
            None => call,
        }
    }
}

/// Finds the names in `vars` used in `tokens` as values: not after a `.` (a field or a method) or a
/// `::` (a path's).
fn scan(tokens: TokenStream, vars: &BTreeSet<String>, found: &mut BTreeMap<String, Ident>) {
    let mut after_dot = false;
    let mut colons = 0;
    for t in tokens {
        match t {
            TokenTree::Ident(i) => {
                let n = i.to_string();
                if !after_dot && colons < 2 && vars.contains(&n) {
                    found.entry(n).or_insert(i);
                }
                after_dot = false;
                colons = 0;
            }
            TokenTree::Punct(p) => {
                after_dot = p.as_char() == '.';
                colons = if p.as_char() == ':' { colons + 1 } else { 0 };
            }
            TokenTree::Group(g) => {
                scan(g.stream(), vars, found);
                after_dot = false;
                colons = 0;
            }
            TokenTree::Literal(_) => {
                after_dot = false;
                colons = 0;
            }
        }
    }
}
