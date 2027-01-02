//! A page's markup as bytes and back, for a page that's cooked (`crate::cook`).

use super::*;
use crate::cook::wire::{Reader, Wire, Writer};

/// As its nodes in the order they were made, each under one before it, and what else the parser noted.
impl Wire for Markup {
    fn write(&self, w: &mut Writer<'_>) {
        let Markup {
            tree,
            style_blocks,
            style_links,
            diagnostics,
            tags,
            attributes,
        } = self;
        w.count(tree.len() as u32);
        let mut nodes = tree.nodes();
        if let Some((_, root)) = nodes.next() {
            root.span.write(w);
        }
        for (id, node) in nodes {
            let Some(parent) = node.parent().and_then(|p| id.index().checked_sub(p.index())) else {
                w.refuse("a node outside its tree");
                return;
            };
            match &node.kind {
                NodeKind::Text(text) => {
                    w.count((parent as u32) << 1);
                    text.write(w);
                }
                NodeKind::Element(e) => {
                    w.count((parent as u32) << 1 | 1);
                    e.write(w);
                }
                NodeKind::Document => w.refuse("a page in a page"),
            }
            node.span.write(w);
        }
        w.count(style_blocks.len() as u32);
        for StyleBlock { node, text, offset } in style_blocks {
            node.index().write(w);
            text.write(w);
            offset.write(w);
        }
        w.count(style_links.len() as u32);
        for StyleLink {
            node,
            href,
            span,
            after_blocks,
        } in style_links
        {
            node.index().write(w);
            href.write(w);
            span.write(w);
            after_blocks.write(w);
        }
        tree.language.write(w);
        diagnostics.write(w);
        for known in [tags, attributes] {
            let asked = known.iter().enumerate().filter(|(_, k)| **k != Known::NotAsked);
            w.count(asked.clone().count() as u32);
            asked.for_each(|(i, _)| i.write(w));
        }
    }

    fn read(r: &mut Reader<'_>) -> Option<Self> {
        let nodes = r.count()?;
        let mut tree = Tree::with_capacity(r.room(nodes));
        let root = tree.root();
        tree.get_mut(root)?.span = <_>::read(r)?;
        for i in 1..nodes {
            let head = r.count()?;
            let parent = i.checked_sub(head >> 1)? as usize;
            let kind = match head & 1 {
                0 => NodeKind::Text(<_>::read(r)?),
                _ => NodeKind::Element(<_>::read(r)?),
            };
            let span = <_>::read(r)?;
            tree.grow(parent, kind, r.source, span)?;
        }
        let mut style_blocks = Vec::new();
        for _ in 0..r.count()? {
            style_blocks.push(StyleBlock {
                node: tree.at(<_>::read(r)?)?,
                text: <_>::read(r)?,
                offset: <_>::read(r)?,
            });
        }
        let mut style_links = Vec::new();
        for _ in 0..r.count()? {
            style_links.push(StyleLink {
                node: tree.at(<_>::read(r)?)?,
                href: <_>::read(r)?,
                span: <_>::read(r)?,
                after_blocks: <_>::read(r)?,
            });
        }
        tree.language = <_>::read(r)?;
        let diagnostics = <_>::read(r)?;
        let most = r.names().iter().map(|a| a.index() + 1).max().unwrap_or(0);
        let mut asked = || {
            let mut known = vec![Known::NotAsked; most];
            for _ in 0..r.count()? {
                let at = usize::read(r)?;
                let atom = r.names().get(at)?.index();
                // Whether Ruin knows it was asked for the diagnostics alone, and those are here.
                known[atom] = Known::Yes(0);
            }
            Some(known)
        };
        Some(Markup {
            tags: asked()?,
            attributes: asked()?,
            tree,
            style_blocks,
            style_links,
            diagnostics,
        })
    }
}

crate::cook::wire::wire! {
    struct Element { tag, namespace, id, classes, attrs }
    struct Attr { name, value, value_span }
    enum Namespace { Html, Svg, MathMl }
}
