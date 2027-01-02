//! Original markup locations, separate from the current attributes shown by the inspector.

use crate::document::{CodeSite, Document, NodeId, SourceId, Span};

/// Where a node was authored. Clones keep this location even after their values change.
#[derive(Clone, Debug, PartialEq)]
pub struct SourceLocation {
    pub source: SourceId,
    pub span: Span,
    pub name: String,
    /// One-based line and character column.
    pub line: u32,
    pub column: u32,
    /// The original start tag or text, limited to 160 characters. This is not current markup.
    pub excerpt: String,
}

/// A node's original markup location, including inserted fragments and template instances.
/// Returns `None` for runtime-created or removed nodes and for the document root.
pub fn source_location(page: &Document, node: NodeId) -> Option<SourceLocation> {
    let node = page.tree().get(node)?;
    let source = node.source?;
    let src = page.sources().get(source);
    if src.is_code() {
        return None;
    }
    let span = node.span;
    let text = src.text.get(span.start as usize..span.end as usize)?;
    let (line, column) = src.line_col(span.start);
    Some(SourceLocation {
        source,
        span,
        name: src.name.clone(),
        line,
        column,
        excerpt: super::clip(text, 160),
    })
}

/// Where in the app's code an element was built, and the containers around it, innermost first: as Rust's
/// `#[track_caller]` widgets and C's `RUIN_HERE` record them ([`Document::site`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BuiltBy {
    /// The element's own site, or, for a part of a widget (a label, a slider's rail), the widget's.
    pub site: Option<CodeSite>,
    /// Whether `site` is the element's own, not its widget's.
    pub own: bool,
    /// The containers around it that code built, innermost first, each a different place in code from the one
    /// before: their selectors and sites.
    pub chain: Vec<(String, CodeSite)>,
}

/// Where code built element `node`, and the containers around it ([`BuiltBy`]).
pub fn built_by(page: &Document, node: NodeId) -> BuiltBy {
    let tree = page.tree();
    let mut built = BuiltBy::default();
    let mut at = Some(node);
    while let Some(n) = at {
        if let Some(site) = page.site(n) {
            if built.site.is_none() {
                built.site = Some(site.clone());
                built.own = n == node;
            } else if built.chain.last().map_or(built.site.as_ref(), |(_, s)| Some(s)) != Some(site) {
                built.chain.push((page.selector(n), site.clone()));
            }
        }
        at = tree.get(n).and_then(|x| x.parent());
    }
    built
}

/// A site's file as the panel shows it: with `/` between folders and `..` taken out where a folder before it
/// can go (`crates/cli/src/../../examples/a.rs` is `examples/a.rs`).
pub fn tidy_path(file: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in file.split(['/', '\\']) {
        match part {
            "." => {}
            ".." if parts
                .last()
                .is_some_and(|p| *p != ".." && !p.is_empty() && !p.ends_with(':')) =>
            {
                parts.pop();
            }
            _ => parts.push(part),
        }
    }
    parts.join("/")
}

/// A site as the panel shows it in full: `examples/a.rs:4:9 in draw`.
pub fn full_site(site: &CodeSite) -> String {
    let mut out = tidy_path(&site.file);
    out.push_str(&format!(":{}", site.line));
    if site.column > 0 {
        out.push_str(&format!(":{}", site.column));
    }
    if let Some(f) = &site.function {
        out.push_str(&format!(" in {f}"));
    }
    out
}

/// A site as the panel shows it: the file's name, not its folders, then the line and column.
pub fn short_site(site: &CodeSite) -> String {
    let file = site.file.rsplit(['/', '\\']).next().unwrap_or(&site.file);
    match site.column {
        0 => format!("{file}:{}", site.line),
        c => format!("{file}:{}:{c}", site.line),
    }
}

#[cfg(test)]
mod tests;
