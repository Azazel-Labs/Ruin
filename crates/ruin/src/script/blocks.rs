//! Finding a page's script blocks: their type, their key and their code.

use std::path::{Path, PathBuf};

use crate::document::{Document, NodeId};

use super::{Block, BlockKey};

/// A script type as the registry compares it: lowercase, without `;` parameters or the spaces around it. A block
/// with no `type` is JavaScript, as HTML has it.
pub fn normalize(kind: &str) -> String {
    let kind = kind.split(';').next().unwrap_or("").trim().to_ascii_lowercase();
    if kind.is_empty() {
        "text/javascript".to_owned()
    } else {
        kind
    }
}

/// Whether blocks of this (normalized) type are data for scripts to read, never code to run: JSON, `+json`
/// types such as `application/ld+json`, and plain text.
pub fn is_data(kind: &str) -> bool {
    kind == "application/json" || kind.ends_with("+json") || kind == "text/plain"
}

/// A `script` element as found in the page, before its code is read.
pub(super) struct Found {
    pub node: NodeId,
    pub id: Option<String>,
    pub kind: String,
    pub src: Option<String>,
}

/// The page's `script` elements in page order.
pub(super) fn find(doc: &Document) -> Vec<Found> {
    let tree = doc.tree();
    let atoms = doc.atoms();
    let Some(script) = atoms.get("script") else {
        return Vec::new();
    };
    let attr = |n: NodeId, name: &str| {
        let name = atoms.get(name)?;
        Some(tree.element(n)?.attr(name)?.value.to_string())
    };
    tree.descendants(tree.root())
        .filter(|&n| tree.element(n).is_some_and(|e| e.tag == script))
        .map(|node| Found {
            node,
            id: attr(node, "id").filter(|s| !s.is_empty()),
            kind: normalize(&attr(node, "type").unwrap_or_default()),
            src: attr(node, "src").filter(|s| !s.is_empty()),
        })
        .collect()
}

/// Gives each found block its key: its `id`, else its `src`, else its place among the page's blocks of its type
/// with neither.
pub(super) fn keys(found: &[Found]) -> Vec<BlockKey> {
    let mut nth: Vec<(String, usize)> = Vec::new();
    found
        .iter()
        .map(|f| {
            if let Some(id) = &f.id {
                return BlockKey::Id(id.clone());
            }
            if let Some(src) = &f.src {
                return BlockKey::Src(src.clone());
            }
            let n = match nth.iter_mut().find(|(k, _)| *k == f.kind) {
                Some((_, n)) => {
                    *n += 1;
                    *n
                }
                None => {
                    nth.push((f.kind.clone(), 0));
                    0
                }
            };
            BlockKey::Nth {
                kind: f.kind.clone(),
                n,
            }
        })
        .collect()
}

/// The code of an inline `script`: its source text, between its start tag and its end tag, which the tree doesn't
/// keep.
pub(super) fn inline_text(doc: &Document, node: NodeId) -> String {
    let Some(n) = doc.tree().get(node) else {
        return String::new();
    };
    let Some(source) = n.source else {
        return String::new();
    };
    let source = doc.sources().get(source);
    // One that code made has no text there.
    if source.is_code() {
        return String::new();
    }
    let text = &source.text;
    let start = (n.span.end as usize).min(text.len());
    let rest = &text[start..];
    let end = rest
        .as_bytes()
        .windows(8)
        .position(|w| w.eq_ignore_ascii_case(b"</script"))
        .unwrap_or(rest.len());
    rest[..end].to_string()
}

/// Makes a block from what was found, reading a `src` file relative to `dir`, with why that file couldn't be read
/// if it couldn't.
pub(super) fn read(doc: &Document, dir: &Path, found: &Found, key: BlockKey) -> (Block, Option<String>) {
    let src: Option<PathBuf> = found.src.as_ref().map(|s| dir.join(s));
    let mut block = Block {
        key,
        node: found.node,
        kind: found.kind.clone(),
        src,
        text: String::new(),
        generation: 0,
    };
    match &block.src {
        Some(path) => match std::fs::read_to_string(path) {
            Ok(text) => block.text = text,
            Err(e) => {
                let message = format!("can't read {}: {e}", path.display());
                return (block, Some(message));
            }
        },
        None => block.text = inline_text(doc, found.node),
    }
    (block, None)
}
