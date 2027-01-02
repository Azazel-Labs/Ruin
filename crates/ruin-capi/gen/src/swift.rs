//! Writes `RuinElement.swift`: Swift's `RuinElement`, whose members are the functions that the description says are an
//! element's own. `swift.swift` is the part that's written by hand, with `@members` where they go.
//!
//! [`crate::element`] says what the members are. Here a property is one, that's set too where it can be; an element that
//! isn't there and text that there's none of are nil; several results are a tuple with their names; and a failure is said
//! to `RuinElement.onFailure`.

use std::fmt::Write as _;

use crate::element::{Arg, Gives, Is, Kind, Member, members};
use crate::json::Json;

const TOP: &str = "\
// RuinElement.swift: an element of a page in Swift, over Ruin's C API: RuinElement(doc, id: \"play\")?.text = \"Go\".
//
";

/// Where it is in its package.
pub const FILE: &str = "Sources/Ruin/RuinElement.swift";

const HAND: &str = include_str!("swift.swift");

/// The Swift for the elements of the API that `api` describes. `made` says where it's from, when it isn't the one beside
/// the crate.
pub fn element(api: &Json, made: Option<&str>) -> Result<String, String> {
    let mut out = String::new();
    for m in members(api)? {
        let mut body = String::new();
        write(&m, &mut body)?;
        let symbol = api
            .list("features")
            .iter()
            .find(|f| m.feature.is_some() && f.get("name") == m.feature)
            .map(|f| f.text("symbol"));
        match symbol {
            Some(symbol) => {
                let _ = write!(out, "\n#if {symbol}{body}#endif\n");
            }
            None => out.push_str(&body),
        }
    }
    let hand = HAND.replace("\r\n", "\n");
    let (above, below) = hand.split_once("@members\n").ok_or("swift.swift has no @members")?;
    Ok([TOP, &crate::provenance("//", made, crate::MADE), above, &out, below].concat())
}

/// Writes `m` into the struct.
fn write(m: &Member<'_>, out: &mut String) -> Result<(), String> {
    let name = camel(m.name);
    out.push('\n');
    docs(m, out);
    let gives = gives(m)?;
    if m.kind == Kind::Method {
        // What some do is more than what they return.
        let asked = matches!(
            m.gives,
            Gives::Text { .. } | Gives::Written | Gives::WrittenOrNone | Gives::Done
        ) || m.name.starts_with("has_");
        if !asked {
            out.push_str("    @discardableResult\n");
        }
        let gives = match m.gives {
            Gives::Done => String::new(),
            _ => format!(" -> {gives}"),
        };
        let _ = writeln!(out, "    public func {name}({}){gives} {{", params(m)?);
        body(m, &name, "        ", out)?;
        out.push_str("    }\n");
        return Ok(());
    }
    let _ = writeln!(out, "    public var {name}: {gives} {{");
    let Some(set) = &m.set else {
        body(m, &name, "        ", out)?;
        out.push_str("    }\n");
        return Ok(());
    };
    out.push_str("        get {\n");
    body(m, &name, "            ", out)?;
    // The page is what changes, not this.
    out.push_str("        }\n        nonmutating set {\n");
    let mut given = String::new();
    body(set, &name, "            ", &mut given)?;
    out.push_str(&given.replace("return changed(", "_ = changed("));
    out.push_str("        }\n    }\n");
    Ok(())
}

fn docs(m: &Member<'_>, out: &mut String) {
    let all = [Some(m), m.set.as_deref()];
    for (i, m) in all.into_iter().flatten().enumerate() {
        if i > 0 {
            out.push_str("    ///\n    /// To set it:\n");
        }
        for line in m.docs().trim().lines() {
            let _ = writeln!(out, "    {}", format!("/// {line}").trim_end());
        }
        let _ = writeln!(out, "    ///\n    /// In C: `{}`.", m.function.text("name"));
    }
}

/// The type of what `m` gives.
fn gives(m: &Member<'_>) -> Result<String, String> {
    let written = || -> Result<String, String> {
        let mut all = Vec::new();
        for (name, ty) in m.written() {
            all.push((camel(name), swift(ty)?));
        }
        Ok(match &all[..] {
            [(_, ty)] => ty.clone(),
            _ => {
                let fields: Vec<_> = all.iter().map(|(name, ty)| format!("{name}: {ty}")).collect();
                format!("({})", fields.join(", "))
            }
        })
    };
    Ok(match m.gives {
        Gives::Change => "Bool".to_string(),
        Gives::Done => "Void".to_string(),
        Gives::Text { none: true } => "String?".to_string(),
        Gives::Text { none: false } => "String".to_string(),
        Gives::Element => "RuinElement?".to_string(),
        Gives::Value(ty) => swift(ty)?,
        Gives::Written => written()?,
        Gives::WrittenOrNone => written()? + "?",
    })
}

/// What `m` is given, as it's declared. The first goes without its name, which the member's own leads to:
/// `setClass("new", on: true)`. The parts of a place have theirs, `scrollTo(x: 0, y: 40)`, and so does what can be left out.
fn params(m: &Member<'_>) -> Result<String, String> {
    let taken: Vec<&Arg<'_>> = m.taken().collect();
    let float = |a: &Arg<'_>| matches!(a.is, Is::Value(ty) if ty.as_text() == "f32");
    let place = taken.len() > 1 && float(taken[0]) && float(taken[1]);
    let mut out = Vec::new();
    for (i, a) in taken.iter().enumerate() {
        // Text that may be none is left out where it's all there is to say, but for the user.
        let alone = taken.iter().all(|b| b.name == a.name || b.is == Is::User);
        let (ty, default) = match a.is {
            Is::Text { none: true } => ("String?".to_string(), if alone { " = nil" } else { "" }),
            Is::Text { none: false } => ("String".to_string(), ""),
            Is::Element { none: true } => ("RuinElement?".to_string(), " = nil"),
            Is::Element { none: false } => ("RuinElement".to_string(), ""),
            Is::User => ("UInt32".to_string(), " = 1"),
            Is::Read { of, none } => (swift(of)? + if none { "?" } else { "" }, ""),
            Is::Value(ty) => (swift(ty)?, ""),
            Is::Doc | Is::This | Is::Written(_) => return Err(format!("{} isn't given to a member", a.name)),
        };
        let bare = i == 0 && !place && default.is_empty();
        let label = if bare { "_ " } else { "" };
        out.push(format!("{label}{}: {ty}{default}", camel(a.name)));
    }
    Ok(out.join(", "))
}

/// The call that `m` is, and what's made of its answer.
fn body(m: &Member<'_>, name: &str, indent: &str, out: &mut String) -> Result<(), String> {
    let written: Vec<(String, String)> = m
        .written()
        .map(|(name, ty)| Ok((camel(name), swift(ty)?)))
        .collect::<Result<_, String>>()?;
    let nothing = match m.gives {
        Gives::Done => String::new(),
        _ if m.kind == Kind::Set => String::new(),
        Gives::Change => " false".to_string(),
        Gives::Text { none: false } => " \"\"".to_string(),
        Gives::Text { none: true } | Gives::Element | Gives::WrittenOrNone => " nil".to_string(),
        Gives::Written => match &written[..] {
            [(_, ty)] => format!(" {ty}()"),
            all => format!(
                " ({})",
                all.iter()
                    .map(|(n, ty)| format!("{n}: {ty}()"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        },
        Gives::Value(ty) => format!(" {}()", swift(ty)?),
    };
    let mut others = m.args.iter().filter(|a| matches!(a.is, Is::Element { .. })).peekable();
    if others.peek().is_none() {
        let _ = writeln!(out, "{indent}ruin_clear_last_error()");
    }
    for a in others {
        let other = camel(a.name);
        let _ = writeln!(
            out,
            "{indent}guard ready(\"{name}\", {other}, \"{other}\") else {{ return{nothing} }}"
        );
    }
    for (at, ty) in &written {
        let _ = writeln!(out, "{indent}var {at} = {ty}()");
    }
    let mut call = Vec::new();
    // Text and structs are lent to Ruin for the call, each by a closure around it.
    let mut lent = Vec::new();
    for a in &m.args {
        let own = camel(a.name);
        call.push(match a.is {
            Is::Doc => "document".to_string(),
            Is::This => "node".to_string(),
            Is::Written(_) => format!("&{}", camel(a.name.strip_prefix("out_").unwrap_or(a.name))),
            Is::Element { none: true } => format!("{own}?.node ?? RUIN_NO_NODE"),
            Is::Element { none: false } => format!("{own}.node"),
            Is::Text { .. } | Is::Read { .. } => {
                let given = if m.kind == Kind::Set { "newValue" } else { &own };
                lent.push(format!("Self.with({given}) {{ {own} in "));
                own
            }
            Is::Value(_) if m.kind == Kind::Set => "newValue".to_string(),
            Is::Value(_) | Is::User => own,
        });
    }
    let mut call = format!("{}({})", m.function.text("name"), call.join(", "));
    for lend in lent.iter().rev() {
        call = format!("{lend}{call} }}");
    }
    let result = match &written[..] {
        [(one, _)] => one.clone(),
        all => format!(
            "({})",
            all.iter()
                .map(|(n, _)| format!("{n}: {n}"))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    };
    let lines = match m.gives {
        Gives::Change => format!("return changed({call})"),
        Gives::Done => format!("worked({call})"),
        Gives::Written => format!("worked({call})\n{indent}return {result}"),
        Gives::WrittenOrNone => format!("let r = {call}\n{indent}return answered() && r ? {result} : nil"),
        // The text is Ruin's until the next call, so it's copied before that.
        Gives::Text { none } => {
            let copied = if none { "" } else { " ?? \"\"" };
            format!("let r = Self.copy({call}){copied}\n{indent}answered()\n{indent}return r")
        }
        Gives::Element => {
            format!("let r = {call}\n{indent}answered()\n{indent}return RuinElement(document, node: r)")
        }
        Gives::Value(_) => format!("let r = {call}\n{indent}answered()\n{indent}return r"),
    };
    let _ = writeln!(out, "{indent}{lines}");
    Ok(())
}

/// A type as Swift has it: ruin.h's own by its name.
fn swift(ty: &Json) -> Result<String, String> {
    Ok(match ty.as_text() {
        name if name.starts_with("Ruin") => name,
        "bool" => "Bool",
        "f32" => "Float",
        "f64" => "Double",
        "u8" => "UInt8",
        "u16" => "UInt16",
        "u32" => "UInt32",
        "u64" => "UInt64",
        "i32" => "Int32",
        "i64" => "Int64",
        "usize" => "Int",
        other => return Err(format!("a member's value is {other:?}, which isn't written in Swift")),
    }
    .to_string())
}

/// `set_class_id` as `setClassID`.
fn camel(name: &str) -> String {
    let words = name.split('_').filter(|w| !w.is_empty()).enumerate();
    words
        .map(|(i, w)| match w {
            _ if i == 0 => w.to_string(),
            "id" | "html" => w.to_ascii_uppercase(),
            _ => w[..1].to_ascii_uppercase() + &w[1..],
        })
        .collect()
}

#[cfg(test)]
mod tests;
