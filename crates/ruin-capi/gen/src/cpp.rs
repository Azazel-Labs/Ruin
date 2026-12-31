//! Writes `include/ruin_element.hpp`: C++'s `ruin::Element`, whose members are the functions that the description says are an
//! element's own. `cpp.hpp` is the part that's written by hand, with `@members` where they go.
//!
//! [`crate::element`] says what the members are. Here a property is `text()` and `set_text(...)`; text is a `RuinText` to
//! give and a `std::string` to get, and an `std::optional` where there may be none; several results are a struct with
//! their names; and a failure is said to `ruin::on_failure`.

use std::fmt::Write as _;

use crate::element::{Arg, Gives, Is, Kind, Member, members};
use crate::json::Json;

const TOP: &str = "\
// ruin_element.hpp: an element of a page in C++, over Ruin's C API: ruin::element(doc, \"play\").set_text(\"Go\").
//
";

const HAND: &str = include_str!("cpp.hpp");

/// The C++ for the elements of the API that `api` describes. `made` says where it's from, when it isn't the one beside the crate.
pub fn element(api: &Json, made: Option<&str>) -> Result<String, String> {
    let mut out = String::new();
    for m in members(api)? {
        let mut body = String::new();
        write(&m, &mut body)?;
        if let Some(set) = &m.set {
            write(set, &mut body)?;
        }
        let symbol = api
            .list("features")
            .iter()
            .find(|f| m.feature.is_some() && f.get("name") == m.feature)
            .map(|f| f.text("symbol"));
        match symbol {
            Some(symbol) => {
                let _ = write!(out, "\n#ifdef {symbol}{body}#endif\n");
            }
            None => out.push_str(&body),
        }
    }
    let hand = HAND.replace("\r\n", "\n");
    let (above, below) = hand.split_once("@members\n").ok_or("cpp.hpp has no @members")?;
    Ok([
        TOP,
        &crate::provenance("//", made, crate::MADE),
        above,
        &out,
        "\n",
        below,
    ]
    .concat())
}

/// Writes `m` as a function of the class.
fn write(m: &Member<'_>, out: &mut String) -> Result<(), String> {
    let name = match m.kind {
        Kind::Set => format!("set_{}", m.name),
        _ => m.name.to_string(),
    };
    let mut written = Vec::new();
    for (name, ty) in m.written() {
        written.push((name, cpp(ty)?));
    }
    out.push('\n');
    let gives = match m.gives {
        Gives::Change => "bool".to_string(),
        Gives::Done => "void".to_string(),
        Gives::Text { none: true } => "std::optional<std::string>".to_string(),
        Gives::Text { none: false } => "std::string".to_string(),
        Gives::Element => "Element".to_string(),
        Gives::Value(ty) => cpp(ty)?.to_string(),
        Gives::Written | Gives::WrittenOrNone => {
            let one = match &written[..] {
                [(_, ty)] => ty.to_string(),
                _ => {
                    let several = pascal(m.name);
                    let _ = writeln!(out, "    /// What `{name}` gives.\n    struct {several} {{");
                    for (field, ty) in &written {
                        let _ = writeln!(out, "        {ty} {field};");
                    }
                    out.push_str("    };\n\n");
                    several
                }
            };
            if m.gives == Gives::WrittenOrNone {
                format!("std::optional<{one}>")
            } else {
                one
            }
        }
    };
    for line in m.docs().trim().lines() {
        let _ = writeln!(out, "    {}", format!("/// {line}").trim_end());
    }
    let _ = writeln!(out, "    ///\n    /// In C: `{}`.", m.function.text("name"));

    let mut params = Vec::new();
    for a in m.taken() {
        params.push(param(m, a)?);
    }
    let _ = writeln!(out, "    {gives} {name}({}) const {{", params.join(", "));

    let mut stops = "!doc".to_string();
    for a in &m.args {
        if let Is::Element { none } = a.is {
            let _ = write!(stops, " || !other({}, \"{name}\", \"{}\", {none})", a.name, a.name);
        }
    }
    let nothing = match m.gives {
        Gives::Done => "",
        Gives::Change => " false",
        _ => " {}",
    };
    let _ = writeln!(
        out,
        "        RuinDocument *doc = page(\"{name}\");\n        if ({stops}) return{nothing};"
    );
    let value = match &written[..] {
        [] => "",
        [(one, ty)] => {
            let _ = writeln!(out, "        {ty} {one}{{}};");
            one
        }
        _ => {
            let _ = writeln!(out, "        {} at{{}};", pascal(m.name));
            "at"
        }
    };
    let args: Vec<String> = m
        .args
        .iter()
        .map(|a| match a.is {
            Is::Doc => "doc".to_string(),
            Is::This => "node_".to_string(),
            Is::Read { none: false, .. } => format!("&{}", a.name),
            Is::Written(_) => {
                let field = a.name.strip_prefix("out_").unwrap_or(a.name);
                if written.len() > 1 {
                    format!("&at.{field}")
                } else {
                    format!("&{field}")
                }
            }
            _ => a.name.to_string(),
        })
        .collect();
    let call = format!("{}({})", m.function.text("name"), args.join(", "));
    let lines = match m.gives {
        Gives::Change => format!("return changed({call});"),
        Gives::Done => format!("worked({call});"),
        Gives::Written => format!("worked({call});\n        return {value};"),
        Gives::WrittenOrNone => {
            format!(
                "const bool r = {call};\n        if (!answered() || !r) return std::nullopt;\n        return {value};"
            )
        }
        // The text is Ruin's until the next call, so it's copied before that.
        Gives::Text { none } => {
            let copy = if none { "copy_or_none" } else { "copy" };
            format!("auto r = {copy}({call});\n        answered();\n        return r;")
        }
        Gives::Element => format!("const RuinNode r = {call};\n        answered();\n        return Element(doc_, r);"),
        Gives::Value(_) => format!("const {gives} r = {call};\n        answered();\n        return r;"),
    };
    let _ = writeln!(out, "        {lines}\n    }}");
    Ok(())
}

/// A parameter as it's declared.
fn param(m: &Member<'_>, a: &Arg<'_>) -> Result<String, String> {
    let name = a.name;
    Ok(match a.is {
        // Text that may be none is left out where it's all there is to say, but for the user.
        Is::Text { none: true } if m.taken().all(|b| b.name == name || b.is == Is::User) => {
            format!("RuinText {name} = nullptr")
        }
        Is::Text { .. } => format!("RuinText {name}"),
        Is::Element { none: true } => format!("Element {name} = {{}}"),
        Is::Element { none: false } => format!("Element {name}"),
        Is::User => "uint32_t user = 1".to_string(),
        Is::Read { of, none: true } => format!("const {} *{name}", cpp(of)?),
        Is::Read { of, none: false } => format!("const {} &{name}", cpp(of)?),
        Is::Value(ty) => format!("{} {name}", cpp(ty)?),
        Is::Doc | Is::This | Is::Written(_) => return Err(format!("{name} isn't given to a member")),
    })
}

/// A type as C++ has it: ruin.h's own by its name.
fn cpp(ty: &Json) -> Result<&str, String> {
    match ty.as_text() {
        "" => Err("a member's value is of a type that isn't written in C++".to_string()),
        name if name.starts_with("Ruin") => Ok(name),
        name => crate::lua::c_name(name),
    }
}

/// `scroll_offset` as `ScrollOffset`.
fn pascal(name: &str) -> String {
    name.split('_')
        .filter(|w| !w.is_empty())
        .map(|w| w[..1].to_ascii_uppercase() + &w[1..])
        .collect()
}

#[cfg(test)]
mod tests;
