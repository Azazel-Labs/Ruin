//! What a function does to an element of a page, which a language with a type for one makes a member of it:
//! `element.text`, or `element.set_class("on", true)`.
//!
//! C passes an element as a number beside its document, so nothing in the types tells `ruin_document_set_text`, which is
//! the element's own, from `ruin_model_bind`, which isn't. A function that takes both says which it is, in a note, and one
//! without the note is an error: a new function reaches every language's element, or says why it doesn't.

use syn::Type;

use crate::json::Json;
use crate::notes::Notes;
use crate::path_ident;

use super::{Map, last_ident};

/// What the name of a page's functions starts with.
const PREFIX: &str = "ruin_document_";

/// What function `name` is to an element, as its note says: none when it isn't an element's. `excused` is that its module
/// says so for all of its functions.
pub fn member(name: &str, params: &[(String, Type)], notes: &Notes, excused: bool) -> Result<Option<Json>, String> {
    let is = |ty: &Type, what: &str| path_ident(ty).as_deref() == Some(what);
    let page = params
        .iter()
        .any(|(_, ty)| matches!(ty, Type::Ptr(_)) && last_ident_of(ty) == "RuinDocument");
    let first = params.iter().find(|(_, ty)| is(ty, "RuinNode"));
    let said = notes.entries("element");
    let Some((node, _)) = first.filter(|_| page) else {
        return if said.is_empty() {
            Ok(None)
        } else {
            Err("has the note element(...), and doesn't take a RuinDocument and a RuinNode of it".to_string())
        };
    };
    let Some((kind, given)) = said.first() else {
        return if excused {
            Ok(None)
        } else {
            Err(format!(
                "takes an element, `{node}`: say what it is to one, for the languages with a type for it, with the note \
                 #[cfg_attr(abi, element(get))], element(set) or element(method), each of which can give its name \
                 (element(get = text)), or element(no = \"why it isn't the element's own\")"
            ))
        };
    };
    if said.len() > 1 {
        return Err("its note element(...) says more than one thing".to_string());
    }
    let short = name.strip_prefix(PREFIX).unwrap_or(name);
    let (kind, short) = match *kind {
        "get" => ("get", short),
        "set" => ("set", short.strip_prefix("set_").unwrap_or(short)),
        "method" => ("method", short),
        "no" => {
            return match given {
                Some(why) if why.len() > 2 => Ok(None),
                _ => Err("element(no = \"...\") needs to say why".to_string()),
            };
        }
        other => return Err(format!("element({other}) isn't one of get, set, method and no")),
    };
    let map: Map = vec![("param", node.as_str().into()), (kind, given.unwrap_or(short).into())];
    Ok(Some(Json::Map(map)))
}

fn last_ident_of(ty: &Type) -> String {
    match ty {
        Type::Ptr(p) => last_ident(&p.elem),
        _ => String::new(),
    }
}
