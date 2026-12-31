//! Writes the end of `ruin_native.lua`: `K.elements`, the members of an element in Lua, one for each function that the
//! description says is an element's own. `ruin.lua`, by hand, has the rest of the type, and what these call.
//!
//! [`crate::element`] says what the members are. Here a property is a pair of functions that `ruin.lua`'s metatable
//! calls; what a method writes is its results, and what a property writes, when it's several, a table with their names; none
//! is nil; and a failure is an error at the line that called.

use std::fmt::Write as _;

use crate::app::lines;
use crate::element::{Arg, Gives, Is, Kind, Member, members};
use crate::json::Json;

const TOP: &str = "
-- What an element of a page has. ruin.lua makes its elements of it: `get` and `set` are what reads and sets a property, by its
-- name, and `method` the rest. `h` is what they call there. Where a comment says that a call fails, it's an error here.

---@class ruin.Element
";

/// The widest a comment is.
const WIDTH: usize = 116;

/// The Lua for the elements of the API that `api` describes.
pub fn elements(api: &Json) -> Result<String, String> {
    let members = members(api)?;
    let mut out = TOP.to_owned();
    for m in members.iter().filter(|m| m.kind == Kind::Get) {
        docs(m, "", &mut out);
        let (ty, about) = given(api, m);
        let _ = writeln!(out, "---@field {} {ty}{about}", m.name);
    }
    out.push_str("local method = {}\n\nfunction K.elements(C, h)\n    local get, set = {}, {}\n");
    for m in &members {
        write(api, m, &mut out);
        if let Some(set) = &m.set {
            write(api, set, &mut out);
        }
    }
    out.push_str("\n    return get, set, method\nend\n");
    Ok(out)
}

/// The first paragraph of what `m` does, and its name in C.
fn docs(m: &Member<'_>, indent: &str, out: &mut String) {
    let docs = m.docs();
    let first = docs.split("\n\n").next().unwrap_or_default().replace('\n', " ");
    let c = match &m.set {
        Some(set) => format!("`{}` and `{}`", m.function.text("name"), set.function.text("name")),
        None => format!("`{}`", m.function.text("name")),
    };
    for line in lines(&format!("{} In C: {c}.", first.trim()), WIDTH - indent.len()) {
        let _ = writeln!(out, "{indent}--- {line}");
    }
}

/// Writes `m` as a function.
fn write(api: &Json, m: &Member<'_>, out: &mut String) {
    let taken: Vec<&Arg<'_>> = m.taken().collect();
    let names: Vec<String> = taken.iter().map(|a| ident(a.name)).collect();
    let name = m.name;
    let kind = match m.kind {
        Kind::Get => "get",
        Kind::Set => "set",
        Kind::Method => "method",
    };
    out.push('\n');
    if m.kind == Kind::Method {
        docs(m, "    ", out);
        for a in &taken {
            let (ty, about) = param(api, a);
            let _ = writeln!(out, "    ---@param {}{ty}{about}", ident(a.name));
        }
        let several: Vec<_> = m.written().collect();
        if several.len() > 1 {
            for (name, ty) in several {
                let _ = writeln!(out, "    ---@return {} {name}", named(api, ty).0);
            }
        } else if m.gives != Gives::Done {
            let (ty, about) = given(api, m);
            let _ = writeln!(out, "    ---@return {ty}{about}");
        }
    }
    let _ = writeln!(out, "    function {kind}:{name}({})", names.join(", "));
    let mut line = |text: &str| {
        let _ = writeln!(out, "        {text}");
    };
    // Text is a string of its own before it's viewed, so that it's there for the call.
    for a in &taken {
        let lua = ident(a.name);
        match a.is {
            Is::Text { none } => line(&format!("{lua} = h.string({lua}, \"{}\", {none})", a.name)),
            Is::Value(ty) => {
                if let Some(ty) = checked(api, ty) {
                    line(&format!("h.check({lua}, \"{}\", \"{ty}\")", a.name));
                }
            }
            _ => {}
        }
    }
    let written: Vec<(String, &Json)> = m.written().map(|(name, ty)| (ident(name), ty)).collect();
    for (name, ty) in &written {
        let c = ty.as_text();
        let made = if is_struct(api, ty) {
            c.to_string()
        } else {
            format!("{}[1]", super::c_name(c).unwrap_or(c))
        };
        line(&format!("local {name} = ffi.new \"{made}\""));
    }
    let args: Vec<String> = m
        .args
        .iter()
        .map(|a| {
            let lua = ident(a.name);
            match a.is {
                Is::Doc => format!("h.{}(self)", if m.says_failure() { "raw" } else { "ask" }),
                Is::This => "self.node".to_string(),
                Is::User => format!("{lua} or 1"),
                Is::Text { .. } => format!("h.view({lua})"),
                Is::Element { none } => format!("h.other(self, {lua}, \"{}\", {none})", a.name),
                Is::Read { of, none } => format!("h.struct({lua}, \"{}\", \"{}\", {none})", a.name, of.as_text()),
                Is::Value(ty) if is_struct(api, ty) => {
                    format!("h.struct({lua}, \"{}\", \"{}\", false)", a.name, ty.as_text())
                }
                Is::Value(_) => lua,
                Is::Written(_) => ident(a.name.strip_prefix("out_").unwrap_or(a.name)),
            }
        })
        .collect();
    let values: Vec<String> = written
        .iter()
        .map(|(name, ty)| {
            if is_struct(api, ty) {
                name.clone()
            } else {
                format!("{name}[0]")
            }
        })
        .collect();
    let value = if values.len() > 1 && m.kind == Kind::Get {
        let fields: Vec<String> = written
            .iter()
            .zip(&values)
            .map(|((n, _), v)| format!("{n} = {v}"))
            .collect();
        format!("{{ {} }}", fields.join(", "))
    } else {
        values.join(", ")
    };
    line(&format!("local r = C.{}({})", m.function.text("name"), args.join(", ")));
    match m.gives {
        Gives::Change if m.kind == Kind::Set => line("h.changed(r)"),
        Gives::Change => line("return h.changed(r)"),
        Gives::Done => line("h.worked(r)"),
        Gives::Written => {
            line("h.worked(r)");
            line(&format!("return {value}"));
        }
        Gives::WrittenOrNone => {
            line("h.answered()");
            line("if r then");
            line(&format!("    return {value}"));
            line("end");
        }
        // The text is Ruin's until the next call, so it's copied before that.
        Gives::Text { none } => {
            line(&format!("local text = h.text(r, {none})"));
            line("h.answered()");
            line("return text");
        }
        Gives::Element => {
            line("h.answered()");
            line(&format!("return h.at(self, r, \"{name}\")"));
        }
        Gives::Value(_) => {
            line("h.answered()");
            line("return r");
        }
    }
    out.push_str("    end\n");
}

/// What a member gives, as LuaLS has it, and what there's to say about that.
fn given(api: &Json, m: &Member<'_>) -> (String, String) {
    let none = |none: bool| if none { "?" } else { "" };
    match m.gives {
        Gives::Change => ("boolean".to_string(), " changed".to_string()),
        Gives::Done => ("nil".to_string(), String::new()),
        Gives::Text { none: n } => (format!("string{}", none(n)), String::new()),
        Gives::Element => ("ruin.Element".to_string(), String::new()),
        Gives::Value(ty) => named(api, ty),
        Gives::Written | Gives::WrittenOrNone => {
            let mut written = m.written();
            let (Some((_, ty)), None) = (written.next(), written.next()) else {
                let fields: Vec<String> = m
                    .written()
                    .map(|(name, ty)| format!("{name}: {}", named(api, ty).0))
                    .collect();
                return (format!("{{ {} }}", fields.join(", ")), String::new());
            };
            let (ty, about) = named(api, ty);
            (format!("{ty}{}", none(m.gives == Gives::WrittenOrNone)), about)
        }
    }
}

/// What a parameter is, after its name, and what there's to say about it.
fn param(api: &Json, a: &Arg<'_>) -> (String, String) {
    let (ty, none, about) = match a.is {
        Is::Text { none } => ("string".to_string(), none, String::new()),
        Is::Element { none } => ("ruin.Element".to_string(), none, String::new()),
        Is::User => (
            "integer".to_string(),
            true,
            " whose doing it is: 1 when it's left out".to_string(),
        ),
        Is::Read { of, none } => {
            let (ty, about) = named(api, of);
            (ty + "|table", none, about)
        }
        Is::Value(ty) => {
            let (ty, about) = named(api, ty);
            match a.param.text("values") {
                "" if about.is_empty() => (ty, false, about),
                "" => (ty + "|table", false, about),
                values => (ty, false, format!(" a `{values}`{}", example(api, values))),
            }
        }
        Is::Doc | Is::This | Is::Written(_) => ("nil".to_string(), false, String::new()),
    };
    (format!("{} {ty}", if none { "?" } else { "" }), about)
}

/// One of the constants of the enum `name`.
fn example(api: &Json, name: &str) -> String {
    let constant = item(api, name).and_then(|i| {
        let first = i.list("constants").first()?;
        Some(format!(", such as `ruin.K.{}`", first.as_text()))
    });
    constant.unwrap_or_default()
}

/// A type as LuaLS has it, and what there's to say about it.
fn named(api: &Json, ty: &Json) -> (String, String) {
    let is = ty.as_text();
    match checked(api, ty) {
        Some("number") if matches!(is, "f32" | "f64") => ("number".to_string(), String::new()),
        Some("number") => ("integer".to_string(), String::new()),
        Some(lua) => (lua.to_string(), String::new()),
        None => ("ffi.cdata*".to_string(), format!(" a `{is}`")),
    }
}

/// The Lua type that a value of type `ty` is, where a plain one can hold it.
fn checked(api: &Json, ty: &Json) -> Option<&'static str> {
    let is = ty.as_text();
    let int = item(api, is)
        .filter(|i| i.text("kind") != "struct")
        .map_or(is, |i| i.text("type"));
    match int {
        "bool" => Some("boolean"),
        "u8" | "u16" | "u32" | "i8" | "i16" | "i32" | "f32" | "f64" => Some("number"),
        _ => None,
    }
}

fn is_struct(api: &Json, ty: &Json) -> bool {
    item(api, ty.as_text()).is_some_and(|i| i.text("kind") == "struct")
}

fn item<'a>(api: &'a Json, name: &str) -> Option<&'a Json> {
    let mut items = api.list("modules").iter().flat_map(|m| m.list("items"));
    items.find(|i| i.text("name") == name)
}

/// A parameter's name, which can't be a word of Lua's or one that the function has already.
fn ident(name: &str) -> String {
    match name {
        "and" | "break" | "do" | "else" | "elseif" | "end" | "false" | "for" | "function" | "goto" | "if" | "in"
        | "local" | "nil" | "not" | "or" | "repeat" | "return" | "then" | "true" | "until" | "while" | "self" | "r"
        | "h" => {
            format!("{name}_")
        }
        _ => name.to_string(),
    }
}

#[cfg(test)]
mod tests;
