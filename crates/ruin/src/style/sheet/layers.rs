//! Layer names are case-sensitive identifiers; validate the whole prelude before registering any.
use super::*;

pub(super) fn names(toks: &[Token<'_>], block: bool) -> Option<Vec<Vec<Arc<str>>>> {
    let start = toks.iter().position(|t| t.tok != Tok::Whitespace).unwrap_or(toks.len());
    let end = toks
        .iter()
        .rposition(|t| t.tok != Tok::Whitespace)
        .map_or(start, |i| i + 1);
    let toks = &toks[start..end];
    if toks.is_empty() {
        return block.then(|| vec![Vec::new()]);
    }
    let mut names = Vec::new();
    for part in toks.split(|t| t.tok == Tok::Comma) {
        let start = part.iter().position(|t| t.tok != Tok::Whitespace)?;
        let end = part.iter().rposition(|t| t.tok != Tok::Whitespace)? + 1;
        let part = &part[start..end];
        if part.len().is_multiple_of(2) {
            return None;
        }
        let mut path = Vec::new();
        for (i, t) in part.iter().enumerate() {
            if i % 2 == 1 {
                if t.tok != Tok::Delim('.') {
                    return None;
                }
            } else {
                let Tok::Ident(name) = t.tok else {
                    return None;
                };
                if matches!(
                    lowercase(name).as_str(),
                    "initial" | "inherit" | "unset" | "revert" | "revert-layer" | "revert-rule"
                ) {
                    return None;
                }
                path.push(Arc::from(crate::style::token::name_value(name)));
            }
        }
        names.push(path);
    }
    (!block || names.len() == 1).then_some(names)
}

pub(super) fn register(
    layers: &mut Vec<Layer>,
    named: &mut crate::hash::FastMap<(Option<u32>, Arc<str>), u32>,
    declarations: &mut Vec<LayerDeclaration>,
    mut parent: Option<u32>,
    media: Option<u32>,
    path: Vec<Arc<str>>,
) -> u32 {
    if path.is_empty() {
        let id = layers.len() as u32;
        layers.push(Layer { parent, name: None });
        declarations.push(LayerDeclaration { layer: id, media });
        return id;
    }
    for name in path {
        let key = (parent, name.clone());
        let id = *named.entry(key).or_insert_with(|| {
            let id = layers.len() as u32;
            layers.push(Layer {
                parent,
                name: Some(name),
            });
            id
        });
        declarations.push(LayerDeclaration { layer: id, media });
        parent = Some(id);
    }
    parent.expect("nonempty path")
}
