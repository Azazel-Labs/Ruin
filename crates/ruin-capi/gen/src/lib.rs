//! Writes ruin-capi's C header from its Rust sources, so the two can't drift: `include/ruin.h` is what
//! `header` makes of `src/lib.rs` and the modules it declares, in order.
//!
//! What it takes from each file, in source order:
//!
//! - its `//!` docs, as a comment heading its section;
//! - `pub const NAME: T = expr;` as `#define NAME expr`, for integer constants made of literals, shifts, bitwise
//!   or, `T::MAX` and earlier constants;
//! - `pub type X = T;` as a typedef;
//! - a `#[repr(C)] pub struct` as a C struct with the same fields, and any other `pub struct` as an opaque one;
//! - `const _: () = assert!(size_of::<T>() == N);` as a static assertion in C and C++, for 64-bit targets alone when
//!   it's `assert!(cfg!(not(target_pointer_width = "64")) || size_of::<T>() == N)`, as for a struct with pointers;
//! - every `#[unsafe(no_mangle)] pub extern "C" fn` as a prototype;
//! - the `///` docs of each, as comments, with rustdoc's links turned into plain code spans.
//!
//! A module declared under `#[cfg(feature = "name")]` is declared only when `RUIN_FEATURE_NAME` is defined, as
//! its functions are only in a library built with that feature. One whose feature is on by default is declared as any
//! other is: [`app`] writes a header with only what a library with some other features has.
//!
//! Anything else (private items, impls, statics, other assertions) is Rust's alone. A type it doesn't know how to
//! write in C is an error, not a guess.
//!
//! [`abi`] reads the same items into a description of the API for generators, `include/ruin.abi.json`, and `csharp`
//! and `lua` write their bindings from that: `bindings/csharp/Ruin.g.cs` and `Element.g.cs`, and `bindings/lua/ruin_native.lua`.

pub mod abi;
pub mod app;
mod cpp;
mod csharp;
mod element;
pub mod features;
mod json;
mod lua;
mod notes;
pub mod shaders;
mod swift;
mod toml;

use std::collections::{BTreeSet, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::{
    Attribute, BinOp, Expr, ExprLit, Fields, FnArg, GenericArgument, Item, Lit, Meta, Pat, PathArguments, ReturnType,
    Type, Visibility,
};

/// The paint shader's math, as HLSL.
const PAINT: &str = "Ruin's paint shader, its math: written by ruin-capi-gen from crates/ruin/src/render/paint.wgsl
with naga. Don't edit it: change the WGSL and run `cargo run -p ruin-capi-gen`.

It's the math the wgpu renderer runs, so the two can't drift. It compiles as HLSL 2018 and 2021 (dxc) and as
Slang. It reads records only through the ruin_* functions it declares, which the bindings define:
ruin_paint_bindings.hlsl binds them as the wgpu renderer does, and an engine that binds its own way writes its
own. Enter it through ruin_vertex and ruin_fragment. ruin.h's \"The paint pipeline\" says what the records hold.";

/// What the paint shader's math has more to draw a page as a panel in a 3D scene, as HLSL.
const WORLD: &str = "A page as a panel in a 3D scene, drawn straight into the scene's frame: written by ruin-capi-gen from
crates/ruin/src/render/world.wgsl with naga. Don't edit it: change the WGSL and run `cargo run -p ruin-capi-gen`.

It's an add-on: compile it after ruin_paint.hlsl, with RUIN_LINEAR_BLEND defined as 1 before that, as a scene is in linear
light. It defines ruin_xform and ruin_clip itself, through the panel's place in the view, so the bindings define
ruin_xform_record and ruin_clip_record in their place, and ruin_world and ruin_world_depths. Enter it through
ruin_world_vertex and ruin_world_fragment, or a smaller one for each kind of run. docs/world.md says how.";

/// The effect shader's math, as HLSL.
const FX: &str = "Ruin's effect shader, its math: written by ruin-capi-gen from crates/ruin-layout/src/fx/fx.wgsl with
naga. Don't edit it: change the WGSL and run `cargo run -p ruin-capi-gen`.

It's the math the wgpu renderer runs, so the two can't drift. It compiles as HLSL 2018 and 2021 (dxc) and as
Slang. It reads its uniform through ruin_fx_globals, which the binding defines (ruin_fx_bindings.hlsl binds it
as the wgpu renderer does). Enter it through ruin_fx_vertex and ruin_fx_fragment.";

/// 3D views' shader, as HLSL.
const VIEW3D: &str =
    "Ruin's shader for 3D views, whole: written by ruin-capi-gen from crates/ruin/src/render/view3d.wgsl with
naga. Don't edit it: change the WGSL and run `cargo run -p ruin-capi-gen`.

ruin.h's \"3D views on the backend's GPU\" says how each pipeline draws with it. Its uniforms are at register b0, and
its vertices' attributes have the semantics LOC0 to LOC9. Positions have +y up, as Direct3D, Metal and wgpu want. Its one
texture, that fs_hidden reads, is at register t0. With RUIN_OWN_UNIFORMS defined the uniforms are a variable, `cam`, that
every entry point of yours sets before it calls one here, and the texture, `far_sides`, has no register of its own.";

/// What ruin-capi-gen writes for the crate at `crate_dir` (crates/ruin-capi): each file's path and contents,
/// the header first.
pub fn outputs(crate_dir: &Path) -> Result<Vec<(PathBuf, String)>, String> {
    let read = |p: &str| {
        let path = crate_dir.join("..").join(p);
        std::fs::read_to_string(&path)
            .map(|s| s.replace("\r\n", "\n"))
            .map_err(|e| format!("can't read {}: {e}", path.display()))
    };
    let modules = whole(
        modules(&crate_dir.join("src"))?,
        &features::Features::of(crate_dir)?.default()?,
    );
    let header = header(&modules, None)?;
    let blend = read("ruin/src/render/blend_srgb.wgsl")?;
    let core = read("ruin/src/render/paint.wgsl")? + &read("ruin/src/render/paths.wgsl")?;
    let picture = read("ruin/src/render/picture_one.wgsl")?;
    let paint = shaders::core_hlsl(
        &core,
        &(read("ruin/src/render/paint_wgpu.wgsl")? + &picture + &blend),
        PAINT,
        "RUIN_PAINT_HLSL",
    )?;
    if !paint.contains(" = ruin_light(") {
        return Err(
            "the paint shader's HLSL reads no color past white: does naga write unpack4x8unorm another way?".into(),
        );
    }
    let world = shaders::add_on_hlsl(
        &paint,
        &(core + &read("ruin/src/render/world.wgsl")?),
        &(read("ruin/src/render/world_wgpu.wgsl")? + &picture + &read("ruin/src/render/blend_linear.wgsl")?),
        WORLD,
        "RUIN_WORLD_HLSL",
    )?;
    let fx = shaders::core_hlsl(
        &read("ruin-layout/src/fx/fx.wgsl")?,
        &(read("ruin-layout/src/fx/fx_wgpu.wgsl")? + &blend),
        FX,
        "RUIN_FX_HLSL",
    )?;
    let view3d = shaders::whole_hlsl(&read("ruin/src/render/view3d.wgsl")?, VIEW3D)?;
    let abi = abi::description(&modules, None)?;
    let csharp = csharp::bindings(&abi, None)?;
    let element = csharp::element(&abi, None)?;
    let lua = lua::bindings(&abi, None)?;
    let cpp = cpp::element(&abi, None)?;
    let swift = swift::element(&abi, None)?;
    let shaders = crate_dir.join("shaders");
    Ok(vec![
        (crate_dir.join("include").join("ruin.h"), header),
        (crate_dir.join("include").join("ruin.abi.json"), abi.file()),
        (crate_dir.join("include").join("ruin_element.hpp"), cpp),
        (shaders.join("ruin_paint.hlsl"), paint),
        (shaders.join("ruin_world.hlsl"), world),
        (shaders.join("ruin_fx.hlsl"), fx),
        (shaders.join("ruin_view3d.hlsl"), view3d),
        (crate_dir.join("bindings").join("csharp").join("Ruin.g.cs"), csharp),
        (crate_dir.join("bindings").join("csharp").join("Element.g.cs"), element),
        (crate_dir.join("bindings").join("lua").join("ruin_native.lua"), lua),
        (crate_dir.join("bindings").join("swift").join(swift::FILE), swift),
    ])
}

/// A source file of the crate, as the generators read it: `lib.rs` first, then each module it declares.
struct Module {
    /// `lib`, or the module's name.
    name: String,
    /// Its `//!` docs.
    docs: Vec<String>,
    /// Its `#![...]` attributes.
    attrs: Vec<Attribute>,
    /// The feature it's declared under, if any, where it may be missing from the library that this is written for.
    feature: Option<String>,
    /// The same, where it's on by default.
    default_feature: Option<String>,
    items: Vec<Item>,
}

impl Module {
    /// The preprocessor symbol a library built with the module's feature is declared under, in C and C#.
    fn symbol(&self) -> Option<String> {
        self.feature
            .as_ref()
            .map(|f| format!("RUIN_FEATURE_{}", f.to_uppercase().replace('-', "_")))
    }
}

/// The crate's `lib.rs` (named `lib`) and the modules it declares in files beside it, in order.
fn modules(src: &Path) -> Result<Vec<Module>, String> {
    let lib = parse(&src.join("lib.rs"))?;
    let mut modules = Vec::new();
    for item in &lib.items {
        if let Item::Mod(m) = item
            && m.content.is_none()
            && matches!(m.vis, Visibility::Public(_))
        {
            let name = m.ident.to_string();
            let file = parse(&src.join(format!("{name}.rs")))?;
            modules.push(Module {
                name,
                docs: docs(&file.attrs),
                attrs: file.attrs,
                feature: feature(&m.attrs)?,
                default_feature: None,
                items: file.items,
            });
        }
    }
    modules.insert(
        0,
        Module {
            name: "lib".to_string(),
            docs: docs(&lib.attrs),
            attrs: lib.attrs,
            feature: None,
            default_feature: None,
            items: lib.items,
        },
    );
    Ok(modules)
}

/// The modules for whoever builds the library with the `default` features, or adds to them: what those have is there.
fn whole(mut modules: Vec<Module>, default: &BTreeSet<String>) -> Vec<Module> {
    for m in &mut modules {
        if m.feature.as_ref().is_some_and(|f| default.contains(f)) {
            m.default_feature = m.feature.take();
        }
    }
    modules
}

/// The modules in a library built with the features `on`, and no others.
fn built(mut modules: Vec<Module>, on: &BTreeSet<String>) -> Vec<Module> {
    modules.retain(|m| m.feature.as_ref().is_none_or(|f| on.contains(f)));
    for m in &mut modules {
        m.feature = None;
    }
    modules
}

/// The header for the crate's `lib.rs` and the modules it declares. `made` says where it's from, when it isn't the one
/// beside the crate.
fn header(modules: &[Module], made: Option<&str>) -> Result<String, String> {
    let mut h = Header::default();
    for (i, m) in modules.iter().enumerate() {
        if i == 0 {
            h.preamble(&m.docs, made);
        } else {
            h.section(&m.name, &m.docs);
        }
        let symbol = m.symbol();
        if let Some(s) = &symbol {
            let _ = writeln!(h.out, "\n#ifdef {s}");
        }
        h.items(&m.name, &m.items)?;
        if let Some(s) = &symbol {
            let _ = writeln!(h.out, "\n#endif // {s}");
        }
    }
    Ok(h.finish())
}

/// The feature a module is declared under (`#[cfg(feature = "name")]`), if any; any other `cfg` is an error.
fn feature(attrs: &[Attribute]) -> Result<Option<String>, String> {
    let mut found = None;
    for a in attrs.iter().filter(|a| a.path().is_ident("cfg")) {
        let Meta::List(list) = &a.meta else {
            return Err("a cfg without a condition".into());
        };
        let cond: syn::MetaNameValue = syn::parse2(list.tokens.clone())
            .map_err(|_| format!("only cfg(feature = \"name\") is written in C, not cfg({})", list.tokens))?;
        match (&cond.value, cond.path.is_ident("feature")) {
            (Expr::Lit(ExprLit { lit: Lit::Str(s), .. }), true) if found.is_none() => found = Some(s.value()),
            _ => {
                return Err(format!(
                    "only one cfg(feature = \"name\") is written in C, not cfg({})",
                    list.tokens
                ));
            }
        }
    }
    Ok(found)
}

fn parse(path: &Path) -> Result<syn::File, String> {
    let source = std::fs::read_to_string(path).map_err(|e| format!("can't read {}: {e}", path.display()))?;
    syn::parse_file(&source).map_err(|e| format!("can't parse {}: {e}", path.display()))
}

/// The header as it's written.
#[derive(Default)]
struct Header {
    out: String,
    /// The C names of the types written so far: what a later declaration may use.
    types: HashSet<String>,
    /// The integer type of each typedef of one, for the constants declared with it.
    integers: Vec<(String, String)>,
    /// The constants written so far.
    consts: HashSet<String>,
    /// Whether it has `ruin_ui_site`, for `RUIN_UI_SITE`.
    ui_site: bool,
}

const TOP: &str = "\
// ruin.h: Ruin's C API.
//
";

const MADE: &str = "\
// Generated by ruin-capi-gen from crates/ruin-capi/src. Don't edit it by hand: change the Rust sources and run
// `cargo run -p ruin-capi-gen` (CI fails when this file isn't what that writes).
";

/// Where a generated file is from: `made` as a comment whose lines start with `start`, or what `ours` says of the one
/// beside the crate.
fn provenance(start: &str, made: Option<&str>, ours: &str) -> String {
    match made {
        None => ours.to_owned(),
        Some(made) => app::lines(made, 110)
            .iter()
            .map(|line| format!("{start} {line}\n"))
            .collect(),
    }
}

const OPEN: &str = "
#ifndef RUIN_H
#define RUIN_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

// A compile-time check of the records' layouts, in C and C++.
#if defined(__cplusplus)
#define RUIN_STATIC_ASSERT(cond, name) static_assert(cond, #name)
#elif defined(__STDC_VERSION__) && __STDC_VERSION__ >= 201112L
#define RUIN_STATIC_ASSERT(cond, name) _Static_assert(cond, #name)
#else
#define RUIN_STATIC_ASSERT(cond, name) typedef char ruin_static_assert_##name[(cond) ? 1 : -1]
#endif

#ifdef __cplusplus
extern \"C\" {
#endif
";

const CLOSE_EXTERN: &str = "
#ifdef __cplusplus
}
#endif
";

const CLOSE: &str = "
#endif // RUIN_H
";

/// Where a call is in C, written once the header has `RuinSite`.
const SITE_MACROS: &str = "
// Where in the app's code this is: its file, line and function, for `ruin_ui_site` and `ruin_document_set_site`.
#ifdef __cplusplus
#define RUIN_HERE (RuinSite{__FILE__, (uint32_t)__LINE__, 0u, __func__})
#else
#define RUIN_HERE ((RuinSite){__FILE__, (uint32_t)__LINE__, 0u, __func__})
#endif
";

/// Immediate mode's use of it, written once the header has `ruin_ui_site`.
const UI_SITE_MACRO: &str = "
// Says the next widget of `ui` is built here: `RUIN_UI_SITE(ui); ruin_ui_button(ui, ...);`.
#define RUIN_UI_SITE(ui) ruin_ui_site((ui), RUIN_HERE)
";

/// What makes a `RuinStr` from what C and C++ have, written right after it. A function's parameter is a [`TEXT`], which
/// in C++ converts by itself. That's for parameters alone: 32-bit and ARM64 Windows return a C++ type with a constructor
/// another way than C's struct, so what's returned stays a `RuinStr`.
const STR_HELPERS: &str = "
// A literal as a `RuinStr`, its length known when it's compiled: `RUIN_STR(\"score\")`.
#ifdef __cplusplus
#define RUIN_STR(literal) (RuinStr{\"\" literal, sizeof(literal) - 1})
#else
#define RUIN_STR(literal) ((RuinStr){\"\" literal, sizeof(literal) - 1})
#endif

// A C string as a `RuinStr`, up to its first NUL byte. `ruin_str(NULL)` is no string at all.
static inline RuinStr ruin_str(const char *text) {
    RuinStr s;
    s.ptr = text;
    s.len = text ? RUIN_NUL : 0;
    return s;
}

// Whether a string is this C string.
static inline bool ruin_str_is(RuinStr s, const char *text) {
    size_t i;
    for (i = 0; i < s.len; i++) {
        if (text[i] == 0 || text[i] != s.ptr[i]) return false;
    }
    return text[i] == 0;
}

// A function's text parameter. In C it's a `RuinStr`. In C++ it's also made from a literal or another C string, a
// `std::string`, a `std::string_view`, or anything else with `data()` and `size()` of `char`:
// `ruin_document_element(doc, \"score\")`. It borrows their bytes for the call.
#ifdef __cplusplus
}
struct RuinText : RuinStr {
    RuinText(const RuinStr &text) : RuinStr(text) {}
    RuinText(const char *text) : RuinStr(ruin_str(text)) {}
    RuinText(const char *text, size_t bytes) : RuinStr{text, bytes} {}
    template <class S>
    RuinText(const S &text, decltype(static_cast<const char *>(text.data())) = nullptr,
             decltype(static_cast<size_t>(text.size())) = 0)
        : RuinStr{text.data(), text.size()} {}
};
extern \"C\" {
#else
typedef RuinStr RuinText;
#endif
";

/// A function's text parameter in the header: [`STR_HELPERS`].
const TEXT: &str = "RuinText";

/// A model's values from what C has, written once the header has `RuinModelValue`.
const VALUE_HELPERS: &str = "
// Values for a model: `ruin_model_set(model, RUIN_STR(\"score\"), ruin_value_number(3));`. A text's bytes are borrowed
// until the call it's given to returns, which copies them.
static inline RuinModelValue ruin_value_bool(bool on) {
    RuinModelValue v;
    v.kind = RUIN_VALUE_BOOL;
    v.boolean = on;
    v.number = 0;
    v.text = ruin_str(NULL);
    return v;
}

static inline RuinModelValue ruin_value_number(double number) {
    RuinModelValue v = ruin_value_bool(false);
    v.kind = RUIN_VALUE_NUMBER;
    v.number = number;
    return v;
}

static inline RuinModelValue ruin_value_text(RuinText text) {
    RuinModelValue v = ruin_value_bool(false);
    v.kind = RUIN_VALUE_TEXT;
    v.text = text;
    return v;
}
";

/// C++20's `std::source_location` as a `RuinSite`, with the column too.
const SITE_CPP: &str = "
#if defined(__cplusplus) && defined(__has_include)
#if __has_include(<version>)
#include <version>
#endif
#ifdef __cpp_lib_source_location
#include <source_location>
// Where the caller is, with its column, from C++20's `std::source_location`: `ruin_ui_site(ui, ruin_site());`.
inline RuinSite ruin_site(std::source_location at = std::source_location::current()) {
    return RuinSite{at.file_name(), (uint32_t)at.line(), (uint32_t)at.column(), at.function_name()};
}
#endif
#endif
";

impl Header {
    fn preamble(&mut self, docs: &[String], made: Option<&str>) {
        self.out.push_str(TOP);
        self.out.push_str(&provenance("//", made, MADE));
        self.out.push_str("//\n");
        comment(&mut self.out, "", docs);
        self.out.push_str(OPEN);
    }

    fn section(&mut self, name: &str, docs: &[String]) {
        let rule = "-".repeat(116 - name.len());
        let _ = write!(self.out, "\n// {name} {rule}\n");
        if !docs.is_empty() {
            self.out.push_str("//\n");
            comment(&mut self.out, "", docs);
        }
    }

    fn finish(mut self) -> String {
        let sites = self.types.contains("RuinSite");
        if sites {
            self.out.push_str(SITE_MACROS);
            if self.ui_site {
                self.out.push_str(UI_SITE_MACRO);
            }
        }
        if self.types.contains("RuinModelValue") {
            self.out.push_str(VALUE_HELPERS);
        }
        self.out.push_str(CLOSE_EXTERN);
        if sites {
            self.out.push_str(SITE_CPP);
        }
        self.out.push_str(CLOSE);
        self.out
    }

    fn items(&mut self, file: &str, items: &[Item]) -> Result<(), String> {
        for item in items {
            self.item(item).map_err(|e| format!("{file}.rs: {e}"))?;
        }
        Ok(())
    }

    fn item(&mut self, item: &Item) -> Result<(), String> {
        match item {
            Item::Const(c) if c.ident == "_" => self.assertion(&c.expr),
            Item::Const(c) if public(&c.vis) => {
                let name = c.ident.to_string();
                let value = match float_literal(&c.ty, &c.expr) {
                    Some(f) => f,
                    None => {
                        let ty = self.integer_type(&c.ty)?;
                        self.c_expr(&c.expr, &ty)?
                    }
                };
                self.gap();
                comment(&mut self.out, "", &docs(&c.attrs));
                let _ = writeln!(self.out, "#define {name} {value}");
                self.consts.insert(name);
                Ok(())
            }
            Item::Type(t) if public(&t.vis) => {
                let name = t.ident.to_string();
                if let Some(declaration) = self.callback_declaration(&t.ty, &name)? {
                    self.gap();
                    comment(&mut self.out, "", &docs(&t.attrs));
                    let _ = writeln!(self.out, "typedef {declaration};");
                    self.types.insert(name);
                    return Ok(());
                }
                let c = self.c_type(&t.ty)?;
                if let Some(int) = integer(&t.ty) {
                    self.integers.push((name.clone(), int.to_string()));
                }
                self.gap();
                comment(&mut self.out, "", &docs(&t.attrs));
                let _ = writeln!(self.out, "typedef {};", declare(&c, &name)?);
                self.types.insert(name);
                Ok(())
            }
            Item::Struct(s) if public(&s.vis) => {
                let name = s.ident.to_string();
                self.gap();
                comment(&mut self.out, "", &docs(&s.attrs));
                if !repr_c(&s.attrs) {
                    let _ = writeln!(self.out, "typedef struct {name} {name};");
                    self.types.insert(name);
                    return Ok(());
                }
                let Fields::Named(fields) = &s.fields else {
                    return Err(format!("{name} is repr(C) without named fields"));
                };
                let mut body = String::new();
                for f in &fields.named {
                    let field = f.ident.as_ref().map(ToString::to_string).unwrap_or_default();
                    if !public(&f.vis) {
                        return Err(format!("{name}::{field} isn't pub: C sees every field"));
                    }
                    let c = self.c_type(&f.ty).map_err(|e| format!("{name}::{field}: {e}"))?;
                    comment(&mut body, "    ", &docs(&f.attrs));
                    let _ = writeln!(
                        body,
                        "    {};",
                        declare(&c, &field).map_err(|e| format!("{name}: {e}"))?
                    );
                }
                let _ = write!(self.out, "typedef struct {name} {{\n{body}}} {name};\n");
                if name == "RuinStr" {
                    self.out.push_str(STR_HELPERS);
                }
                self.types.insert(name);
                Ok(())
            }
            Item::Fn(f) if exported(&f.attrs) => {
                let name = f.sig.ident.to_string();
                if !public(&f.vis) {
                    return Err(format!("{name} is no_mangle but not pub"));
                }
                let abi = f.sig.abi.as_ref().and_then(|a| a.name.as_ref()).map(syn::LitStr::value);
                if abi.as_deref() != Some("C") {
                    return Err(format!("{name} is no_mangle but not extern \"C\""));
                }
                let ret = match &f.sig.output {
                    ReturnType::Default => "void".to_string(),
                    ReturnType::Type(_, ty) => {
                        let c = self.c_type(ty).map_err(|e| format!("{name}'s return: {e}"))?;
                        if c.array.is_some() {
                            return Err(format!("{name} returns an array"));
                        }
                        c.base
                    }
                };
                let mut params = Vec::new();
                for arg in &f.sig.inputs {
                    let FnArg::Typed(arg) = arg else {
                        return Err(format!("{name} takes self"));
                    };
                    let Pat::Ident(p) = &*arg.pat else {
                        return Err(format!("{name} has a parameter that isn't a plain name"));
                    };
                    let mut c = self.c_type(&arg.ty).map_err(|e| format!("{name}({}): {e}", p.ident))?;
                    if c.base == "RuinStr" {
                        c.base = TEXT.to_string();
                    }
                    params.push(declare(&c, &p.ident.to_string()).map_err(|e| format!("{name}: {e}"))?);
                }
                self.ui_site |= name == "ruin_ui_site";
                self.gap();
                comment(&mut self.out, "", &docs(&f.attrs));
                let head = if ret.ends_with('*') {
                    format!("{ret}{name}(")
                } else {
                    format!("{ret} {name}(")
                };
                let one_line = format!(
                    "{head}{});",
                    if params.is_empty() {
                        "void".to_string()
                    } else {
                        params.join(", ")
                    }
                );
                if one_line.len() <= 120 {
                    self.out.push_str(&one_line);
                } else {
                    self.out.push_str(&head);
                    for (i, p) in params.iter().enumerate() {
                        let end = if i + 1 == params.len() { ");" } else { "," };
                        let _ = write!(self.out, "\n    {p}{end}");
                    }
                }
                self.out.push('\n');
                Ok(())
            }
            _ => Ok(()),
        }
    }

    /// A blank line between declarations.
    fn gap(&mut self) {
        if !self.out.ends_with("\n\n") {
            self.out.push('\n');
        }
    }

    /// `assert!(size_of::<T>() == N)`, for every target or 64-bit ones, as a static assertion; any other assertion is
    /// Rust's alone.
    fn assertion(&mut self, expr: &Expr) -> Result<(), String> {
        let Some(SizeAssertion { ty, n, only_64_bit }) = size_assertion(expr) else {
            return Ok(());
        };
        if !self.types.contains(&ty) {
            return Ok(());
        }
        if !self.out.ends_with("_bytes);\n") {
            self.out.push('\n');
        }
        let unless = if only_64_bit { "sizeof(void *) != 8 || " } else { "" };
        let _ = writeln!(
            self.out,
            "RUIN_STATIC_ASSERT({unless}sizeof({ty}) == {n}, {ty}_is_{n}_bytes);"
        );
        Ok(())
    }

    /// The Rust integer type a constant of type `ty` has, through a typedef.
    fn integer_type(&self, ty: &Type) -> Result<String, String> {
        if let Some(int) = integer(ty) {
            return Ok(int.to_string());
        }
        let name = path_ident(ty).unwrap_or_default();
        self.integers
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, int)| int.clone())
            .ok_or_else(|| format!("a constant of type {} isn't an integer", tokens(ty)))
    }

    /// An integer constant's expression in C, its literals typed as `ty`.
    fn c_expr(&self, e: &Expr, ty: &str) -> Result<String, String> {
        let suffix = match ty {
            "u8" | "u16" | "u32" => "u",
            "u64" | "usize" => "ull",
            _ => "",
        };
        Ok(match e {
            Expr::Lit(ExprLit { lit: Lit::Int(n), .. }) => {
                let text = n.to_string();
                let digits = text.strip_suffix(n.suffix()).unwrap_or(&text).replace('_', "");
                if ty == "usize" {
                    format!("((size_t){digits}{suffix})")
                } else {
                    format!("{digits}{suffix}")
                }
            }
            Expr::Paren(p) => self.c_expr(&p.expr, ty)?,
            Expr::Unary(u) if matches!(u.op, syn::UnOp::Neg(_)) => format!("-{}", self.c_expr(&u.expr, ty)?),
            Expr::Binary(b) => {
                let op = match b.op {
                    BinOp::Shl(_) => "<<",
                    BinOp::Shr(_) => ">>",
                    BinOp::BitOr(_) => "|",
                    BinOp::BitAnd(_) => "&",
                    BinOp::Add(_) => "+",
                    BinOp::Sub(_) => "-",
                    BinOp::Mul(_) => "*",
                    _ => return Err(format!("can't write {} in C", tokens(e))),
                };
                let left = self.c_expr(&b.left, ty)?;
                // A shift's count needn't be typed.
                let right = match (&b.op, &*b.right) {
                    (BinOp::Shl(_) | BinOp::Shr(_), Expr::Lit(ExprLit { lit: Lit::Int(n), .. })) => {
                        n.base10_digits().to_string()
                    }
                    _ => self.c_expr(&b.right, ty)?,
                };
                format!("({left} {op} {right})")
            }
            Expr::Path(p) => {
                let path: Vec<String> = p.path.segments.iter().map(|s| s.ident.to_string()).collect();
                match path.iter().map(String::as_str).collect::<Vec<_>>()[..] {
                    ["u32", "MAX"] => "0xffffffffu".to_string(),
                    ["u64", "MAX"] => "0xffffffffffffffffull".to_string(),
                    ["usize", "MAX"] => "SIZE_MAX".to_string(),
                    [name] if self.consts.contains(name) => name.to_string(),
                    _ => return Err(format!("{} isn't a constant the header has", tokens(e))),
                }
            }
            _ => return Err(format!("can't write {} in C", tokens(e))),
        })
    }

    /// Nullable C callback aliases. Rust guarantees `Option<extern fn>` uses a null function pointer for None.
    fn callback_declaration(&self, ty: &Type, name: &str) -> Result<Option<String>, String> {
        let Type::Path(path) = ty else { return Ok(None) };
        let Some(segment) = path.path.segments.last().filter(|s| s.ident == "Option") else {
            return Ok(None);
        };
        let PathArguments::AngleBracketed(args) = &segment.arguments else {
            return Ok(None);
        };
        let Some(GenericArgument::Type(Type::BareFn(f))) = args.args.first() else {
            return Ok(None);
        };
        if f.abi
            .as_ref()
            .and_then(|a| a.name.as_ref())
            .map(syn::LitStr::value)
            .as_deref()
            != Some("C")
            || f.variadic.is_some()
            || f.lifetimes.is_some()
            || args.args.len() != 1
        {
            return Err(format!("{name} must be a non-variadic extern C callback"));
        }
        let ret = match &f.output {
            ReturnType::Default => "void".to_owned(),
            ReturnType::Type(_, ty) => {
                let c = self.c_type(ty)?;
                if c.array.is_some() {
                    return Err(format!("{name} returns an array"));
                }
                c.base
            }
        };
        let mut params = Vec::new();
        for (i, arg) in f.inputs.iter().enumerate() {
            let arg_name = arg
                .name
                .as_ref()
                .map_or_else(|| format!("arg{i}"), |(n, _)| n.to_string());
            params.push(declare(&self.c_type(&arg.ty)?, &arg_name)?);
        }
        Ok(Some(format!(
            "{ret} (*{name})({})",
            if params.is_empty() {
                "void".to_owned()
            } else {
                params.join(", ")
            }
        )))
    }

    /// A Rust type in C.
    fn c_type(&self, ty: &Type) -> Result<CType, String> {
        match ty {
            Type::Path(p) => {
                let Some(last) = p.path.segments.last() else {
                    return Err("an empty path".to_string());
                };
                let name = last.ident.to_string();
                let c = match name.as_str() {
                    "u8" => "uint8_t",
                    "u16" => "uint16_t",
                    "u32" => "uint32_t",
                    "u64" => "uint64_t",
                    "i8" => "int8_t",
                    "i16" => "int16_t",
                    "i32" => "int32_t",
                    "i64" => "int64_t",
                    "usize" => "size_t",
                    "isize" => "ptrdiff_t",
                    "f32" => "float",
                    "f64" => "double",
                    "bool" => "bool",
                    "c_char" => "char",
                    "c_void" => "void",
                    other if self.types.contains(other) => other,
                    other => return Err(format!("{other} isn't a type the header has (yet)")),
                };
                Ok(CType {
                    base: c.to_string(),
                    array: None,
                })
            }
            Type::Ptr(p) => {
                let inner = self.c_type(&p.elem)?;
                if inner.array.is_some() {
                    return Err("a pointer to an array".to_string());
                }
                let base = match (p.const_token.is_some(), inner.base.ends_with('*')) {
                    (true, false) => format!("const {} *", inner.base),
                    (true, true) => format!("{} const *", inner.base.trim_end()),
                    (false, false) => format!("{} *", inner.base),
                    (false, true) => format!("{}*", inner.base),
                };
                Ok(CType { base, array: None })
            }
            Type::Array(a) => {
                let inner = self.c_type(&a.elem)?;
                let len = match &a.len {
                    Expr::Lit(ExprLit { lit: Lit::Int(n), .. }) => n.base10_digits().to_string(),
                    Expr::Path(p) if p.path.get_ident().is_some_and(|i| self.consts.contains(&i.to_string())) => {
                        tokens(&a.len)
                    }
                    other => return Err(format!("an array of length {}", tokens(other))),
                };
                let array = format!("[{len}]{}", inner.array.unwrap_or_default());
                Ok(CType {
                    base: inner.base,
                    array: Some(array),
                })
            }
            Type::Tuple(t) if t.elems.is_empty() => Ok(CType {
                base: "void".to_string(),
                array: None,
            }),
            Type::Paren(p) => self.c_type(&p.elem),
            other => Err(format!("can't write {} in C", tokens(other))),
        }
    }
}

/// What `assert!(size_of::<T>() == N)` asserts.
struct SizeAssertion {
    /// `T`.
    ty: String,
    /// `N`, in decimal.
    n: String,
    /// It holds on 64-bit targets alone: `T` has pointers or `usize`s.
    only_64_bit: bool,
}

/// What `expr` asserts of a type's size, if it's `assert!(size_of::<T>() == N)` or
/// `assert!(cfg!(not(target_pointer_width = "64")) || size_of::<T>() == N)`.
fn size_assertion(expr: &Expr) -> Option<SizeAssertion> {
    let Expr::Macro(m) = expr else { return None };
    if !m.mac.path.is_ident("assert") {
        return None;
    }
    let Ok(Expr::Binary(mut b)) = syn::parse2::<Expr>(m.mac.tokens.clone()) else {
        return None;
    };
    let only_64_bit = matches!(b.op, BinOp::Or(_));
    if only_64_bit {
        let Expr::Macro(unless) = &*b.left else { return None };
        let not_64_bit = quote::quote!(not(target_pointer_width = "64")).to_string();
        if !unless.mac.path.is_ident("cfg") || unless.mac.tokens.to_string() != not_64_bit {
            return None;
        }
        let Expr::Binary(size) = *b.right else { return None };
        b = size;
    }
    let (BinOp::Eq(_), Expr::Call(call), Expr::Lit(ExprLit { lit: Lit::Int(n), .. })) = (&b.op, &*b.left, &*b.right)
    else {
        return None;
    };
    let Expr::Path(f) = &*call.func else { return None };
    let last = f.path.segments.last()?;
    if last.ident != "size_of" || !call.args.is_empty() {
        return None;
    }
    let PathArguments::AngleBracketed(args) = &last.arguments else {
        return None;
    };
    let Some(GenericArgument::Type(Type::Path(t))) = args.args.first() else {
        return None;
    };
    Some(SizeAssertion {
        ty: t.path.get_ident()?.to_string(),
        n: n.base10_digits().to_string(),
        only_64_bit,
    })
}

/// A type in C: its base, and its array dimensions, written after the name.
struct CType {
    base: String,
    array: Option<String>,
}

/// `name` declared with type `c`. An error for a word that a system's headers define: a program that includes one of them before
/// `ruin.h` has no such name, and a struct without that field.
fn declare(c: &CType, name: &str) -> Result<String, String> {
    if DEFINED.contains(&name) {
        return Err(format!(
            "`{name}` is a macro in a system's headers: call it something else"
        ));
    }
    let array = c.array.as_deref().unwrap_or("");
    Ok(if c.base.ends_with('*') {
        format!("{}{name}{array}", c.base)
    } else {
        format!("{} {name}{array}", c.base)
    })
}

/// Words that mean something else after `windows.h` and those with it, a Unix system's headers, or Qt's.
const DEFINED: [&str; 21] = [
    "near",
    "far",
    "pascal",
    "cdecl",
    "interface",
    "small",
    "hyper",
    "environ",
    "errno",
    "stdin",
    "stdout",
    "stderr",
    "unix",
    "linux",
    "complex",
    "signals",
    "slots",
    "emit",
    "foreach",
    "forever",
    "assert",
];

fn tokens(t: &impl ToTokens) -> String {
    let stream: TokenStream = t.to_token_stream();
    stream.to_string()
}

fn public(vis: &Visibility) -> bool {
    matches!(vis, Visibility::Public(_))
}

/// The Rust integer type `ty` names, if it's one.
fn integer(ty: &Type) -> Option<&'static str> {
    const INTS: [&str; 10] = ["u8", "u16", "u32", "u64", "usize", "i8", "i16", "i32", "i64", "isize"];
    let name = path_ident(ty)?;
    INTS.into_iter().find(|i| *i == name)
}

fn path_ident(ty: &Type) -> Option<String> {
    match ty {
        Type::Path(p) => p.path.get_ident().map(ToString::to_string),
        _ => None,
    }
}

fn repr_c(attrs: &[Attribute]) -> bool {
    attrs
        .iter()
        .any(|a| a.path().is_ident("repr") && a.parse_args::<syn::Ident>().is_ok_and(|i| i == "C"))
}

/// Whether the attributes export a function: `#[unsafe(no_mangle)]`.
fn exported(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|a| match &a.meta {
        Meta::List(l) if l.path.is_ident("unsafe") => l.tokens.to_string() == "no_mangle",
        Meta::Path(p) => p.is_ident("no_mangle"),
        _ => false,
    })
}

/// The doc comment's lines, each without the space after `///`.
fn docs(attrs: &[Attribute]) -> Vec<String> {
    let mut lines = Vec::new();
    for a in attrs {
        if !a.path().is_ident("doc") {
            continue;
        }
        let Meta::NameValue(nv) = &a.meta else { continue };
        let Expr::Lit(ExprLit { lit: Lit::Str(s), .. }) = &nv.value else {
            continue;
        };
        for line in s.value().split('\n') {
            lines.push(line.strip_prefix(' ').unwrap_or(line).to_string());
        }
    }
    lines
}

/// Writes doc lines as a C comment, indented by `indent`, rustdoc's markup made plain: links become their text,
/// headings end in a colon, code blocks are indented and kept as they are.
fn comment(out: &mut String, indent: &str, lines: &[String]) {
    let mut code = false;
    let mut heading = false;
    for line in lines {
        let trimmed = line.trim_start();
        if std::mem::take(&mut heading) && trimmed.is_empty() {
            continue;
        }
        if trimmed.starts_with("```") {
            code = !code;
            continue;
        }
        let text = if code {
            format!("    {line}")
        } else {
            match trimmed.strip_prefix("# ") {
                Some(title) if !trimmed.starts_with("#[") => {
                    heading = true;
                    format!("{title}:")
                }
                _ => plain(line),
            }
        };
        if text.is_empty() {
            let _ = writeln!(out, "{indent}//");
        } else {
            let _ = writeln!(out, "{indent}// {text}");
        }
    }
}

/// A line of rustdoc with its links made plain: ``[`x`](path)`` and ``[`x`]`` become `` `x` ``, `[text](url)`
/// becomes `text (url)` for a web link and `text` for a path.
fn plain(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(open) = rest.find('[') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find(']') else {
            out.push_str(&rest[open..]);
            return out;
        };
        let text = &after[..close];
        let mut tail = &after[close + 1..];
        let mut target = None;
        if let Some(t) = tail.strip_prefix('(')
            && let Some(end) = t.find(')')
        {
            target = Some(&t[..end]);
            tail = &t[end + 1..];
        }
        let is_link = target.is_some() || (text.starts_with('`') && text.ends_with('`') && text.len() > 1);
        if !is_link {
            // Not a link: an index (`[t - 1]`) or a bracket in prose.
            out.push('[');
            rest = after;
            continue;
        }
        out.push_str(text);
        if let Some(url) = target.filter(|t| t.contains("://")) {
            let _ = write!(out, " ({url})");
        }
        rest = tail;
    }
    out.push_str(rest);
    out
}

/// The functions a header declares, by name, in order: for a report or a check.
pub fn functions(header: &str) -> Vec<String> {
    let mut names = Vec::new();
    for line in header.lines() {
        if line.starts_with("//") || line.starts_with('#') || line.starts_with(' ') || line.starts_with("typedef") {
            continue;
        }
        if let Some(open) = line.find('(') {
            let name = line[..open].rsplit([' ', '*']).next().unwrap_or("");
            if name.starts_with("ruin_") {
                names.push(name.to_string());
            }
        }
    }
    names
}

/// An `f32` constant's C value, when it's a float literal: `40.0` is `40.0f`.
fn float_literal(ty: &Type, expr: &Expr) -> Option<String> {
    if path_ident(ty)? != "f32" {
        return None;
    }
    match expr {
        Expr::Lit(ExprLit { lit: Lit::Float(f), .. }) => Some(format!("{}f", f.base10_digits())),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_become_code_spans() {
        assert_eq!(plain("see [`Foo`](crate::Foo) and [`bar`]."), "see `Foo` and `bar`.");
        assert_eq!(plain("[docs](https://example.com/x)"), "docs (https://example.com/x)");
        assert_eq!(plain("`targets()[t - 1]` stays"), "`targets()[t - 1]` stays");
    }

    #[test]
    fn types_and_constants_are_written_in_c() {
        let file: syn::File = syn::parse_quote! {
            /// A number.
            pub type Thing = u32;
            pub const A: Thing = 1 << 16;
            pub const B: usize = usize::MAX;
            pub const C: u64 = 0x10;
            #[repr(C)]
            pub struct Rec { pub a: [f32; 4], pub p: *const u8, pub q: *mut *const c_char }
            pub struct Opaque { x: u32 }
            const _: () = assert!(size_of::<Rec>() == 32);
            #[repr(C)]
            pub struct Held { pub p: *const u8 }
            const _: () = assert!(cfg!(not(target_pointer_width = "64")) || size_of::<Held>() == 8);
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn ruin_go(o: *mut Opaque, n: Thing) -> *const Rec { todo!() }
        };
        let mut h = Header::default();
        h.items("test", &file.items).expect("writes");
        let out = h.out;
        assert!(out.contains("// A number.\ntypedef uint32_t Thing;"), "{out}");
        assert!(out.contains("#define A (1u << 16)"), "{out}");
        assert!(out.contains("#define B SIZE_MAX"), "{out}");
        assert!(out.contains("#define C 0x10ull"), "{out}");
        assert!(
            out.contains("    float a[4];\n    const uint8_t *p;\n    const char **q;"),
            "{out}"
        );
        assert!(out.contains("typedef struct Opaque Opaque;"), "{out}");
        assert!(
            out.contains("RUIN_STATIC_ASSERT(sizeof(Rec) == 32, Rec_is_32_bytes);"),
            "{out}"
        );
        assert!(
            out.contains("RUIN_STATIC_ASSERT(sizeof(void *) != 8 || sizeof(Held) == 8, Held_is_8_bytes);"),
            "{out}"
        );
        assert!(out.contains("const Rec *ruin_go(Opaque *o, Thing n);"), "{out}");
        assert_eq!(functions(&out), ["ruin_go"]);
    }

    #[test]
    fn unknown_types_are_errors() {
        let file: syn::File = syn::parse_quote! {
            #[unsafe(no_mangle)]
            pub extern "C" fn ruin_bad(v: Vec<u8>) {}
        };
        let mut h = Header::default();
        assert!(h.items("test", &file.items).is_err());
    }

    #[test]
    fn names_that_windows_h_defines_are_errors() {
        let field: syn::File = syn::parse_quote! {
            #[repr(C)]
            pub struct Camera { pub eye: [f32; 3], pub near: f32 }
        };
        let why = Header::default().items("test", &field.items).unwrap_err();
        assert!(why.contains("Camera") && why.contains("`near`"), "{why}");
        let parameter: syn::File = syn::parse_quote! {
            #[unsafe(no_mangle)]
            pub extern "C" fn ruin_see(far: f32) {}
        };
        assert!(Header::default().items("test", &parameter.items).is_err());
        let callback: syn::File = syn::parse_quote! { pub type See = Option<unsafe extern "C" fn(far: f32)>; };
        assert!(Header::default().items("test", &callback.items).is_err());
    }

    #[test]
    fn nullable_callbacks_are_c_function_pointer_typedefs() {
        let file: syn::File = syn::parse_quote! {
            pub struct Ui { hidden: u8 }
            pub type Build = Option<unsafe extern "C" fn(ui: *mut Ui, row: usize, data: *mut c_void)>;
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn ruin_build(build: Build) {}
        };
        let mut h = Header::default();
        h.items("test", &file.items).unwrap();
        assert!(h.out.contains("typedef void (*Build)(Ui *ui, size_t row, void *data);"));
        assert!(h.out.contains("void ruin_build(Build build);"));
        let bad: syn::File = syn::parse_quote! { pub type RustFn = Option<fn()>; };
        assert!(Header::default().items("test", &bad.items).is_err());
    }
}
