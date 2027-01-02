//! Writes `include/ruin.abi.json`: everything the C API declares, and what C's types don't say of it, for a
//! generator of a wrapper in another language. docs/other-languages.md has the format.
//!
//! It reads the same items the header is made of, and the notes beside them (`notes`). What a type alone
//! says takes no note: a pointer to an opaque struct is a handle, and one with `count` or `len` right after it is
//! that long. Where neither the type nor a note says what a wrapper must know (which way a pointer goes, how many
//! it points to, who frees what's returned), that's an error naming the note to add, not a guess.

use std::collections::{BTreeSet, HashMap};

use syn::{
    BinOp, Expr, ExprLit, Fields, FnArg, GenericArgument, Item, ItemConst, ItemFn, ItemStruct, ItemType, Lit, Pat,
    PathArguments, ReturnType, Type, UnOp,
};

use crate::json::Json;
use crate::notes::{Notes, group_match};
use crate::{Module, docs, exported, integer, path_ident, plain, public, repr_c, size_assertion, tokens};

mod element;
mod layout;
#[cfg(test)]
mod tests;

/// The version of the format, which changes when a generator written for the last one would misread this.
const FORMAT: u64 = 1;

/// The notes that name parameters.
const ABOUT_PARAMS: [&str; 7] = ["out", "inout", "optional", "required", "count", "total", "host"];

type Map = Vec<(&'static str, Json)>;

/// The description of an API that's `items`, in one module.
#[cfg(test)]
pub fn of_items(items: Vec<Item>) -> Result<Json, String> {
    description(
        &[Module {
            name: "test".to_string(),
            docs: Vec::new(),
            attrs: Vec::new(),
            feature: None,
            default_feature: None,
            items,
        }],
        None,
    )
}

/// The description of what's in `modules`: those of a library built with the features `on`, where it's for one.
pub(crate) fn description(modules: &[Module], on: Option<&BTreeSet<String>>) -> Result<Json, String> {
    let known = Known::collect(modules)?;
    // Every item that says too little, so that one run tells them all.
    let mut missing = Vec::new();
    let mut features = Vec::new();
    let mut written = Vec::new();
    for m in modules {
        let mut items = Vec::new();
        for item in &m.items {
            match known.item(item) {
                Ok(i) => items.extend(i.map(Json::Map)),
                Err(e) => missing.push(format!("{}.rs: {e}", m.name)),
            }
        }
        items.extend(known.groups.iter().filter(|g| g.module == m.name).map(Group::json));
        let mut module: Map = vec![("name", m.name.as_str().into()), ("docs", text(&m.docs))];
        if let (Some(f), Some(symbol)) = (&m.feature, m.symbol()) {
            module.push(("feature", f.as_str().into()));
            let feature = Json::Map(vec![("name", f.as_str().into()), ("symbol", symbol.into())]);
            if !features.contains(&feature) {
                features.push(feature);
            }
        }
        if let Some(f) = &m.default_feature {
            module.push(("default_feature", f.as_str().into()));
        }
        module.push(("items", Json::List(items)));
        written.push(Json::Map(module));
    }
    if !missing.is_empty() {
        return Err(missing.join("\n"));
    }
    let version = known
        .consts
        .get("RUIN_ABI_VERSION")
        .map_or(Json::Null, |c| c.value.clone());
    let mut all: Map = vec![
        ("format", FORMAT.into()),
        ("abi_version", version),
        ("library", "ruin_capi".into()),
        ("features", Json::List(features)),
    ];
    if let Some(on) = on {
        let on = on.iter().map(|f| f.as_str().into()).collect();
        all.push(("built_with", Json::List(on)));
    }
    all.push(("modules", Json::List(written)));
    Ok(Json::Map(all))
}

/// A constant's type and value.
struct Const {
    /// Its Rust type's name: an integer, `f32`, or a typedef of an integer.
    ty: String,
    /// Its value where it's an integer.
    int: Option<i128>,
    value: Json,
}

/// Constants a number is one of, or flags it's made of, that C doesn't have as a type.
struct Group {
    module: String,
    flags: bool,
    name: String,
    ty: String,
    pattern: String,
    constants: Vec<String>,
}

impl Group {
    fn json(&self) -> Json {
        Json::Map(vec![
            ("kind", if self.flags { "flags" } else { "enum" }.into()),
            ("name", self.name.as_str().into()),
            ("type", self.ty.as_str().into()),
            ("in_c", false.into()),
            ("constants", names(&self.constants)),
        ])
    }
}

/// A `#[repr(C)]` struct.
struct Record {
    fields: Vec<(String, Type)>,
    /// The function that frees what's in one.
    free: Option<String>,
}

/// An opaque struct, used through a pointer.
struct Handle {
    free: Option<String>,
    scoped: bool,
}

/// What the crate declares, gathered before any of it is described.
#[derive(Default)]
struct Known {
    /// The integer type of each integer typedef.
    ints: HashMap<String, &'static str>,
    /// The constants declared with each integer typedef as their type, in order.
    typed: HashMap<String, Vec<String>>,
    callbacks: Vec<String>,
    records: HashMap<String, Record>,
    handles: HashMap<String, Handle>,
    consts: HashMap<String, Const>,
    groups: Vec<Group>,
    /// The structs whose size the sources assert.
    asserted: Vec<String>,
    /// The functions of the modules that say none of theirs is an element's own.
    elementless: BTreeSet<String>,
}

/// Where a pointer is, which says what's understood about it.
#[derive(Clone, Copy, PartialEq)]
enum Place {
    Param,
    /// The one parameter of a function that frees what it's given.
    Freed,
    CallbackParam,
    Field,
}

/// What a pointer points to.
enum Target {
    Void,
    Char,
    Handle(String),
    /// A struct or a number.
    Value,
}

impl Known {
    fn collect(modules: &[Module]) -> Result<Known, String> {
        let mut k = Known::default();
        for m in modules {
            k.gather(m).map_err(|e| format!("{}.rs: {e}", m.name))?;
        }
        for item in modules.iter().flat_map(|m| &m.items) {
            if let Item::Fn(f) = item
                && exported(&f.attrs)
                && f.sig.ident.to_string().ends_with("_free")
            {
                k.frees(f);
            }
        }
        if let Some((name, _)) = k.handles.iter().find(|(_, h)| h.free.is_some() == h.scoped) {
            return Err(format!(
                "{name} is an opaque struct: it needs a function that ends in _free and takes one alone, or the note \
                 #[cfg_attr(abi, scoped)] where it's valid only in the callback given it, and not both"
            ));
        }
        Ok(k)
    }

    fn gather(&mut self, m: &Module) -> Result<(), String> {
        let notes = Notes::read(&m.attrs, &["values", "flags", "element"])?;
        match notes.entries("element")[..] {
            [] => {}
            [("no", Some(_))] => self.elementless.extend(m.items.iter().filter_map(|i| match i {
                Item::Fn(f) => Some(f.sig.ident.to_string()),
                _ => None,
            })),
            _ => return Err("a whole module can only have element(no = \"why\")".to_string()),
        }
        for (flags, note) in [(false, "values"), (true, "flags")] {
            for (name, pattern) in notes.pairs(note) {
                self.groups.push(Group {
                    module: m.name.clone(),
                    flags,
                    name: name.to_string(),
                    ty: String::new(),
                    pattern: pattern.to_string(),
                    constants: Vec::new(),
                });
            }
        }
        // Typedefs first: a constant's type may be declared after it.
        for item in &m.items {
            match item {
                Item::Type(t) if public(&t.vis) => {
                    let name = t.ident.to_string();
                    if let Some(int) = integer(&t.ty) {
                        self.ints.insert(name, int);
                    } else if callback(&t.ty).is_some() {
                        self.callbacks.push(name);
                    } else {
                        return Err(format!("can't describe type {name} = {}", tokens(&*t.ty)));
                    }
                }
                Item::Struct(s) if public(&s.vis) => self.structure(s)?,
                _ => {}
            }
        }
        for item in &m.items {
            if let Item::Const(c) = item
                && c.ident != "_"
                && public(&c.vis)
            {
                self.constant_of(c, &m.name)?;
            } else if let Item::Const(c) = item
                && let Some(a) = size_assertion(&c.expr)
            {
                self.asserted.push(a.ty);
            }
        }
        match self
            .groups
            .iter()
            .find(|g| g.module == m.name && g.constants.is_empty())
        {
            Some(g) => Err(format!("no constant is in its group {}", g.name)),
            None => Ok(()),
        }
    }

    /// Notes constant `c` of `module`, in the enum or group it's in.
    fn constant_of(&mut self, c: &ItemConst, module: &str) -> Result<(), String> {
        let name = c.ident.to_string();
        let constant = self.constant(c).map_err(|e| format!("{name}: {e}"))?;
        if self.ints.contains_key(&constant.ty) {
            self.typed.entry(constant.ty.clone()).or_default().push(name.clone());
        } else if let Some((_, g)) = self
            .groups
            .iter_mut()
            .filter(|g| g.module == module)
            .filter_map(|g| Some((group_match(&g.pattern, &name)?, g)))
            .max_by_key(|(matched, _)| *matched)
        {
            if !g.ty.is_empty() && g.ty != constant.ty {
                return Err(format!(
                    "{name} is a {}, but its group {} is of {}",
                    constant.ty, g.name, g.ty
                ));
            }
            g.ty.clone_from(&constant.ty);
            g.constants.push(name.clone());
        }
        self.consts.insert(name, constant);
        Ok(())
    }

    fn structure(&mut self, s: &ItemStruct) -> Result<(), String> {
        let name = s.ident.to_string();
        if !repr_c(&s.attrs) {
            let notes = Notes::read(&s.attrs, &["scoped", "thread"]).map_err(|e| format!("{name}: {e}"))?;
            let scoped = notes.has("scoped", "");
            self.handles.insert(name, Handle { free: None, scoped });
            return Ok(());
        }
        let Fields::Named(fields) = &s.fields else {
            return Err(format!("{name} is repr(C) without named fields"));
        };
        let fields = fields
            .named
            .iter()
            .map(|f| {
                let name = f.ident.as_ref().map(ToString::to_string).unwrap_or_default();
                (name, f.ty.clone())
            })
            .collect();
        self.records.insert(name, Record { fields, free: None });
        Ok(())
    }

    /// Notes `f`, whose name ends in `_free`, as what frees the struct it takes alone.
    fn frees(&mut self, f: &ItemFn) {
        let (Some(FnArg::Typed(arg)), 1) = (f.sig.inputs.first(), f.sig.inputs.len()) else {
            return;
        };
        let Type::Ptr(p) = &*arg.ty else { return };
        let (ty, free) = (last_ident(&p.elem), Some(f.sig.ident.to_string()));
        if let Some(h) = self.handles.get_mut(&ty) {
            h.free = free;
        } else if let Some(r) = self.records.get_mut(&ty) {
            r.free = free;
        }
    }

    /// A constant's type and value, worked out from literals and the constants before it.
    fn constant(&self, c: &ItemConst) -> Result<Const, String> {
        let ty = path_ident(&c.ty).ok_or_else(|| format!("a constant of type {}", tokens(&*c.ty)))?;
        if ty == "f32" {
            let Expr::Lit(ExprLit { lit: Lit::Float(f), .. }) = &*c.expr else {
                return Err("a float constant that isn't a literal".to_string());
            };
            let value = Json::Number(f.base10_digits().to_string());
            return Ok(Const { ty, int: None, value });
        }
        let int = self
            .int_of(&ty)
            .ok_or_else(|| format!("a constant of type {ty} isn't an integer"))?;
        let v = self.eval(&c.expr)?;
        let (min, max) = range(int);
        if v < min || v > max {
            return Err(format!("{v} doesn't fit in {int}"));
        }
        // JSON's numbers are doubles to many readers, and `usize::MAX` is another number on a 32-bit target.
        let value = if v <= 1 << 53 {
            Json::Number(v.to_string())
        } else if v == max {
            "max".into()
        } else {
            return Err(format!("{v} isn't exact as a JSON number"));
        };
        Ok(Const {
            ty,
            int: Some(v),
            value,
        })
    }

    /// The integer a type name is, through a typedef.
    fn int_of(&self, ty: &str) -> Option<&'static str> {
        INTS.into_iter()
            .find(|i| *i == ty)
            .or_else(|| self.ints.get(ty).copied())
    }

    /// An integer constant's value.
    fn eval(&self, e: &Expr) -> Result<i128, String> {
        Ok(match e {
            Expr::Lit(ExprLit { lit: Lit::Int(n), .. }) => n.base10_parse::<i128>().map_err(|e| e.to_string())?,
            Expr::Paren(p) => self.eval(&p.expr)?,
            Expr::Unary(u) if matches!(u.op, UnOp::Neg(_)) => -self.eval(&u.expr)?,
            Expr::Binary(b) => {
                let (l, r) = (self.eval(&b.left)?, self.eval(&b.right)?);
                match b.op {
                    BinOp::Shl(_) if (0..64).contains(&r) => l << r,
                    BinOp::Shr(_) if (0..64).contains(&r) => l >> r,
                    BinOp::BitOr(_) => l | r,
                    BinOp::BitAnd(_) => l & r,
                    BinOp::Add(_) => l + r,
                    BinOp::Sub(_) => l - r,
                    BinOp::Mul(_) => l * r,
                    _ => return Err(format!("can't evaluate {}", tokens(e))),
                }
            }
            Expr::Path(p) => {
                let path: Vec<String> = p.path.segments.iter().map(|s| s.ident.to_string()).collect();
                match path.iter().map(String::as_str).collect::<Vec<_>>()[..] {
                    [int, "MAX"] if INTS.contains(&int) => range(int).1,
                    [name] => match self.consts.get(name).and_then(|c| c.int) {
                        Some(v) => v,
                        None => return Err(format!("{name} isn't an integer constant before it")),
                    },
                    _ => return Err(format!("can't evaluate {}", tokens(e))),
                }
            }
            _ => return Err(format!("can't evaluate {}", tokens(e))),
        })
    }

    fn item(&self, item: &Item) -> Result<Option<Map>, String> {
        Ok(Some(match item {
            Item::Const(c) if c.ident == "_" => {
                self.check_size(&c.expr)?;
                return Ok(None);
            }
            Item::Const(c) if public(&c.vis) => {
                let name = c.ident.to_string();
                let Some(constant) = self.consts.get(&name) else {
                    return Ok(None);
                };
                vec![
                    ("kind", "constant".into()),
                    ("name", name.into()),
                    ("type", constant.ty.as_str().into()),
                    ("value", constant.value.clone()),
                    ("docs", text(&docs(&c.attrs))),
                ]
            }
            Item::Type(t) if public(&t.vis) => self.alias(t).map_err(|e| format!("{}: {e}", t.ident))?,
            Item::Struct(s) if public(&s.vis) => self.record(s).map_err(|e| format!("{}: {e}", s.ident))?,
            Item::Fn(f) if exported(&f.attrs) => self.function(f).map_err(|e| format!("{}: {e}", f.sig.ident))?,
            _ => return Ok(None),
        }))
    }

    /// Fails where the sources assert another size of a struct than this works out.
    fn check_size(&self, e: &Expr) -> Result<(), String> {
        if let Some(a) = size_assertion(e)
            && self.records.contains_key(&a.ty)
        {
            let (size, _) = self.record_layout(&a.ty, 8)?;
            if size.to_string() != a.n {
                return Err(format!("{} is worked out as {size} bytes, not {}", a.ty, a.n));
            }
        }
        Ok(())
    }

    /// A typedef: an enum, another integer's name, or a callback.
    fn alias(&self, t: &ItemType) -> Result<Map, String> {
        let name = t.ident.to_string();
        let docs = text(&docs(&t.attrs));
        let Some(int) = integer(&t.ty) else {
            return self.callback(t);
        };
        Notes::read(&t.attrs, &[])?;
        let constants = self.typed.get(&name).map(Vec::as_slice).unwrap_or_default();
        let kind = if constants.len() > 1 { "enum" } else { "alias" };
        let mut map: Map = vec![
            ("kind", kind.into()),
            ("name", name.into()),
            ("type", int.into()),
            ("docs", docs),
        ];
        if constants.len() > 1 {
            map.push(("in_c", true.into()));
        }
        if !constants.is_empty() {
            map.push(("constants", names(constants)));
        }
        Ok(map)
    }

    fn callback(&self, t: &ItemType) -> Result<Map, String> {
        let Some(f) = callback(&t.ty) else {
            return Err("isn't a callback".to_string());
        };
        let abi = f.abi.as_ref().and_then(|a| a.name.as_ref()).map(syn::LitStr::value);
        if abi.as_deref() != Some("C") || f.variadic.is_some() || f.lifetimes.is_some() {
            return Err("must be a non-variadic extern C callback".to_string());
        }
        let known = [&ABOUT_PARAMS[..], &["values", "called"]].concat();
        let notes = Notes::read(&t.attrs, &known)?;
        let (from, called) = match notes.first("called") {
            Some("during") => ("host", "during"),
            Some("later") => ("host", "later"),
            Some("once") => ("host", "once"),
            Some("by_host") => ("ruin", "during"),
            _ => {
                return Err(
                    "needs a note saying when it's called: #[cfg_attr(abi, called(during))], later, once or by_host"
                        .to_string(),
                );
            }
        };
        let mut params = Vec::new();
        for arg in &f.inputs {
            let Some((name, _)) = &arg.name else {
                return Err("has a parameter without a name".to_string());
            };
            params.push((name.to_string(), arg.ty.clone()));
        }
        let threads = if notes.has("called", "any_thread") {
            "any"
        } else {
            "caller"
        };
        let mut map: Map = vec![
            ("kind", "callback".into()),
            ("name", t.ident.to_string().into()),
            ("docs", text(&docs(&t.attrs))),
            // Whose function it is: the host's, for Ruin to call, or the other way round.
            ("from", from.into()),
            ("called", called.into()),
            ("threads", threads.into()),
            ("params", self.params(&params, &notes, Place::CallbackParam)?),
        ];
        if let ReturnType::Type(_, ty) = &f.output {
            let mut returns: Map = vec![("type", self.ty(ty)?)];
            if path_ident(ty).as_deref() == Some("RuinStatus") {
                returns.push(("is", "status".into()));
            }
            map.push(("returns", Json::Map(returns)));
        }
        Ok(map)
    }

    fn record(&self, s: &ItemStruct) -> Result<Map, String> {
        let name = s.ident.to_string();
        let mut map: Map = vec![
            ("kind", "handle".into()),
            ("name", name.as_str().into()),
            ("docs", text(&docs(&s.attrs))),
        ];
        if let Some(h) = self.handles.get(&name) {
            let notes = Notes::read(&s.attrs, &["scoped", "thread"])?;
            match &h.free {
                Some(free) => map.push(("free", free.as_str().into())),
                None => map.push(("scoped", true.into())),
            }
            let threads = match notes.first("thread") {
                None if h.scoped => "owner",
                None => "one_at_a_time",
                Some(t @ ("any" | "owner")) => t,
                Some(t) => return Err(format!("{t} isn't a way it can be used by threads: any or owner")),
            };
            map.push(("threads", threads.into()));
            return Ok(map);
        }
        let (Some(r), Fields::Named(fields)) = (self.records.get(&name), &s.fields) else {
            return Err("isn't a struct with named fields".to_string());
        };
        map[0].1 = "struct".into();
        if let Some(free) = &r.free {
            map.push(("free", free.as_str().into()));
        }
        let (wide, narrow) = (self.record_layout(&name, 8)?, self.record_layout(&name, 4)?);
        map.push(("size", by_width(wide.0, narrow.0)));
        map.push(("align", by_width(wide.1, narrow.1)));
        if self.asserted.contains(&name) {
            map.push(("size_asserted", true.into()));
        }
        let (offsets, narrow) = (self.offsets(r, 8)?, self.offsets(r, 4)?);
        let mut described = Vec::new();
        for (i, f) in fields.named.iter().enumerate() {
            let field = &r.fields[i].0;
            if !public(&f.vis) {
                return Err(format!("{field} isn't pub: C sees every field"));
            }
            let about = |e| format!("{field}: {e}");
            let notes = Notes::read(&f.attrs, &["optional", "inout", "values"]).map_err(about)?;
            let mut m = self.pointer(&r.fields, i, &notes, Place::Field).map_err(about)?;
            m.push(("offset", by_width(offsets[i], narrow[i])));
            let docs = docs(&f.attrs);
            if !docs.is_empty() {
                m.push(("docs", text(&docs)));
            }
            described.push(Json::Map(m));
        }
        map.push(("fields", Json::List(described)));
        Ok(map)
    }

    fn function(&self, f: &ItemFn) -> Result<Map, String> {
        let abi = f.sig.abi.as_ref().and_then(|a| a.name.as_ref()).map(syn::LitStr::value);
        if !public(&f.vis) || abi.as_deref() != Some("C") {
            return Err("is no_mangle but not pub extern \"C\"".to_string());
        }
        let known = [
            &ABOUT_PARAMS[..],
            &["values", "returns", "fails", "free_before", "element"],
        ]
        .concat();
        let notes = Notes::read(&f.attrs, &known)?;
        let mut params = Vec::new();
        for arg in &f.sig.inputs {
            let FnArg::Typed(arg) = arg else {
                return Err("takes self".to_string());
            };
            let Pat::Ident(p) = &*arg.pat else {
                return Err("has a parameter that isn't a plain name".to_string());
            };
            params.push((p.ident.to_string(), (*arg.ty).clone()));
        }
        let name = f.sig.ident.to_string();
        let mut frees = self
            .handles
            .values()
            .map(|h| &h.free)
            .chain(self.records.values().map(|r| &r.free));
        let place = if frees.any(|free| free.as_ref() == Some(&name)) {
            Place::Freed
        } else {
            Place::Param
        };
        let element = element::member(&name, &params, &notes, self.elementless.contains(&name))?;
        let mut map: Map = vec![
            ("kind", "function".into()),
            ("name", name.into()),
            ("docs", text(&docs(&f.attrs))),
            ("params", self.params(&params, &notes, place)?),
        ];
        if let ReturnType::Type(_, ty) = &f.sig.output {
            let returns = self
                .returns(ty, &params, &notes)
                .map_err(|e| format!("its result {e}"))?;
            map.push(("returns", Json::Map(returns)));
        }
        if let Some(element) = element {
            map.push(("element", element));
        }
        Ok(map)
    }

    fn params(&self, params: &[(String, Type)], notes: &Notes, place: Place) -> Result<Json, String> {
        let names: Vec<&str> = params.iter().map(|(n, _)| n.as_str()).collect();
        notes.check(&ABOUT_PARAMS, &names)?;
        notes.check(&["values"], &[&names[..], &["returns"]].concat())?;
        let described: Result<Vec<Json>, String> = (0..params.len())
            .map(|i| {
                self.pointer(params, i, notes, place)
                    .map(Json::Map)
                    .map_err(|e| format!("{}: {e}", params[i].0))
            })
            .collect();
        Ok(Json::List(described?))
    }

    /// Item `i` of a function's parameters or a struct's fields: its name, its type and, for a pointer or a number
    /// that goes with one, what a wrapper needs to know of it.
    fn pointer(&self, items: &[(String, Type)], i: usize, notes: &Notes, place: Place) -> Result<Map, String> {
        let (name, ty) = &items[i];
        // A field's notes are its own, so they needn't name it.
        let key = if place == Place::Field { "" } else { name.as_str() };
        let mut map: Map = vec![("name", name.as_str().into()), ("type", self.ty(ty)?)];
        if let Some(group) = self.group(notes, key)? {
            map.push(("values", group.into()));
        }
        let optional = notes.has("optional", key);
        let null = |otherwise: &'static str| Json::from(if optional { "none" } else { otherwise });
        let is = last_ident(ty);
        if is == "RuinStr" {
            map.push(("is", "string".into()));
            map.push(("null", null("empty")));
        } else if is == "RuinNode" && optional && !matches!(ty, Type::Ptr(_)) {
            map.push(("null", "none".into()));
        } else if self.callbacks.contains(&is) {
            map.push(("is", "callback".into()));
            map.push(("null", null("refused")));
        } else if is == "usize" {
            let of: Vec<String> = (0..items.len())
                .filter(|&p| self.counted(items, p, notes).as_deref() == Some(name))
                .map(|p| items[p].0.clone())
                .collect();
            if !of.is_empty() {
                map.push(("is", "count".into()));
                map.push(("of", names(&of)));
            }
        }
        let Type::Ptr(p) = ty else { return Ok(map) };
        match self.target(&p.elem)? {
            Target::Void if name == "data" || name.ends_with("_data") => {
                map.push(("is", "data".into()));
                map.push(("null", "none".into()));
            }
            Target::Void if notes.has("host", key) => {
                map.push(("is", "host".into()));
                map.push(("null", null("refused")));
            }
            Target::Void => {
                return Err(format!(
                    "a void pointer is a callback's `data`, or needs the note #[cfg_attr(abi, host({name}))]"
                ));
            }
            Target::Handle(_) => {
                map.push(("is", "handle".into()));
                map.push(match place {
                    Place::CallbackParam => ("null", "never".into()),
                    Place::Freed => ("null", "ignored".into()),
                    _ => ("null", null("refused")),
                });
            }
            Target::Char => match self.counted(items, i, notes) {
                Some(count) => {
                    map.push(("is", "string".into()));
                    map.push(("count", count.into()));
                    map.push(("null", null("empty")));
                }
                None if p.const_token.is_some() => {
                    map.push(("is", "c_string".into()));
                    map.push(("null", null("refused")));
                }
                None => return Err("a char pointer that isn't const".to_string()),
            },
            Target::Value => self.values(items, i, notes, place, &mut map)?,
        }
        Ok(map)
    }

    /// Describes a pointer to a number or a struct, or to several.
    fn values(
        &self,
        items: &[(String, Type)],
        i: usize,
        notes: &Notes,
        place: Place,
        map: &mut Map,
    ) -> Result<(), String> {
        let (name, ty) = &items[i];
        let Type::Ptr(p) = ty else { return Ok(()) };
        let key = if place == Place::Field { "" } else { name.as_str() };
        let count = self.counted(items, i, notes);
        let array = count.is_some();
        map.push(("is", if array { "array" } else { "value" }.into()));
        if let Some(count) = count {
            map.push(("count", count.into()));
        }
        if let Some(total) = notes.value("total", key) {
            map.push(("total", total.into()));
        }
        let optional = notes.has("optional", key);
        let record = self.records.get(&last_ident(&p.elem));
        let named_out = name == "out" || name.starts_with("out_");
        let direction = if place == Place::Freed || notes.has("inout", key) {
            "inout"
        } else if p.const_token.is_some() || place == Place::Field {
            "in"
        } else if named_out || notes.has("out", key) || counts_result(items, name) {
            "out"
        } else {
            return Err(format!(
                "a pointer that isn't const needs the note #[cfg_attr(abi, out({name}))] or inout({name})"
            ));
        };
        if place != Place::Field || direction == "inout" {
            map.push(("direction", direction.into()));
        }
        let null = match direction {
            _ if place == Place::Freed => "ignored",
            _ if optional => "none",
            _ if place == Place::CallbackParam && !array => "never",
            "out" if !notes.has("required", key) => "skipped",
            _ if array => "empty",
            _ => "refused",
        };
        map.push(("null", null.into()));
        if direction == "out"
            && place == Place::Param
            && let Some(r) = record
        {
            if let Some(free) = &r.free {
                map.push(("free", free.as_str().into()));
            } else if self.has_pointers(&last_ident(&p.elem)) {
                let Some(handle) = self.first_handle(items) else {
                    return Err("what it writes has pointers, and no handle says how long they last".to_string());
                };
                map.push(("valid", valid("next_call", handle)));
            }
        }
        Ok(())
    }

    /// How many pointer `i` points to: its note's, or the `count` or `len` right after it.
    fn counted(&self, items: &[(String, Type)], i: usize, notes: &Notes) -> Option<String> {
        let (name, ty) = &items[i];
        if !matches!(ty, Type::Ptr(p) if matches!(self.target(&p.elem), Ok(Target::Char | Target::Value))) {
            return None;
        }
        if let Some(count) = notes.value("count", name) {
            return Some(count.to_string());
        }
        let (next, ty) = items.get(i + 1)?;
        let counts = ["count", "len"].contains(&next.as_str()) || next.ends_with("_count") || next.ends_with("_len");
        (counts && path_ident(ty).as_deref() == Some("usize")).then(|| next.clone())
    }

    fn returns(&self, ty: &Type, params: &[(String, Type)], notes: &Notes) -> Result<Map, String> {
        let mut map: Map = vec![("type", self.ty(ty)?)];
        if let Some(group) = self.group(notes, "returns")? {
            map.push(("values", group.into()));
        }
        let name = last_ident(ty);
        if name == "RuinStatus" && notes.first("fails") != Some("never") {
            map.push(("is", "status".into()));
            return Ok(map);
        }
        let handle = self.first_handle(params);
        let mut failure = match name.as_str() {
            "bool" => false.into(),
            "f32" | "f64" => Json::Number("0.0".to_string()),
            _ if self.int_of(&name).is_some() => 0.into(),
            _ => Json::from("zero"),
        };
        if name == "RuinStr" {
            let null = if notes.has("returns", "optional") {
                "none"
            } else {
                "empty"
            };
            map.push(("is", "string".into()));
            map.push(("null", null.into()));
            map.push(("valid", string_lasts(handle, notes)?));
        } else if self.has_pointers(&name) {
            return Err("has pointers in it, which there's no way to describe yet".to_string());
        }
        if let Type::Ptr(p) = ty {
            failure = Json::Null;
            match self.target(&p.elem)? {
                Target::Handle(h) => self.returned_handle(&h, handle, notes, &mut map)?,
                Target::Value if params.iter().any(|(n, _)| counts_result(params, n)) => {
                    let handle = handle.ok_or("is an array no handle holds")?;
                    map.push(("is", "array".into()));
                    map.push(("count", "count".into()));
                    map.push(("valid", valid("next_call", handle)));
                }
                _ => {
                    return Err(
                        "is a pointer that's neither a handle nor an array with a `count` to write".to_string(),
                    );
                }
            }
        }
        match notes.first("fails") {
            Some("never") => return Ok(map),
            Some(value) => failure = self.failure(value)?,
            None => {}
        }
        map.push(("failure", failure));
        Ok(map)
    }

    /// What a `fails` note says a function returns on a failure.
    fn failure(&self, value: &str) -> Result<Json, String> {
        let value = value.replace("- ", "-");
        if value == "NAN" {
            return Ok("nan".into());
        }
        if let Some(c) = self.consts.get(&value) {
            return Ok(c.value.clone());
        }
        if let Some(words) = value.strip_prefix('"') {
            return Ok(words.trim_end_matches('"').into());
        }
        if value.parse::<f64>().is_ok() {
            return Ok(Json::Number(value));
        }
        Err(format!(
            "can't be {value} on a failure: name a constant or a number, or \"say so\""
        ))
    }

    fn returned_handle(&self, name: &str, of: Option<&str>, notes: &Notes, map: &mut Map) -> Result<(), String> {
        map.push(("is", "handle".into()));
        let free = self.handles.get(name).and_then(|h| h.free.as_deref());
        match (
            notes.has("returns", "owned"),
            notes.has("returns", "borrowed"),
            free,
            of,
        ) {
            (true, false, Some(free), _) => {
                map.push(("free", free.into()));
                if let Some(before) = notes.first("free_before") {
                    map.push(("free_before", before.into()));
                }
            }
            (false, true, _, Some(of)) => map.push(("valid", valid("freed", of))),
            _ => {
                return Err(format!(
                    "is a {name}: it needs the note #[cfg_attr(abi, returns(owned))] where the caller frees it, or \
                     returns(borrowed) where it's the first parameter's"
                ));
            }
        }
        Ok(())
    }

    /// The group or enum `notes` give `name`, checked to be one there is.
    fn group<'a>(&self, notes: &'a Notes, name: &str) -> Result<Option<&'a str>, String> {
        let group = if name.is_empty() {
            notes.first("values")
        } else {
            notes.value("values", name)
        };
        match group {
            Some(g) if !self.groups.iter().any(|k| k.name == g) => Err(format!("no module has a group {g}")),
            group => Ok(group),
        }
    }

    /// The first parameter that's a handle: what a call's results belong to.
    fn first_handle<'a>(&self, params: &'a [(String, Type)]) -> Option<&'a str> {
        let is_handle = |ty: &Type| matches!(ty, Type::Ptr(p) if matches!(self.target(&p.elem), Ok(Target::Handle(_))));
        params
            .iter()
            .find(|(_, ty)| is_handle(ty))
            .map(|(name, _)| name.as_str())
    }

    /// Whether struct `name` has a pointer in it, or in a struct in it.
    fn has_pointers(&self, name: &str) -> bool {
        self.records.get(name).is_some_and(|r| {
            r.fields
                .iter()
                .any(|(_, ty)| matches!(ty, Type::Ptr(_)) || self.has_pointers(&last_ident(ty)))
        })
    }

    fn target(&self, ty: &Type) -> Result<Target, String> {
        let name = last_ident(ty);
        Ok(match name.as_str() {
            "c_void" => Target::Void,
            "c_char" => Target::Char,
            _ if self.handles.contains_key(&name) => Target::Handle(name),
            _ => {
                self.ty(ty)?;
                Target::Value
            }
        })
    }

    /// A type, as the description writes it: a name, `{"pointer": T}` or `{"array": T, "length": n}`.
    fn ty(&self, ty: &Type) -> Result<Json, String> {
        match ty {
            Type::Path(_) => {
                let name = last_ident(ty);
                Ok(match name.as_str() {
                    "c_char" => "char".into(),
                    "c_void" => "void".into(),
                    "bool" | "f32" | "f64" => name.into(),
                    _ if self.int_of(&name).is_some()
                        || self.callbacks.contains(&name)
                        || self.records.contains_key(&name)
                        || self.handles.contains_key(&name) =>
                    {
                        name.into()
                    }
                    _ => return Err(format!("{name} isn't a type the description has")),
                })
            }
            Type::Ptr(p) if matches!(*p.elem, Type::Array(_)) => Err("a pointer to an array".to_string()),
            Type::Ptr(p) => {
                let mut map: Map = vec![("pointer", self.ty(&p.elem)?)];
                if p.const_token.is_some() {
                    map.push(("const", true.into()));
                }
                Ok(Json::Map(map))
            }
            Type::Array(a) => {
                let length = self.length(&a.len)?;
                Ok(Json::Map(vec![("array", self.ty(&a.elem)?), ("length", length.into())]))
            }
            Type::Paren(p) => self.ty(&p.elem),
            other => Err(format!("can't describe {}", tokens(other))),
        }
    }

    fn length(&self, e: &Expr) -> Result<u64, String> {
        u64::try_from(self.eval(e)?).map_err(|e| e.to_string())
    }
}

const INTS: [&str; 10] = ["u8", "u16", "u32", "u64", "usize", "i8", "i16", "i32", "i64", "isize"];

/// The last name of a type's path, whatever is before it; empty for one that isn't a path.
fn last_ident(ty: &Type) -> String {
    match ty {
        Type::Path(p) => p.path.segments.last().map(|s| s.ident.to_string()),
        _ => None,
    }
    .unwrap_or_default()
}

/// Whether `name` is where a function that returns an array puts how long it is.
fn counts_result(items: &[(String, Type)], name: &str) -> bool {
    name == "count"
        && items
            .iter()
            .any(|(n, ty)| n == name && matches!(ty, Type::Ptr(p) if path_ident(&p.elem).as_deref() == Some("usize")))
}

/// How long a string a function returns lasts.
fn string_lasts(handle: Option<&str>, notes: &Notes) -> Result<Json, String> {
    for (note, until) in [("forever", "unloaded"), ("until_next_failure", "next_failure")] {
        if notes.has("returns", note) {
            return Ok(Json::Map(vec![("until", until.into())]));
        }
    }
    let handle = handle.ok_or(
        "is a string no handle holds: it needs the note #[cfg_attr(abi, returns(forever))] or \
         returns(until_next_failure)",
    )?;
    Ok(valid("next_call", handle))
}

/// A size or an offset on 64-bit and 32-bit targets.
fn by_width(wide: u64, narrow: u64) -> Json {
    Json::Map(vec![("64", wide.into()), ("32", narrow.into())])
}

/// How long something returned lasts: `until` what happens to the handle parameter `on` names.
fn valid(until: &str, on: &str) -> Json {
    Json::Map(vec![("until", until.into()), ("on", on.into())])
}

fn names(names: &[String]) -> Json {
    Json::List(names.iter().map(|n| n.as_str().into()).collect())
}

/// Doc lines as Markdown: rustdoc's own links become their text, and headings and code stay.
fn text(lines: &[String]) -> Json {
    let mut code = false;
    let lines: Vec<String> = lines
        .iter()
        .map(|line| {
            let trimmed = line.trim_start();
            if trimmed.starts_with("```") {
                code = !code;
            } else if !code && !trimmed.starts_with("# ") {
                return plain(line);
            }
            line.clone()
        })
        .collect();
    lines.join("\n").into()
}

/// The function type a callback typedef names: `Option<unsafe extern "C" fn(...)>`.
fn callback(ty: &Type) -> Option<&syn::TypeBareFn> {
    let Type::Path(path) = ty else { return None };
    let segment = path.path.segments.last().filter(|s| s.ident == "Option")?;
    let PathArguments::AngleBracketed(args) = &segment.arguments else {
        return None;
    };
    match args.args.first() {
        Some(GenericArgument::Type(Type::BareFn(f))) if args.args.len() == 1 => Some(f),
        _ => None,
    }
}

/// The values an integer type holds; `usize` and `isize` as 64-bit.
fn range(int: &str) -> (i128, i128) {
    match int {
        "u8" => (0, u8::MAX.into()),
        "u16" => (0, u16::MAX.into()),
        "u32" => (0, u32::MAX.into()),
        "u64" | "usize" => (0, u64::MAX.into()),
        "i8" => (i8::MIN.into(), i8::MAX.into()),
        "i16" => (i16::MIN.into(), i16::MAX.into()),
        "i32" => (i32::MIN.into(), i32::MAX.into()),
        _ => (i64::MIN.into(), i64::MAX.into()),
    }
}
